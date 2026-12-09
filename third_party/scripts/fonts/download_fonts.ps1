# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.

<#
.SYNOPSIS
    Downloads curated typography and language fonts for CapStudio.

.DESCRIPTION
    Downloads 27 design fonts and 21 localized Noto language fonts from the official
    Google Fonts OFL repository. Performs strict size validation and throws an error
    if any font fails to download.

.PARAMETER Force
    Forces re-download of all fonts even if valid files already exist.

.PARAMETER DesignOnly
    Downloads only the creative design fonts into assets/fonts/design/.

.PARAMETER LanguagesOnly
    Downloads only the localized Noto fonts into assets/fonts/languages/.

.EXAMPLE
    .\download_fonts.ps1
    Verifies and downloads all missing fonts.

.EXAMPLE
    .\download_fonts.ps1 -Force
    Re-downloads all fonts.
#>

[CmdletBinding()]
param (
    [switch]$Force,
    [switch]$DesignOnly,
    [switch]$LanguagesOnly,
    [switch]$Help
)

if ($Help) {
    Get-Help $MyInvocation.MyCommand.Path -Full
    exit 0
}

$ErrorActionPreference = "Stop"

$ProjectRoot = (Resolve-Path "$PSScriptRoot\..\..\..").Path
$DesignDest  = Join-Path $ProjectRoot "assets\fonts\design"
$LangDest    = Join-Path $ProjectRoot "assets\fonts\languages"

if (!(Test-Path -Path $DesignDest)) { New-Item -ItemType Directory -Force -Path $DesignDest | Out-Null }
if (!(Test-Path -Path $LangDest))   { New-Item -ItemType Directory -Force -Path $LangDest   | Out-Null }

$Base = "https://github.com/google/fonts/raw/main/ofl"

# ── Template / Creative Design Fonts (placed in assets/fonts/design/) ───────
$DesignFonts = [ordered]@{
    # Variable fonts (contain all weights)
    "Montserrat-Variable.ttf"      = "$Base/montserrat/Montserrat%5Bwght%5D.ttf"
    "Outfit-Variable.ttf"          = "$Base/outfit/Outfit%5Bwght%5D.ttf"
    "Raleway-Variable.ttf"         = "$Base/raleway/Raleway%5Bwght%5D.ttf"
    "Orbitron-Variable.ttf"        = "$Base/orbitron/Orbitron%5Bwght%5D.ttf"
    "Urbanist-Variable.ttf"        = "$Base/urbanist/Urbanist%5Bwght%5D.ttf"
    "Fraunces-Variable.ttf"        = "$Base/fraunces/Fraunces%5BSOFT%2CWONK%2Copsz%2Cwght%5D.ttf"
    "Gabarito-Variable.ttf"        = "$Base/gabarito/Gabarito%5Bwght%5D.ttf"
    "Oswald-Variable.ttf"          = "$Base/oswald/Oswald%5Bwght%5D.ttf"
    "Caveat-Variable.ttf"          = "$Base/caveat/Caveat%5Bwght%5D.ttf"
    "Exo2-Variable.ttf"            = "$Base/exo2/Exo2%5Bwght%5D.ttf"
    "Nunito-Variable.ttf"          = "$Base/nunito/Nunito%5Bwght%5D.ttf"
    "SpaceGrotesk-Variable.ttf"    = "$Base/spacegrotesk/SpaceGrotesk%5Bwght%5D.ttf"
    "PlayfairDisplay-Variable.ttf" = "$Base/playfairdisplay/PlayfairDisplay%5Bwght%5D.ttf"
    "DancingScript-Variable.ttf"   = "$Base/dancingscript/DancingScript%5Bwght%5D.ttf"
    # Static fonts (single weight)
    "Anton-Regular.ttf"            = "$Base/anton/Anton-Regular.ttf"
    "BebasNeue-Regular.ttf"        = "$Base/bebasneue/BebasNeue-Regular.ttf"
    "Bangers-Regular.ttf"          = "$Base/bangers/Bangers-Regular.ttf"
    "Poppins-Bold.ttf"             = "$Base/poppins/Poppins-Bold.ttf"
    "Poppins-ExtraBold.ttf"        = "$Base/poppins/Poppins-ExtraBold.ttf"
    "DMSerifDisplay-Regular.ttf"   = "$Base/dmserifdisplay/DMSerifDisplay-Regular.ttf"
    "ComicNeue-Bold.ttf"           = "$Base/comicneue/ComicNeue-Bold.ttf"
    "RubikGlitch-Regular.ttf"      = "$Base/rubikglitch/RubikGlitch-Regular.ttf"
    "Pacifico-Regular.ttf"         = "$Base/pacifico/Pacifico-Regular.ttf"
    "BlackHanSans-Regular.ttf"     = "$Base/blackhansans/BlackHanSans-Regular.ttf"
    "Righteous-Regular.ttf"        = "$Base/righteous/Righteous-Regular.ttf"
    "Lobster-Regular.ttf"          = "$Base/lobster/Lobster-Regular.ttf"
    "PressStart2P-Regular.ttf"     = "$Base/pressstart2p/PressStart2P-Regular.ttf"
}

# ── Noto Language Fonts (placed in assets/fonts/languages/) ─────────────────
$NotoFonts = [ordered]@{
    "NotoSans-Variable.ttf"            = "$Base/notosans/NotoSans%5Bwdth%2Cwght%5D.ttf"
    "NotoSansDevanagari-Variable.ttf"  = "$Base/notosansdevanagari/NotoSansDevanagari%5Bwdth%2Cwght%5D.ttf"
    "NotoSansArabic-Variable.ttf"      = "$Base/notosansarabic/NotoSansArabic%5Bwdth%2Cwght%5D.ttf"
    "NotoSansThai-Variable.ttf"        = "$Base/notosansthai/NotoSansThai%5Bwdth%2Cwght%5D.ttf"
    "NotoSansHebrew-Variable.ttf"      = "$Base/notosanshebrew/NotoSansHebrew%5Bwdth%2Cwght%5D.ttf"
    "NotoSansTamil-Variable.ttf"       = "$Base/notosanstamil/NotoSansTamil%5Bwdth%2Cwght%5D.ttf"
    "NotoSansTelugu-Variable.ttf"      = "$Base/notosanstelugu/NotoSansTelugu%5Bwdth%2Cwght%5D.ttf"
    "NotoSansBengali-Variable.ttf"     = "$Base/notosansbengali/NotoSansBengali%5Bwdth%2Cwght%5D.ttf"
    "NotoSansGujarati-Variable.ttf"    = "$Base/notosansgujarati/NotoSansGujarati%5Bwdth%2Cwght%5D.ttf"
    "NotoSansKannada-Variable.ttf"     = "$Base/notosanskannada/NotoSansKannada%5Bwdth%2Cwght%5D.ttf"
    "NotoSansMalayalam-Variable.ttf"   = "$Base/notosansmalayalam/NotoSansMalayalam%5Bwdth%2Cwght%5D.ttf"
    "NotoSansGurmukhi-Variable.ttf"    = "$Base/notosansgurmukhi/NotoSansGurmukhi%5Bwdth%2Cwght%5D.ttf"
    "NotoSansOriya-Variable.ttf"       = "$Base/notosansoriya/NotoSansOriya%5Bwdth%2Cwght%5D.ttf"
    "NotoSansSinhala-Variable.ttf"     = "$Base/notosanssinhala/NotoSansSinhala%5Bwdth%2Cwght%5D.ttf"
    "NotoSansMyanmar-Variable.ttf"     = "$Base/notosansmyanmar/NotoSansMyanmar%5Bwdth%2Cwght%5D.ttf"
    "NotoSansKhmer-Variable.ttf"       = "$Base/notosanskhmer/NotoSansKhmer%5Bwdth%2Cwght%5D.ttf"
    "NotoSansLao-Variable.ttf"         = "$Base/notosanslao/NotoSansLao%5Bwdth%2Cwght%5D.ttf"
    "NotoSansGeorgian-Variable.ttf"    = "$Base/notosansgeorgian/NotoSansGeorgian%5Bwdth%2Cwght%5D.ttf"
    "NotoSansArmenian-Variable.ttf"    = "$Base/notosansarmenian/NotoSansArmenian%5Bwdth%2Cwght%5D.ttf"
    "NotoSansEthiopic-Variable.ttf"    = "$Base/notosansethiopic/NotoSansEthiopic%5Bwdth%2Cwght%5D.ttf"
    "NotoNastaliqUrdu-Variable.ttf"    = "$Base/notonastaliqurdu/NotoNastaliqUrdu%5Bwght%5D.ttf"
}

function Download-Font {
    param (
        [string]$Url,
        [string]$OutPath,
        [int]$MinSizeBytes = 25000 # 25 KB minimum
    )
    $retries = 3
    for ($i = 1; $i -le $retries; $i++) {
        try {
            curl.exe -fsSL --retry 2 -o $OutPath $Url
            if ($LASTEXITCODE -eq 0 -and (Test-Path $OutPath)) {
                $size = (Get-Item $OutPath).Length
                if ($size -ge $MinSizeBytes) { 
                    return $true 
                }
                Write-Host "  WARNING: File size ($size bytes) below expected minimum ($MinSizeBytes bytes), retrying..." -ForegroundColor Yellow
                Remove-Item $OutPath -Force -ErrorAction SilentlyContinue
            }
        } catch {
            Write-Host "  Retry $i/$retries failed: $_" -ForegroundColor Yellow
        }
        Start-Sleep -Seconds ($i * 2)
    }
    Remove-Item $OutPath -Force -ErrorAction SilentlyContinue
    return $false
}

$failedFiles = @()
$successCount = 0

if (-not $LanguagesOnly) {
    Write-Host "=== DOWNLOADING DESIGN FONTS ($(($DesignFonts.Count)) files) ===" -ForegroundColor Cyan
    Write-Host "Destination: $DesignDest (Min size threshold: 25 KB)" -ForegroundColor Gray
    
    foreach ($file in $DesignFonts.Keys) {
        $out = Join-Path -Path $DesignDest -ChildPath $file
        if (-not $Force -and (Test-Path -Path $out) -and (Get-Item $out).Length -ge 25000) {
            $kb = [math]::Round((Get-Item $out).Length / 1KB, 1)
            Write-Host "  [SKIP] $file (already present: $kb KB)" -ForegroundColor Gray
            $successCount++
            continue
        }
        Write-Host "Downloading $file..."
        if (Download-Font -Url $DesignFonts[$file] -OutPath $out -MinSizeBytes 25000) {
            $kb = [math]::Round((Get-Item $out).Length / 1KB, 1)
            Write-Host "  [OK] $file ($kb KB)" -ForegroundColor Green
            $successCount++
        } else {
            Write-Host "  [FAIL] $file" -ForegroundColor Red
            $failedFiles += $file
        }
    }
}

if (-not $DesignOnly) {
    Write-Host ""
    Write-Host "=== DOWNLOADING NOTO LANGUAGE FONTS ($(($NotoFonts.Count)) files) ===" -ForegroundColor Cyan
    Write-Host "Destination: $LangDest (Min size threshold: 80 KB)" -ForegroundColor Gray

    foreach ($file in $NotoFonts.Keys) {
        $out = Join-Path -Path $LangDest -ChildPath $file
        if (-not $Force -and (Test-Path -Path $out) -and (Get-Item $out).Length -ge 80000) {
            $kb = [math]::Round((Get-Item $out).Length / 1KB, 1)
            Write-Host "  [SKIP] $file (already present: $kb KB)" -ForegroundColor Gray
            $successCount++
            continue
        }
        Write-Host "Downloading $file..."
        if (Download-Font -Url $NotoFonts[$file] -OutPath $out -MinSizeBytes 80000) {
            $kb = [math]::Round((Get-Item $out).Length / 1KB, 1)
            Write-Host "  [OK] $file ($kb KB)" -ForegroundColor Green
            $successCount++
        } else {
            Write-Host "  [FAIL] $file" -ForegroundColor Red
            $failedFiles += $file
        }
    }
}

Write-Host ""
Write-Host "=== SUMMARY ===" -ForegroundColor Cyan
$designFiles = Get-ChildItem "$DesignDest\*.ttf" -ErrorAction SilentlyContinue
$langFiles   = Get-ChildItem "$LangDest\*.ttf" -ErrorAction SilentlyContinue
$allFiles    = @($designFiles) + @($langFiles)
$totalMB     = [math]::Round(($allFiles | Measure-Object -Property Length -Sum).Sum / 1MB, 2)

Write-Host "Successful downloads/verified: $successCount"
Write-Host "Failed downloads:              $($failedFiles.Count)"
Write-Host "Design fonts on disk:          $($designFiles.Count) files"
Write-Host "Language fonts on disk:        $($langFiles.Count) files"
Write-Host "Total fonts size:              $totalMB MB"

if ($failedFiles.Count -gt 0) {
    Write-Host ""
    Write-Host "The following font(s) failed to download:" -ForegroundColor Red
    foreach ($f in $failedFiles) {
        Write-Host "  - $f" -ForegroundColor Red
    }
    throw "Font download failed for $($failedFiles.Count) file(s)."
}

Write-Host "All requested fonts verified and ready!" -ForegroundColor Green
