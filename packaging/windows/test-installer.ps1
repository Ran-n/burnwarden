<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.888284
+ Revised: 	2026/12/15 13:15:28.303793
#>

# Installs, reinstalls (also over a running copy: in the tray, with its window open, and closed to the tray) and
# uninstalls the Windows installer silently, checking each step, and that uninstalling a running
# copy is refused until it quits. With -Previous, it also installs that older release, starts it,
# and upgrades it in place with this one (one copy, one record, same folder).
#
#   powershell -File packaging\windows\test-installer.ps1 [-Installer <setup.exe>] [-Previous <older setup.exe>]
#
# Installs into a scratch folder under target\ and fails if the uninstaller leaves files, shortcuts
# or the installed-app record behind. Your own start-at-logon entry, if any, is put back afterwards.
# The running copy uses a scratch home. With claudemeter really installed (and running or not), it
# builds and tests the installer test's own copy of the installer instead, from the same program
# (target\release\claudemeter.exe): another id, name and shortcuts, so your installation is never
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
# A real installation (its record or a shortcut of its name) means testing under the test identity.
$realShortcuts = (Get-Shortcuts).Values | Where-Object { Test-Path $_ }
$besideReal = (Test-Path $UninstallKey) -or [bool]$realShortcuts
if ($besideReal) {
    Write-Output "claudemeter is installed here: testing the installer test's own build ('$TestAppDisplayName') beside it"
    $testBuild = Join-Path $buildRoot 'installer-test-build'
    $Installer = (& (Join-Path $PSScriptRoot 'build-installer.ps1') -OutputDir $testBuild -TestIdentity | Select-Object -Last 1)
    $displayName = $TestAppDisplayName
    $UninstallKey = Get-UninstallKey $TestAppGuid
    if ($Previous) {
        Write-Output 'upgrade from an older release: skipped (its installer has the real identity, which is installed here)'
        $Previous = $null
    }
} else {
    if (-not $Installer) { $Installer = Join-Path $RepoRoot "dist\claudemeter-$version-windows-x86_64-setup.exe" }
    $displayName = $AppDisplayName
}
$Installer = (Resolve-Path $Installer).Path
$installDir = Join-Path $scratch 'claudemeter'
$exePath = Join-Path $installDir 'claudemeter.exe'
$uninstaller = Join-Path $installDir 'unins000.exe'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$shortcuts = Get-Shortcuts $displayName
$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')

Add-Type -Namespace Win32 -Name Mutex -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr OpenMutexW(uint access, bool inherit, string name);
[DllImport("kernel32.dll")]
public static extern bool CloseHandle(System.IntPtr handle);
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

function Invoke-Setup([string[]]$arguments, [string]$setup = $Installer) {
    $process = Start-Process -FilePath $setup -ArgumentList $arguments -Wait -PassThru
    Assert-That ($process.ExitCode -eq 0) "setup exited with $($process.ExitCode)"
}

function Invoke-Uninstall {
    (Start-Process -FilePath $uninstaller -ArgumentList $silent -Wait -PassThru).ExitCode
}

function Get-ShortcutTarget([string]$path) {
    (New-Object -ComObject WScript.Shell).CreateShortcut($path).TargetPath
}

# Whether the running mark of a copy in the scratch install folder exists: the mutex its
# uninstaller checks (folder_mutex_name in crates/platform/desktop/src/running_mark.rs). A copy
# running anywhere else, yours included, has another. -Plain looks for the plain mark instead,
# the only one 0.2.x holds (the upgrade case runs only where no other copy is installed).
function Test-RunningMark([switch]$Plain) {
    # A-Z only, as Inno Setup's Lowercase and the app's to_ascii_lowercase do.
    $folder = [regex]::Replace($installDir, '[A-Z]', { param($m) $m.Value.ToLowerInvariant() }).Replace('\', '/').Replace(',', ';').TrimEnd('/')
    $name = if ($Plain) { 'claudemeter-running' } else { "claudemeter-running:$folder" }
    # SYNCHRONIZE access is enough to see that it exists.
    $handle = [Win32.Mutex]::OpenMutexW(0x00100000, $false, $name)
    if ($handle -eq [IntPtr]::Zero) { return $false }
    [Win32.Mutex]::CloseHandle($handle) | Out-Null
    $true
}

# Starts the installed program on a scratch home (its own settings; a set home leaves the logon
# entry alone), in the tray or with its window open ('window'), and waits until it marks itself
# running (-Plain: an older release, which holds only the plain mark).
function Start-Installed([string]$shown = 'tray', [switch]$Plain) {
    $previous = $env:CLAUDEMETER_HOME
    $env:CLAUDEMETER_HOME = Join-Path $scratch 'home'
    # Windows PowerShell refuses an empty -ArgumentList, so it is passed only when there is one.
    $start = @{ FilePath = $exePath; PassThru = $true }
    if ($shown -ne 'window') { $start.ArgumentList = @('--minimized') }
    try { $process = Start-Process @start }
    finally { $env:CLAUDEMETER_HOME = $previous }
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

function Stop-Installed($process) {
    if ($process -and -not $process.HasExited) {
        $process.Kill()
        $process.WaitForExit(10000) | Out-Null
    }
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
    Assert-That ($printed -eq "claudemeter $($record.DisplayVersion)") "--version printed '$printed', the record says $($record.DisplayVersion)"
    Assert-That ($record.DisplayVersion -eq $version) "the record says $($record.DisplayVersion), the manifest $version"
    # The program's own details, as Explorer shows them.
    $details = (Get-Item $exePath).VersionInfo
    Assert-That ($details.ProductVersion -eq $version) "the program's details say $($details.ProductVersion), the manifest $version"
    Assert-That ($details.CompanyName -eq 'Breren') "the program's details name '$($details.CompanyName)' as the company"
}

# What this test installs must not be there already: it would be overwritten and then removed.
Assert-That (-not (Test-Path $UninstallKey)) "'$displayName' is installed on this account (left by a test that was stopped?); uninstall it first"
foreach ($shortcut in $shortcuts.Values) {
    Assert-That (-not (Test-Path $shortcut)) "$shortcut already exists; remove it first"
}
Assert-That (-not (Test-RunningMark)) "a copy in $installDir is running; quit it first"

Remove-Scratch
New-Item -ItemType Directory -Force $scratch | Out-Null
$common = $silent + @("/DIR=`"$installDir`"", '/TASKS=desktopicon')
# Your own start-at-logon entry: the uninstall below removes the value, so it is put back after.
$savedRun = (Get-ItemProperty $runKey).'claudemeter'
$running = $null
try {
    Invoke-Setup ($common + "/LOG=`"$scratch\install.log`"")
    Test-Installed
    Write-Output 'install: ok'

    Invoke-Setup ($common + "/LOG=`"$scratch\reinstall.log`"")
    Test-Installed
    Write-Output 'reinstall: ok'

    # Setup closes a running copy itself (CloseApplications=force) and replaces its program. The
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

    # Uninstall refuses while the program runs, and leaves everything in place.
    $running = Start-Installed
    Assert-That ((Invoke-Uninstall) -ne 0) 'the uninstaller went ahead while the program was running'
    Test-Installed
    Stop-Installed $running
    Write-Output 'uninstall refused while running: ok'

    # What an interrupted update can leave beside the program goes with the uninstall too.
    foreach ($suffix in '.old', '.new', '.probe') { Set-Content -Path "$exePath$suffix" -Value 'left by an update' }
    # The entry the app writes when start at logon is switched on, for this installed copy.
    Set-ItemProperty -Path $runKey -Name 'claudemeter' -Value "`"$installDir\claudemeter.exe`" --minimized"
    $code = Invoke-Uninstall
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    # The uninstaller finishes by deleting itself from a copy that runs on after it exits.
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir"
    Assert-That (-not (Test-Path $UninstallKey)) 'the installed-app record was left'
    $left = (Get-ItemProperty $runKey).PSObject.Properties.Name -contains 'claudemeter'
    Assert-That (-not $left) 'the start-at-logon entry was left'
    foreach ($shortcut in $shortcuts.Values) { Assert-That (-not (Test-Path $shortcut)) "$shortcut was left" }
    Write-Output 'uninstall: ok'

    # A portable copy's entry has the same name: uninstalling the installed copy leaves it.
    Invoke-Setup ($common + "/LOG=`"$scratch\portable-entry.log`"")
    Set-ItemProperty -Path $runKey -Name 'claudemeter' -Value '"D:\elsewhere\claudemeter.exe" --minimized'
    $code = Invoke-Uninstall
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    # The work is done by a copy that runs on after it exits: wait for it before looking.
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir"
    $kept = (Get-ItemProperty $runKey).'claudemeter'
    Assert-That ($kept -eq '"D:\elsewhere\claudemeter.exe" --minimized') "a portable copy's start-at-logon entry was changed: $kept"
    Remove-ItemProperty -Path $runKey -Name 'claudemeter'
    Write-Output 'uninstall leaves a portable copy''s logon entry: ok'

    if ($Previous) {
        # The older release, running with its window open, upgraded in place by this one.
        Invoke-Setup ($common + "/LOG=`"$scratch\previous.log`"") (Resolve-Path $Previous).Path
        Assert-That (Test-Path $exePath) "the older release didn't install into $installDir"
        $running = Start-Installed 'window' -Plain
        Invoke-Setup ($common + "/LOG=`"$scratch\upgrade.log`"")
        Assert-That ($running.WaitForExit(10000)) 'the upgrade left the older copy running'
        Test-Installed
        $records = @(Get-ChildItem (Split-Path $UninstallKey) | Where-Object { (Get-ItemProperty $_.PSPath).DisplayName -eq $displayName })
        Assert-That ($records.Count -eq 1) "$($records.Count) installed-app records after the upgrade"
        Write-Output 'upgrade over the previous release: ok'
    }
}
finally {
    Stop-Installed $running
    # A failure part-way leaves a real record and shortcuts: take them away again.
    if (Test-Path $uninstaller) {
        Invoke-Uninstall | Out-Null
        Start-Sleep -Seconds 2
    }
    # Your entry as it was: put back, or, if you had none, the test's own taken away.
    if ($null -ne $savedRun) { Set-ItemProperty -Path $runKey -Name 'claudemeter' -Value $savedRun }
    elseif ((Get-ItemProperty $runKey).PSObject.Properties.Name -contains 'claudemeter') {
        Remove-ItemProperty -Path $runKey -Name 'claudemeter'
    }
    # Said, not thrown: an error here would replace the failure that brought the test here.
    try { Remove-Scratch } catch { Write-Warning "the scratch folder couldn't be removed: $_" }
}
Write-Output "installer test passed: $Installer"
