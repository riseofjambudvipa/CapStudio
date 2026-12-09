# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.

<#
.SYNOPSIS
    Downloads full-coverage Noto Sans CJK language fonts for CapStudio.

.DESCRIPTION
    Downloads comprehensive, full-character OTF/TTF regional fonts for Simplified
    Chinese (SC), Traditional Chinese (TC), Japanese (JP), and Korean (KR) into
    assets/fonts/languages/. Validates that every file exceeds 15 MB in size.

.PARAMETER Force
    Forces re-downloading even if valid font files already exist on disk.

.EXAMPLE
    .\download_cjk_full.ps1
    Verifies and downloads full CJK font binaries.

.EXAMPLE
    .\download_cjk_full.ps1 -Force
    Forces re-download of full CJK font files regardless of current presence.
#>

[CmdletBinding()]
param (
    [switch]$Force,
    [switch]$Help
)

if ($Help) {
    Get-Help $MyInvocation.MyCommand.Path -Full
    exit 0
}

$ErrorActionPreference = "Stop"

$ProjectRoot = (Resolve-Path "$PSScriptRoot\..\..\..").Path
$destDir = Join-Path $ProjectRoot "assets\fonts\languages"
if (-not (Test-Path $destDir)) { 
    New-Item -ItemType Directory -Force -Path $destDir | Out-Null 
}

# Full CJK fonts are ~17 MB each
$minCjkSizeBytes = 15 * 1MB # 15 MB (15,728,640 bytes)

$downloads = @(
    @{
        name = "Noto Sans SC (Simplified Chinese Full)"
        url  = "https://github.com/notofonts/noto-cjk/raw/main/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Bold.otf"
        dest = "NotoSansSC-Bold.ttf"
    },
    @{
        name = "Noto Sans JP (Japanese Full)"
        url  = "https://github.com/notofonts/noto-cjk/raw/main/Sans/OTF/Japanese/NotoSansCJKjp-Bold.otf"
        dest = "NotoSansJP-Bold.ttf"
    },
    @{
        name = "Noto Sans KR (Korean Full)"
        url  = "https://github.com/notofonts/noto-cjk/raw/main/Sans/OTF/Korean/NotoSansCJKkr-Bold.otf"
        dest = "NotoSansKR-Bold.ttf"
    },
    @{
        name = "Noto Sans TC (Traditional Chinese Full)"
        url  = "https://github.com/notofonts/noto-cjk/raw/main/Sans/OTF/TraditionalChinese/NotoSansCJKtc-Bold.otf"
        dest = "NotoSansTC-Bold.ttf"
    }
)

Write-Host "=== Downloading Full Noto CJK Fonts ===" -ForegroundColor Cyan
Write-Host "Destination: $destDir" -ForegroundColor Gray
Write-Host "Validation threshold: > $([math]::Round($minCjkSizeBytes / 1MB, 1)) MB per file" -ForegroundColor Gray
Write-Host ""

$failed = @()

foreach ($item in $downloads) {
    $destPath = Join-Path $destDir $item.dest
    if (-not $Force -and (Test-Path $destPath) -and (Get-Item $destPath).Length -ge $minCjkSizeBytes) {
        $mb = [math]::Round((Get-Item $destPath).Length / 1MB, 2)
        Write-Host "  [SKIP] $($item.dest) ($($item.name)) already present: $mb MB" -ForegroundColor Gray
        continue
    }

    Write-Host "Downloading $($item.dest) ($($item.name))..." -ForegroundColor Yellow
    curl.exe -fsSL --retry 3 -o $destPath $item.url
    if ($LASTEXITCODE -ne 0) {
        Remove-Item $destPath -Force -ErrorAction SilentlyContinue
        $failed += "$($item.dest) (curl error exit code $LASTEXITCODE)"
        continue
    }
    
    if (-not (Test-Path $destPath)) {
        $failed += "$($item.dest) (file not found on disk after download)"
        continue
    }

    $size = (Get-Item $destPath).Length
    if ($size -lt $minCjkSizeBytes) {
        Remove-Item $destPath -Force -ErrorAction SilentlyContinue
        $failed += "$($item.dest) (file size $size bytes is below minimum threshold of $minCjkSizeBytes bytes)"
        continue
    }
    
    $mb = [math]::Round($size / 1MB, 2)
    Write-Host "  [OK] $($item.dest) ($mb MB)" -ForegroundColor Green
}

Write-Host ""
if ($failed.Count -gt 0) {
    Write-Host "=== Errors Encountered ($($failed.Count)) ===" -ForegroundColor Red
    foreach ($err in $failed) {
        Write-Host "  [FAIL] $err" -ForegroundColor Red
    }
    throw "Full CJK font download failed for $($failed.Count) file(s)."
}

Write-Host "All full CJK fonts verified and downloaded successfully!" -ForegroundColor Green
