<#
Copyright (c) 2026 CapStudio Contributors
Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
See LICENSE in the repository root for details.

.SYNOPSIS
    Generates a 10-year self-signed Authenticode certificate for CapStudio Windows MSIX local development packaging.
.DESCRIPTION
    Creates a self-signed code signing certificate, exports PFX and CER files,
    and installs the certificate into both LocalMachine\TrustedPeople and LocalMachine\Root stores.
    IMPORTANT: This self-signed certificate is strictly for LOCAL DEVELOPMENT AND SIDELOADING ONLY.
    DO NOT use this certificate for Microsoft Store submission or public production releases.
    Microsoft Store requires packages to be signed with a trusted commercial certificate or
    submitted unsigned for Microsoft Store automated certificate ingestion.
.EXAMPLE
    $env:CAPSTUDIO_CERT_PASSWORD = "capstudio-release-cert"
    .\create_cert.ps1
#>

# ============================================================
# CapStudio Code Signing Certificate Generator
# LOCAL DEVELOPMENT ONLY — NOT FOR STORE SUBMISSION
# Run this script ONCE as Administrator in PowerShell.
# Right-click PowerShell -> "Run as Administrator"
# Then:
#   $env:CAPSTUDIO_CERT_PASSWORD = "<choose a password>"
#   .\create_cert.ps1
# ============================================================

$ErrorActionPreference = 'Stop'

# Step 0: Administrator Elevation Check
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "ERROR: This script must be run as Administrator." -ForegroundColor Red
    Write-Host "Right-click PowerShell > 'Run as Administrator', then run this script." -ForegroundColor Yellow
    exit 1
}

if (-not $env:CAPSTUDIO_CERT_PASSWORD) {
    Write-Host "ERROR: Set the CAPSTUDIO_CERT_PASSWORD environment variable first." -ForegroundColor Red
    Write-Host '  Example: $env:CAPSTUDIO_CERT_PASSWORD = "your-chosen-password"' -ForegroundColor Yellow
    exit 1
}

$certSubject = "CN=CapStudio, O=Local AI, C=IN"
$pfxPassword  = ConvertTo-SecureString -String $env:CAPSTUDIO_CERT_PASSWORD -Force -AsPlainText
$pfxPath      = "$PSScriptRoot\capstudio_cert.pfx"
$cerPath      = "$PSScriptRoot\CapStudio-MSIX-Certificate.cer"

Write-Host ""
Write-Host "Generating self-signed code signing certificate (10-year validity)..." -ForegroundColor Cyan
Write-Host "  Subject : $certSubject"
Write-Host "  Output  : $pfxPath"
Write-Host ""

# Step 1: Create the self-signed certificate in LocalMachine\My (10 years)
$cert = New-SelfSignedCertificate `
    -Type Custom `
    -Subject $certSubject `
    -KeyUsage DigitalSignature `
    -FriendlyName "CapStudio Code Signing" `
    -CertStoreLocation "Cert:\LocalMachine\My" `
    -NotAfter (Get-Date).AddYears(10) `
    -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")

Write-Host "Certificate created. Thumbprint: $($cert.Thumbprint)" -ForegroundColor Green

# Step 2: Export to PFX file
Export-PfxCertificate `
    -Cert "Cert:\LocalMachine\My\$($cert.Thumbprint)" `
    -FilePath $pfxPath `
    -Password $pfxPassword | Out-Null

Write-Host "Certificate exported to: $pfxPath" -ForegroundColor Green

# Step 2b: Export public .cer certificate (distributable with MSIX for 1-click trust)
Export-Certificate -Cert "Cert:\LocalMachine\My\$($cert.Thumbprint)" -FilePath $cerPath | Out-Null
Write-Host "Public certificate exported to: $cerPath" -ForegroundColor Green

# Step 3: Install to TrustedPeople and Trusted Root so Windows trusts sideloading and the installer
Import-PfxCertificate `
    -FilePath $pfxPath `
    -Password $pfxPassword `
    -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null

Import-PfxCertificate `
    -FilePath $pfxPath `
    -Password $pfxPassword `
    -CertStoreLocation Cert:\LocalMachine\Root | Out-Null

Write-Host "Certificate installed to Trusted People and Trusted Root." -ForegroundColor Green
Write-Host ""
Write-Host "Done! You can now run: dart run msix:create" -ForegroundColor Yellow
Write-Host "The installer will show: Publisher: CapStudio" -ForegroundColor Cyan
Write-Host ""
