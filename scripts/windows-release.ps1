<#
.SYNOPSIS
Build and test a local, unsigned x64 Windows package from committed sources.
.EXAMPLE
.\scripts\windows-release.ps1 -Output .\dist
.EXAMPLE
.\scripts\windows-release.ps1 -Output .\dist -PortableOnly -Offline -PatchCache "$env:USERPROFILE\.cargo"
.EXAMPLE
.\scripts\windows-release.ps1 -Output .\dist -UpgradeFrom $priorZip -UpgradeFromSha256 $zipHash -UpgradeFromMsi $priorMsi -UpgradeFromMsiSha256 $msiHash
.NOTES
Requires Rust MSVC with rust-docs, Visual Studio C++ Build Tools, Python 3.11+,
Node for the desktop extension, and WiX 3 for MSI. Runs no product installation.
The target cache is temporary unless CARGO_TARGET_DIR has been set explicitly.
#>
[CmdletBinding()]
param(
    [string]$Output = (Join-Path $PSScriptRoot '..\dist'),
    [ValidateSet('desktop','headless')][string]$Flavor = 'desktop',
    [string]$Python = 'python',
    [string]$PatchCache,
    [string]$ReportDirectory,
    [string]$UpgradeFrom,
    [string]$UpgradeFromSha256,
    [string]$UpgradeFromMsi,
    [string]$UpgradeFromMsiSha256,
    [switch]$PortableOnly,
    [switch]$Offline
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'windows-build-env.ps1')
$options = @('--output', $Output, '--flavor', $Flavor)
if ($PortableOnly) { $options += '--portable-only' }
if ($Offline) { $options += '--offline' }
if ($ReportDirectory) { $options += @('--report-directory', $ReportDirectory) }
if ($PatchCache) { $options += @('--patch-cache', $PatchCache) }
if ($UpgradeFrom) { $options += @('--upgrade-from', $UpgradeFrom) }
if ($UpgradeFromSha256) { $options += @('--upgrade-from-sha256', $UpgradeFromSha256.ToLowerInvariant()) }
if ($UpgradeFromMsi) { $options += @('--upgrade-from-msi', $UpgradeFromMsi) }
if ($UpgradeFromMsiSha256) { $options += @('--upgrade-from-msi-sha256', $UpgradeFromMsiSha256.ToLowerInvariant()) }
& $Python -X utf8 -B (Join-Path $PSScriptRoot '..\packaging\windows_release.py') @options
if ($LASTEXITCODE -ne 0) { throw 'Liquid release checks failed.' }
