<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.836861
+ Revised: 	2026/12/24 18:54:03.667371
#>

# Shared by build-installer.ps1 and test-installer.ps1.

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
# Must equal AppGuid in burnwarden.iss and APP_ID in crates/model/update/src/registration.rs.
$AppGuid = 'EFEE1958-81B0-4EFF-A902-A4AD91C02B5E'
$AppDisplayName = 'BurnWarden'
# The app's name up to 0.3.1 (LegacyName in burnwarden.iss): an older release installs under it.
$LegacyName = 'claudemeter'
# The identity the installer test gives its own build when BurnWarden is really installed, so the
# two never share a record, shortcuts or a name (burnwarden.iss takes them as /D defines).
$TestAppGuid = '6C1D3B5E-2F47-4A8B-9E21-7D0C4F8A3B96'
$TestAppDisplayName = 'BurnWarden installer test'

# This user's installed-app record, or with -Hive HKLM the all-users one.
function Get-UninstallKey([string]$guid = $AppGuid, [string]$Hive = 'HKCU') {
    "${Hive}:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{$guid}_is1"
}
$UninstallKey = Get-UninstallKey
$AllUsersKey = Get-UninstallKey -Hive 'HKLM'

function Get-AppVersion {
    $manifest = Get-Content (Join-Path $RepoRoot 'Cargo.toml') -Raw
    $section = [regex]::Match($manifest, '(?ms)^\[workspace\.package\](.*?)^\[').Groups[1].Value
    $match = [regex]::Match($section, '(?m)^version\s*=\s*"([^"]+)"')
    if (-not $match.Success) { throw 'no version under [workspace.package] in Cargo.toml' }
    $match.Groups[1].Value
}

function Find-InnoCompiler {
    $command = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
        (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path $candidate)) { return $candidate }
    }
    throw 'Inno Setup 6 was not found. Install it with: winget install JRSoftware.InnoSetup (or choco install innosetup)'
}

function Get-Shortcuts([string]$name = $AppDisplayName) {
    @{
        StartMenu = Join-Path ([Environment]::GetFolderPath('Programs')) "$name.lnk"
        Desktop   = Join-Path ([Environment]::GetFolderPath('Desktop')) "$name.lnk"
    }
}

function Get-AllUsersShortcuts([string]$name = $AppDisplayName) {
    @{
        StartMenu = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) "$name.lnk"
        Desktop   = Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) "$name.lnk"
    }
}
