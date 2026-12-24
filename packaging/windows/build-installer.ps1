<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.725589
+ Revised: 	2026/12/24 18:54:03.154356
#>

# Builds the Windows installer with Inno Setup 6: for all users, or for one when its dialog is told so.
#
#   powershell -File packaging\windows\build-installer.ps1 [-Binary <burnwarden.exe>] [-OutputDir <folder>] [-TestIdentity]
#
# The version comes from Cargo.toml; the output is dist\burnwarden-<version>-windows-x86_64-setup.exe.
# -TestIdentity builds the installer test's own copy (another id, name and shortcuts), which
# installs beside a real installation without touching it; never release it.
param(
    [string]$Binary = (Join-Path $PSScriptRoot '..\..\target\release\burnwarden.exe'),
    [string]$OutputDir = (Join-Path $PSScriptRoot '..\..\dist'),
    [switch]$TestIdentity
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'common.ps1')

$version = Get-AppVersion
$Binary = (Resolve-Path $Binary).Path
New-Item -ItemType Directory -Force $OutputDir | Out-Null
$OutputDir = (Resolve-Path $OutputDir).Path

$numeric = ($version -split '[-+]')[0]
$compiler = Find-InnoCompiler
$defines = @("/DAppVersion=$version", "/DNumericVersion=$numeric", "/DSourceExe=$Binary", "/DOutputDir=$OutputDir")
if ($TestIdentity) { $defines += @("/DAppGuid=$TestAppGuid", "/DAppDisplayName=$TestAppDisplayName") }
& $compiler /Qp @defines (Join-Path $PSScriptRoot 'burnwarden.iss') | Out-Host
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }

$installer = Join-Path $OutputDir "burnwarden-$version-windows-x86_64-setup.exe"
if (-not (Test-Path $installer)) { throw "the installer wasn't produced: $installer" }
Write-Output $installer
