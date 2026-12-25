<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.888284
+ Revised: 	2026/12/25 03:13:33.176512
#>

# Installs, reinstalls (also over a running copy: in the tray, with its window open, and closed to the tray) and
# uninstalls the Windows installer silently, checking each step, and that uninstalling a running
# copy is refused until it quits. With -Previous, it also installs that older release, starts it,
# and upgrades it in place with this one (one copy, one record, same folder). Those copies are this
# user's alone; only a first install says so, so the later runs also show that Setup keeps the mode.
# With administrator rights it then installs as a new user would, for all users, reinstalls over
# that, and uninstalls it.
#
#   powershell -File packaging\windows\test-installer.ps1 [-Installer <setup.exe>] [-Previous <older setup.exe>]
#
# Installs into a scratch folder under target\ and fails if the uninstaller leaves files, shortcuts
# or the installed-app record behind. Your own start-at-logon entry, if any, is put back afterwards.
# The running copy uses a scratch home. With BurnWarden really installed (and running or not), it
# builds and tests the installer test's own copy of the installer instead, from the same program
# (target\release\burnwarden.exe): another id, name and shortcuts, so your installation is never
# touched; -Previous is skipped then, since an older release's installer has the real identity.
param(
    [string]$Installer,
    [string]$Previous
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'common.ps1')

$version = Get-AppVersion
$buildRoot = Join-Path $RepoRoot 'target'
$scratch = Join-Path $buildRoot 'installer-test'
# Every copy this test starts reads an empty Claude Code folder, never your sign-in: it runs signed
# out and asks Anthropic nothing. Children inherit it, Setup's reopened copies included.
$env:CLAUDE_CONFIG_DIR = Join-Path $scratch 'claude'
# A real installation (its record or a shortcut of its name, or of claudemeter's, the name before
# 0.4.0) means testing under the test identity.
# An installation for all users counts too.
$realShortcuts = @((Get-Shortcuts).Values) + @((Get-Shortcuts $LegacyName).Values) + @((Get-AllUsersShortcuts).Values) |
    Where-Object { Test-Path $_ }
$besideReal = (Test-Path $UninstallKey) -or (Test-Path $AllUsersKey) -or [bool]$realShortcuts
if ($besideReal) {
    Write-Output "BurnWarden is installed here: testing the installer test's own build ('$TestAppDisplayName') beside it"
    $testBuild = Join-Path $buildRoot 'installer-test-build'
    $Installer = (& (Join-Path $PSScriptRoot 'build-installer.ps1') -OutputDir $testBuild -TestIdentity | Select-Object -Last 1)
    $displayName = $TestAppDisplayName
    $UninstallKey = Get-UninstallKey $TestAppGuid
    $AllUsersKey = Get-UninstallKey $TestAppGuid -Hive 'HKLM'
    if ($Previous) {
        Write-Output 'upgrade from an older release: skipped (its installer has the real identity, which is installed here)'
        $Previous = $null
    }
} else {
    if (-not $Installer) { $Installer = Join-Path $RepoRoot "dist\burnwarden-$version-windows-x86_64-setup.exe" }
    $displayName = $AppDisplayName
}
$Installer = (Resolve-Path $Installer).Path
$installDir = Join-Path $scratch 'burnwarden'
$exePath = Join-Path $installDir 'burnwarden.exe'
$legacyExePath = Join-Path $installDir "$LegacyName.exe"
$uninstaller = Join-Path $installDir 'unins000.exe'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$shortcuts = Get-Shortcuts $displayName
$allUsersFolder = Join-Path $env:ProgramFiles $displayName
$allUsersShortcut = (Get-AllUsersShortcuts $displayName).StartMenu
$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')

Add-Type -Namespace Win32 -Name Mutex -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr OpenMutexW(uint access, bool inherit, string name);
[DllImport("kernel32.dll")]
public static extern bool CloseHandle(System.IntPtr handle);
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr CreateMutexW(System.IntPtr security, bool owned, string name);
'@
Add-Type -Namespace Win32 -Name Window -MemberDefinition @'
[DllImport("user32.dll", SetLastError = true)]
public static extern bool PostMessageW(System.IntPtr window, uint message, System.IntPtr w, System.IntPtr l);
[DllImport("user32.dll")]
public static extern bool IsWindowVisible(System.IntPtr window);
'@

function Assert-That([bool]$condition, [string]$message) {
    if (-not $condition) { throw "installer test failed: $message" }
}

function Remove-Scratch {
    $full = [IO.Path]::GetFullPath($scratch)
    $root = [IO.Path]::GetFullPath($buildRoot).TrimEnd('\') + '\'
    if (-not $full.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) {
        throw "refusing to delete ${full}: it is outside ${root}"
    }
    # A copy just stopped can hold its program for a moment after it ends.
    foreach ($try in 1..10) {
        if (-not (Test-Path $full)) { return }
        try { Remove-Item -Recurse -Force -Confirm:$false $full -ErrorAction Stop; return }
        catch { if ($try -eq 10) { throw } else { Start-Sleep -Milliseconds 500 } }
    }
}

# Waits for Setup or the uninstaller itself, not with -Wait: that also waits for every process it
# starts, so a copy it reopens would hold the test for good. One stuck past $limit seconds (a
# dialog nobody can answer) fails the test, with what was running then, instead of hanging it.
function Wait-Ended([Diagnostics.Process]$process, [string]$what, [int]$limit = 180) {
    if (-not $process.WaitForExit($limit * 1000)) {
        $left = Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -like "$scratch\*" -or $_.Name -like '_iu*.tmp' -or $_.ExecutablePath -like '*\is-*\*.tmp' }
        $left | ForEach-Object { Write-Host "still running: $($_.ProcessId) $($_.CommandLine)" }
        $left | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
        throw "installer test failed: $what was still running after $limit s"
    }
    $process.ExitCode
}

function Start-Tracked([string]$file, [string[]]$arguments) {
    $process = Start-Process -FilePath $file -ArgumentList $arguments -PassThru
    # Kept open now, or a process that ends early has no exit code to read later.
    $null = $process.Handle
    $process
}

function Invoke-Setup([string[]]$arguments, [string]$setup = $Installer) {
    $code = Wait-Ended (Start-Tracked $setup $arguments) 'setup'
    Assert-That ($code -eq 0) "setup exited with $code"
}

# Starts Setup the way the app's own update does (crates/model/update/src/install/setup.rs), on the
# scratch home, so the copy it reopens is the test's. Waits $wait seconds for the copy to close.
function Start-Update([int]$wait) {
    $arguments = $silent + @("`"/DIR=$installDir`"", "`"/LOG=$updates\setup.log`"", "`"/PENDING=$note`"", "/WAITQUIT=$wait", '/REOPEN=tray')
    $previous = $env:BURNWARDEN_HOME
    $env:BURNWARDEN_HOME = Join-Path $scratch 'home'
    try { Start-Process -FilePath $Installer -ArgumentList $arguments -PassThru }
    finally { $env:BURNWARDEN_HOME = $previous }
}

# The copy Setup reopened: running from the install folder, in the tray.
function Wait-Reopened {
    $deadline = (Get-Date).AddSeconds(20)
    while (-not (Test-RunningMark) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (Test-RunningMark) 'setup didn''t reopen the app'
    $reopened = @(Get-CimInstance Win32_Process -Filter "Name = 'burnwarden.exe'" | Where-Object { $_.ExecutablePath -ieq $exePath })
    Assert-That ($reopened.Count -eq 1) "$($reopened.Count) copies run from $installDir"
    Assert-That ($reopened[0].CommandLine -match '--minimized') "the app came back with its window open: $($reopened[0].CommandLine)"
    Get-Process -Id $reopened[0].ProcessId
}

function Invoke-Uninstall {
    Wait-Ended (Start-Tracked $uninstaller $silent) 'the uninstaller'
}

function Get-ShortcutTarget([string]$path) {
    (New-Object -ComObject WScript.Shell).CreateShortcut($path).TargetPath
}

# Whether the running mark of a copy in the scratch install folder exists: the mutex its
# uninstaller checks (folder_mutex_name in crates/platform/desktop/src/running_mark.rs). A copy
# running anywhere else, yours included, has another. -Plain looks for the plain mark instead,
# the only one 0.2.x holds (the upgrade case runs only where no other copy is installed). -Everywhere
# looks for the one every session sees.
function Get-MarkName {
    # A-Z only, as Inno Setup's Lowercase and the app's to_ascii_lowercase do.
    $folder = [regex]::Replace($installDir, '[A-Z]', { param($m) $m.Value.ToLowerInvariant() }).Replace('\', '/').Replace(',', ';').TrimEnd('/')
    "claudemeter-running:$folder"
}

function Test-RunningMark([switch]$Plain, [switch]$Everywhere) {
    $name = if ($Plain) { 'claudemeter-running' } elseif ($Everywhere) { "Global\$(Get-MarkName)" } else { Get-MarkName }
    # SYNCHRONIZE access is enough to see that it exists.
    $handle = [Win32.Mutex]::OpenMutexW(0x00100000, $false, $name)
    if ($handle -eq [IntPtr]::Zero) { return $false }
    [Win32.Mutex]::CloseHandle($handle) | Out-Null
    $true
}

# Starts the installed program on a scratch home (its own settings; a set home leaves the logon
# entry alone), in the tray or with its window open ('window'), and waits until it marks itself
# running (-Plain: an older release, which holds only the plain mark).
# -Program starts another program in the folder (an older release's, under its old name).
function Start-Installed([string]$shown = 'tray', [switch]$Plain, [string]$Program = $exePath) {
    # An older release reads its home from CLAUDEMETER_HOME, its own name for it.
    $previous = $env:BURNWARDEN_HOME
    $previousLegacy = $env:CLAUDEMETER_HOME
    $env:BURNWARDEN_HOME = Join-Path $scratch 'home'
    $env:CLAUDEMETER_HOME = $env:BURNWARDEN_HOME
    # Windows PowerShell refuses an empty -ArgumentList, so it is passed only when there is one.
    $start = @{ FilePath = $Program; PassThru = $true }
    if ($shown -ne 'window') { $start.ArgumentList = @('--minimized') }
    try { $process = Start-Process @start }
    finally {
        $env:BURNWARDEN_HOME = $previous
        $env:CLAUDEMETER_HOME = $previousLegacy
    }
    $deadline = (Get-Date).AddSeconds(20)
    while (-not (Test-RunningMark -Plain:$Plain) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (Test-RunningMark -Plain:$Plain) 'the installed program never marked itself running'
    $process
}

# Closes the running copy's window the way its X does, with Keep running in the tray on, so the
# copy goes on with its window kept hidden: the state most copies are in when setup runs.
function Close-ToTray($process) {
    $deadline = (Get-Date).AddSeconds(20)
    while ($process.MainWindowHandle -eq [IntPtr]::Zero -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 250
        $process.Refresh()
    }
    $window = $process.MainWindowHandle
    Assert-That ($window -ne [IntPtr]::Zero) 'the installed program never showed its window'
    $WM_CLOSE = 0x0010
    Assert-That ([Win32.Window]::PostMessageW($window, $WM_CLOSE, [IntPtr]::Zero, [IntPtr]::Zero)) 'the close couldn''t be posted'
    $deadline = (Get-Date).AddSeconds(10)
    while ([Win32.Window]::IsWindowVisible($window) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not [Win32.Window]::IsWindowVisible($window)) 'closing the window didn''t hide it'
    Assert-That (-not $process.HasExited) 'closing the window quit the app, though it should stay in the tray'
}

# A refused kill (seen once as "Access is denied" on a copy Setup reopened) is retried by id, and a
# copy still running fails here rather than as an uninstaller refusing later.
function Stop-Installed($process) {
    if ($process -and -not $process.HasExited) {
        try { $process.Kill() }
        catch {
            Write-Output "the test copy $($process.Id) refused the kill ($($_.Exception.Message)); stopping it by id"
            Stop-Process -Id $process.Id -Force
        }
        Assert-That ($process.WaitForExit(10000)) "the test copy $($process.Id) didnt stop"
    }
}

# What an install of claudemeter has beside its program: its shortcuts and its logon entry.
function New-LegacyLeftovers {
    $shell = New-Object -ComObject WScript.Shell
    foreach ($path in (Get-Shortcuts $LegacyName).Values) {
        $link = $shell.CreateShortcut($path)
        $link.TargetPath = $legacyExePath
        $link.Save()
    }
    Set-ItemProperty -Path $runKey -Name $LegacyName -Value "`"$legacyExePath`" --minimized"
}

# After an upgrade over claudemeter: its program and shortcuts gone, its logon entry now this one's.
function Test-LegacyTakenOver {
    Assert-That (-not (Test-Path $legacyExePath)) "the older program was left: $legacyExePath"
    foreach ($shortcut in (Get-Shortcuts $LegacyName).Values) { Assert-That (-not (Test-Path $shortcut)) "the older release's $shortcut was left" }
    $entries = Get-ItemProperty $runKey
    Assert-That ($entries.'burnwarden' -eq "`"$exePath`" --minimized") "the logon entry wasn't moved over: $($entries.'burnwarden')"
    Assert-That (-not ($entries.PSObject.Properties.Name -contains $LegacyName)) 'the older release''s logon entry was left'
    Remove-ItemProperty -Path $runKey -Name 'burnwarden'
    Write-Output 'claudemeter''s program, shortcuts and logon entry taken over: ok'
}

# A copy open in another person's session: only its computer-wide mark is seen here. Setup and the
# uninstaller stop before changing anything.
function Test-OpenElsewhere {
    $mark = [Win32.Mutex]::CreateMutexW([IntPtr]::Zero, $false, "Global\$(Get-MarkName)")
    Assert-That ($mark -ne [IntPtr]::Zero) 'the mark of a copy elsewhere couldn''t be made'
    try {
        $code = Wait-Ended (Start-Tracked $Installer ($common + "/LOG=`"$scratch\elsewhere.log`"")) 'setup'
        Assert-That ($code -ne 0) 'setup went ahead while a copy was open in another session'
        Assert-That ((Invoke-Uninstall) -ne 0) 'the uninstaller went ahead while a copy was open in another session'
    }
    finally { [Win32.Mutex]::CloseHandle($mark) | Out-Null }
    Test-Installed
    Write-Output 'setup and uninstall refused while open in another session: ok'
}

function Assert-AllUsers {
    Assert-That (Test-Path (Join-Path $allUsersFolder 'burnwarden.exe')) "$allUsersFolder has no program"
    Assert-That ((Get-ItemProperty $AllUsersKey).DisplayVersion -eq $version) 'the all-users record has another version'
    Assert-That (-not (Test-Path $UninstallKey)) 'an all-users install wrote this user''s record'
    Assert-That (Test-Path $allUsersShortcut) "$allUsersShortcut is missing"
}

# A silent install that chooses nothing is for all users: Program Files, the machine's record and Start menu.
function Test-AllUsers {
    $remover = Join-Path $allUsersFolder 'unins000.exe'
    try {
        foreach ($time in 'install', 'reinstall') {
            Invoke-Setup $silent
            Assert-AllUsers
        }
        # An administrator's setup deletes nothing in the user's folder: the update's note stays, for the app to delete.
        $kept = Join-Path $scratch 'all-users-note.txt'
        Set-Content -Path $kept -Value 'pending'
        Invoke-Setup ($silent + "/PENDING=`"$kept`"")
        Assert-That (Test-Path $kept) 'an all-users setup deleted the update''s note'
        # What an administrator's run leaves beside the program goes with the uninstall.
        foreach ($name in 'burnwarden-update-setup.log', 'burnwarden-update.reason', 'burnwarden-update-setup-9.9.9.exe') {
            Set-Content -Path (Join-Path $allUsersFolder $name) -Value 'left by an update'
        }
        New-Item -ItemType Directory (Join-Path $allUsersFolder 'burnwarden-update-temp\is-left.tmp') | Out-Null
    }
    finally {
        if (Test-Path $remover) { $code = Wait-Ended (Start-Tracked $remover $silent) 'the all-users uninstaller' }
    }
    Assert-That ($code -eq 0) "the all-users uninstaller exited with $code"
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $allUsersFolder) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    foreach ($left in $allUsersFolder, $AllUsersKey, $allUsersShortcut) { Assert-That (-not (Test-Path $left)) "$left was left" }
}

function Test-Installed {
    Assert-That (Test-Path $exePath) "$exePath is missing"
    $record = Get-ItemProperty $UninstallKey
    Assert-That ($record.DisplayName -eq $displayName) "the record is named '$($record.DisplayName)'"
    foreach ($shortcut in $shortcuts.Values) {
        Assert-That (Test-Path $shortcut) "$shortcut is missing"
        $target = Get-ShortcutTarget $shortcut
        Assert-That ($target -ieq $exePath) "$shortcut points at $target"
    }
    $printed = (& $exePath --version | Out-String).Trim()
    Assert-That ($printed -eq "burnwarden $($record.DisplayVersion)") "--version printed '$printed', the record says $($record.DisplayVersion)"
    Assert-That ($record.DisplayVersion -eq $version) "the record says $($record.DisplayVersion), the manifest $version"
    # The program's own details, as Explorer shows them.
    $details = (Get-Item $exePath).VersionInfo
    Assert-That ($details.ProductVersion -eq $version) "the program's details say $($details.ProductVersion), the manifest $version"
    Assert-That ($details.CompanyName -eq 'Breren') "the program's details name '$($details.CompanyName)' as the company"
}

# What this test installs must not be there already: it would be overwritten and then removed.
Assert-That (-not (Test-Path $UninstallKey)) "'$displayName' is installed on this account (left by a test that was stopped?); uninstall it first"
foreach ($there in @($shortcuts.Values) + $AllUsersKey + $allUsersFolder + $allUsersShortcut) {
    Assert-That (-not (Test-Path $there)) "$there already exists; remove it first"
}
Assert-That (-not (Test-RunningMark)) "a copy in $installDir is running; quit it first"

Remove-Scratch
New-Item -ItemType Directory -Force $scratch | Out-Null
$common = $silent + @("/DIR=`"$installDir`"", '/TASKS=desktopicon')
# A new account has no such key yet.
if (-not (Test-Path $runKey)) { New-Item $runKey | Out-Null }
# Your own start-at-logon entry: the uninstall below removes the value, so it is put back after.
$savedRun = (Get-ItemProperty $runKey).'burnwarden'
$savedLegacyRun = (Get-ItemProperty $runKey).$LegacyName
$running = $null
$passed = $false
try {
    Invoke-Setup ($common + '/CURRENTUSER' + "/LOG=`"$scratch\install.log`"")
    Test-Installed
    Write-Output 'install: ok'

    Invoke-Setup ($common + "/LOG=`"$scratch\reinstall.log`"")
    Test-Installed
    Write-Output 'reinstall: ok'

    # Setup closes a running copy itself (CloseOwnCopies in burnwarden.iss) and replaces its program. The
    # copy quits cleanly (exit code 0, not killed), whether in the tray never opened, with its
    # window open, or with its window closed to the tray (kept, hidden).
    $config = Join-Path $scratch 'home\config'
    New-Item -ItemType Directory -Force $config | Out-Null
    # Without a byte-order mark, which Windows PowerShell's utf8 writes and JSON refuses.
    [IO.File]::WriteAllText((Join-Path $config 'settings.json'), '{"version":1,"system":{"close_to_tray":true}}')
    foreach ($shown in 'tray', 'window', 'closed') {
        $running = Start-Installed $(if ($shown -eq 'tray') { 'tray' } else { 'window' })
        if ($shown -eq 'closed') { Close-ToTray $running }
        Invoke-Setup ($common + "/LOG=`"$scratch\over-running-$shown.log`"")
        Assert-That ($running.WaitForExit(10000)) "setup left the running copy ($shown) running"
        Assert-That ($running.ExitCode -eq 0) "the running copy ($shown) ended with $($running.ExitCode), not a clean quit"
        Test-Installed
        Write-Output "reinstall over a running copy ($shown): ok"
    }

    # Another program with the installed one open, as an antivirus or a backup has it for a moment, is left alone while
    # Setup closes the running copy.
    $running = Start-Installed 'tray'
    $ready = Join-Path $scratch 'reading'
    $reader = Start-Tracked 'powershell' @('-NoProfile', '-NonInteractive', '-Command',
        "`"`$f = [IO.File]::Open('$exePath', 'Open', 'Read', 'ReadWrite, Delete'); Set-Content '$ready' x; Start-Sleep 120; `$f.Close()`"")
    try {
        $deadline = (Get-Date).AddSeconds(30)
        while (-not (Test-Path $ready) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 100 }
        Assert-That (Test-Path $ready) 'the program that reads the installed one didn''t start'
        Invoke-Setup ($common + "/LOG=`"$scratch\over-reader.log`"")
        Assert-That ($running.WaitForExit(10000) -and $running.ExitCode -eq 0) 'the running copy didn''t quit cleanly'
        Assert-That (-not $reader.HasExited) 'setup closed another program that had the installed one open'
        Test-Installed
    } finally { Stop-Process -Id $reader.Id -Force -ErrorAction SilentlyContinue }
    Write-Output 'reinstall while another program reads the installed one: ok'

    # The app's own update: it starts Setup with these switches and closes. Setup waits for it to
    # end, installs, renames shortcuts whose spelling differs only in case, deletes the note and
    # reopens the app as it was. The paths have a space, quoted whole as the app's command line does.
    $updates = Join-Path $scratch 'up dates'
    New-Item -ItemType Directory -Force $updates | Out-Null
    $note = Join-Path $updates 'burnwarden-setup-pending.txt'
    foreach ($shortcut in $shortcuts.Values) {
        $odd = Join-Path (Split-Path $shortcut) ((Split-Path $shortcut -Leaf).ToLowerInvariant())
        [IO.File]::Move($shortcut, "$shortcut.tmp")
        [IO.File]::Move("$shortcut.tmp", $odd)
    }
    $running = Start-Installed 'tray'
    Set-Content -Path $note -Value 'pending'
    $setup = Start-Update 60
    Start-Sleep -Seconds 2
    Assert-That (-not $setup.HasExited) 'setup didn''t wait for the closing copy'
    Assert-That (-not $running.HasExited) 'setup closed the copy instead of waiting for it'
    Stop-Installed $running
    Assert-That ($setup.WaitForExit(120000)) 'the update''s setup didn''t finish'
    Assert-That ($setup.ExitCode -eq 0) "the update's setup exited with $($setup.ExitCode)"
    Assert-That (-not (Test-Path $note)) 'setup left the update''s note'
    Test-Installed
    foreach ($shortcut in $shortcuts.Values) {
        # Listed, not asked for by path: only a listing gives the spelling on disk.
        $onDisk = (Get-ChildItem (Split-Path $shortcut) -Filter (Split-Path $shortcut -Leaf)).Name
        Assert-That ($onDisk -ceq (Split-Path $shortcut -Leaf)) "a shortcut kept its old spelling: $onDisk"
    }
    $running = Wait-Reopened
    Write-Output 'the app''s own update: waits for it, renews the shortcuts, reopens it in the tray: ok'

    # A copy that doesn't close in time: Setup stops before changing anything, the note stays (the
    # app reads it as a failed update), and the copy runs on.
    Set-Content -Path $note -Value 'pending'
    $setup = Start-Update 2
    Assert-That ($setup.WaitForExit(60000)) 'the update''s setup didn''t give up'
    Assert-That ($setup.ExitCode -ne 0) 'setup went on although the copy was still running'
    Assert-That (Test-Path $note) 'setup deleted the note of an update it didn''t finish'
    Assert-That (-not $running.HasExited) 'setup closed the copy although it gave up'
    Stop-Installed $running
    $deadline = (Get-Date).AddSeconds(10)
    while ((Test-RunningMark) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-RunningMark)) 'setup opened a second copy although one was still running'
    Remove-Item $note
    Write-Output 'the app''s own update gives up on a copy that doesn''t close: ok'

    Test-OpenElsewhere

    # Uninstall refuses while the program runs, and leaves everything in place.
    $running = Start-Installed
    Assert-That (Test-RunningMark -Everywhere) 'the installed program isn''t marked running for other sessions'
    Assert-That ((Invoke-Uninstall) -ne 0) 'the uninstaller went ahead while the program was running'
    Test-Installed
    Stop-Installed $running
    Write-Output 'uninstall refused while running: ok'

    # What an interrupted update can leave beside the program goes with the uninstall too.
    foreach ($suffix in '.old', '.new', '.probe') { Set-Content -Path "$exePath$suffix" -Value 'left by an update' }
    Set-Content -Path (Join-Path $installDir 'burnwarden-update-setup-9.9.9.exe') -Value 'left by an update'
    # The entry the app writes when start at logon is switched on, for this installed copy.
    Set-ItemProperty -Path $runKey -Name 'burnwarden' -Value "`"$installDir\burnwarden.exe`" --minimized"
    $code = Invoke-Uninstall
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    # The uninstaller finishes by deleting itself from a copy that runs on after it exits.
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir"
    Assert-That (-not (Test-Path $UninstallKey)) 'the installed-app record was left'
    $left = (Get-ItemProperty $runKey).PSObject.Properties.Name -contains 'burnwarden'
    Assert-That (-not $left) 'the start-at-logon entry was left'
    foreach ($shortcut in $shortcuts.Values) { Assert-That (-not (Test-Path $shortcut)) "$shortcut was left" }
    Write-Output 'uninstall: ok'

    # A portable copy's entry has the same name: uninstalling the installed copy leaves it.
    Invoke-Setup ($common + '/CURRENTUSER' + "/LOG=`"$scratch\portable-entry.log`"")
    Set-ItemProperty -Path $runKey -Name 'burnwarden' -Value '"D:\elsewhere\burnwarden.exe" --minimized'
    $code = Invoke-Uninstall
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    # The work is done by a copy that runs on after it exits: wait for it before looking.
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir"
    $kept = (Get-ItemProperty $runKey).'burnwarden'
    Assert-That ($kept -eq '"D:\elsewhere\burnwarden.exe" --minimized') "a portable copy's start-at-logon entry was changed: $kept"
    Remove-ItemProperty -Path $runKey -Name 'burnwarden'
    Write-Output 'uninstall leaves a portable copy''s logon entry: ok'

    # claudemeter's program (a stand-in: this program under the old name) running in the folder:
    # Setup closes it and removes it. Its shortcuts and logon entry too, unless BurnWarden or
    # claudemeter is really installed here, whose own would share those names.
    Invoke-Setup ($common + '/CURRENTUSER' + "/LOG=`"$scratch\legacy-install.log`"")
    Copy-Item $exePath $legacyExePath
    $running = Start-Installed 'tray' -Program $legacyExePath
    if (-not $besideReal) { New-LegacyLeftovers }
    Invoke-Setup ($common + "/LOG=`"$scratch\legacy-takeover.log`"")
    Assert-That ($running.WaitForExit(10000)) 'setup left claudemeter''s running program running'
    Assert-That ($running.ExitCode -eq 0) "claudemeter's program ended with $($running.ExitCode), not a clean quit"
    Assert-That (-not (Test-Path $legacyExePath)) "claudemeter's program was left: $legacyExePath"
    if (-not $besideReal) { Test-LegacyTakenOver }
    Write-Output 'takes over claudemeter''s program: ok'
    Assert-That ((Invoke-Uninstall) -eq 0) 'the uninstall after the takeover failed'
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir after the takeover"

    if ($Previous) {
        # The older release, running with its window open, upgraded in place by this one. When it is
        # claudemeter (the name before 0.4.0), started at logon too, its program, shortcuts and
        # logon entry must become this one's.
        Invoke-Setup ($common + '/CURRENTUSER' + "/LOG=`"$scratch\previous.log`"") (Resolve-Path $Previous).Path
        $isLegacy = Test-Path $legacyExePath
        $previousProgram = if ($isLegacy) { $legacyExePath } else { $exePath }
        Assert-That (Test-Path $previousProgram) "the older release didn't install into $installDir"
        if ($isLegacy) { Set-ItemProperty -Path $runKey -Name $LegacyName -Value "`"$legacyExePath`" --minimized" }
        $running = Start-Installed 'window' -Plain -Program $previousProgram
        Invoke-Setup ($common + "/LOG=`"$scratch\upgrade.log`"")
        Assert-That ($running.WaitForExit(10000)) 'the upgrade left the older copy running'
        Test-Installed
        if ($isLegacy) { Test-LegacyTakenOver }
        $records = @(Get-ChildItem (Split-Path $UninstallKey) | Where-Object { (Get-ItemProperty $_.PSPath).DisplayName -eq $displayName })
        Assert-That ($records.Count -eq 1) "$($records.Count) installed-app records after the upgrade"
        Assert-That (-not (Test-Path $AllUsersKey)) 'the upgrade added an all-users record'
        Assert-That ((Invoke-Uninstall) -eq 0) 'the uninstall after the upgrade failed'
        $deadline = (Get-Date).AddSeconds(20)
        while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
        Assert-That (-not (Test-Path $installDir)) "files were left in $installDir after the upgrade"
        Write-Output 'upgrade over the previous release: ok'
    }

    $me = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    if ($me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        Test-AllUsers
        Write-Output 'install for all users by default, reinstall and uninstall: ok'
    }
    else { Write-Warning 'the all-users install was not tested: it needs administrator rights' }
    $passed = $true
}
finally {
    # Every copy from the test's folder, not only the one last started: a failure part-way may
    # leave one Setup reopened running.
    # Each on its own: one that ended meanwhile mustn't keep the others running.
    $copies = @(Get-CimInstance Win32_Process -Filter "Name = 'burnwarden.exe' or Name = '$LegacyName.exe'" |
        Where-Object { $_.ExecutablePath -like "$installDir\*" })
    foreach ($copy in $copies) {
        try { Stop-Process -Id $copy.ProcessId -Force -ErrorAction Stop }
        catch { if (Get-Process -Id $copy.ProcessId -ErrorAction SilentlyContinue) { Write-Warning "the test copy $($copy.ProcessId) couldn't be stopped: $_" } }
    }
    # A failure part-way leaves a real record and shortcuts: take them away again.
    if (Test-Path $uninstaller) {
        $code = Invoke-Uninstall
        if ($code -ne 0) { Write-Warning "the test installation's uninstaller exited with $code; remove it by hand" }
        Start-Sleep -Seconds 2
    }
    # Your entry as it was: put back, or, if you had none, the test's own taken away.
    if ($null -ne $savedRun) { Set-ItemProperty -Path $runKey -Name 'burnwarden' -Value $savedRun }
    elseif ((Get-ItemProperty $runKey).PSObject.Properties.Name -contains 'burnwarden') {
        Remove-ItemProperty -Path $runKey -Name 'burnwarden'
    }
    if ($null -ne $savedLegacyRun) { Set-ItemProperty -Path $runKey -Name $LegacyName -Value $savedLegacyRun }
    elseif ((Get-ItemProperty $runKey).PSObject.Properties.Name -contains $LegacyName) {
        Remove-ItemProperty -Path $runKey -Name $LegacyName
    }
    # A failure keeps Setup's logs, which the scratch folder would take with it.
    if (-not $passed) {
        $kept = Join-Path $buildRoot 'installer-test-logs'
        New-Item -ItemType Directory -Force $kept | Out-Null
        # Recursive: the own-update runs log into the scratch updates folder; named by their folder,
        # so two setup.log files don't overwrite each other.
        try {
            Get-ChildItem $scratch -Filter '*.log' -Recurse -ErrorAction Stop | ForEach-Object {
                $name = ($_.FullName.Substring($scratch.Length).TrimStart('\') -replace '[\\ ]', '-')
                Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $kept $name) -ErrorAction Stop
            }
        }
        catch { Write-Warning "Setup's logs couldn't be kept: $_" }
        Write-Output "Setup's logs are kept in $kept"
    }
    # Said, not thrown: an error here would replace the failure that brought the test here.
    try { Remove-Scratch } catch { Write-Warning "the scratch folder couldn't be removed: $_" }
}
Write-Output "installer test passed: $Installer"
