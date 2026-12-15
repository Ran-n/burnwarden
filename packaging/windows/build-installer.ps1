<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.725589
+ Revised: 	2026/12/15 11:20:01.781440
#>

# Builds the per-user Windows installer with Inno Setup 6.
#
#   powershell -File packaging\windows\build-installer.ps1 [-Binary <claudemeter.exe>] [-OutputDir <folder>] [-TestIdentity]
#
# The version comes from Cargo.toml; the output is dist\claudemeter-<version>-windows-x86_64-setup.exe.
# -TestIdentity builds the installer test's own copy (another id, name and shortcuts), which
# installs beside a real installation without touching it; never release it.
param(
    [string]$Binary = (Join-Path $PSScriptRoot '..\..\target\release\claudemeter.exe'),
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
& $compiler /Qp @defines (Join-Path $PSScriptRoot 'claudemeter.iss') | Out-Host
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }

$installer = Join-Path $OutputDir "claudemeter-$version-windows-x86_64-setup.exe"
if (-not (Test-Path $installer)) { throw "the installer wasn't produced: $installer" }
Write-Output $installer
