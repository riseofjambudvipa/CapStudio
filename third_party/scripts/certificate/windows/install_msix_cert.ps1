<#
Copyright (c) 2026 CapStudio Contributors
Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
See LICENSE in the repository root for details.

.SYNOPSIS
    Installs the CapStudio MSIX Authenticode certificate into Windows certificate stores for local development.
.DESCRIPTION
    Imports the self-signed developer certificate into both LocalMachine\TrustedPeople
    (enabling sideloading) and LocalMachine\Root (suppressing publisher warnings).
    IMPORTANT: This certificate is for LOCAL DEVELOPMENT and testing ONLY.
    DO NOT use self-signed certificates for Microsoft Store submission.
.PARAMETER PfxPath
    Path to the PFX certificate file. Defaults to third_party/scripts/certificate/windows/capstudio_cert.pfx.
.PARAMETER Password
    Password for the certificate. Defaults to $env:CAPSTUDIO_CERT_PASSWORD if set, otherwise 'capstudio-release-cert'.
.EXAMPLE
    .\third_party\scripts\certificate\windows\install_msix_cert.ps1
#>

# ============================================================
# CapStudio MSIX Certificate Installer
# LOCAL DEVELOPMENT ONLY — NOT FOR STORE SUBMISSION
# Run ONCE (as Administrator) so Windows trusts the CapStudio
# self-signed MSIX package on this machine.
# ============================================================

param(
    [string]$PfxPath = $(
        if (Test-Path "$PSScriptRoot\capstudio_cert.pfx") {
            "$PSScriptRoot\capstudio_cert.pfx"
        } else {
            "$PSScriptRoot\certificate\windows\capstudio_cert.pfx"
        }
    ),
    [string]$Password = $(if ($env:CAPSTUDIO_CERT_PASSWORD) { $env:CAPSTUDIO_CERT_PASSWORD } else { "capstudio-release-cert" })
)

$ErrorActionPreference = 'Stop'

# Proactively verify elevation
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "ERROR: This script must be run as Administrator." -ForegroundColor Red
    Write-Host "Right-click PowerShell > 'Run as Administrator', then run:" -ForegroundColor Yellow
    Write-Host "  .\third_party\scripts\certificate\windows\install_msix_cert.ps1" -ForegroundColor White
    exit 1
}

if (-not (Test-Path $PfxPath)) {
    Write-Host "ERROR: Certificate file not found at: $PfxPath" -ForegroundColor Red
    Write-Host "Please generate the certificate first using .\third_party\scripts\certificate\windows\create_cert.ps1" -ForegroundColor Yellow
    exit 1
}

$PfxPath = (Resolve-Path $PfxPath).Path
Write-Host ""
Write-Host "CapStudio MSIX Certificate Installer" -ForegroundColor Cyan
Write-Host "  PFX : $PfxPath"
Write-Host ""

$secPwd = ConvertTo-SecureString -String $Password -AsPlainText -Force

try {
    # TrustedPeople = allows sideloaded MSIX packages
    Import-PfxCertificate -FilePath $PfxPath -Password $secPwd `
        -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null

    # TrustedRoot = suppresses the "unknown publisher" chain warning
    Import-PfxCertificate -FilePath $PfxPath -Password $secPwd `
        -CertStoreLocation Cert:\LocalMachine\Root | Out-Null

    Write-Host "Certificate installed successfully." -ForegroundColor Green
    Write-Host "You can now install CapStudio-Windows-x64.msix by double-clicking it." -ForegroundColor Green
} catch {
    Write-Host "ERROR: $_" -ForegroundColor Red
    exit 1
}
Write-Host ""
