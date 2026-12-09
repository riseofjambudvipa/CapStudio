<#
Copyright (c) 2026 CapStudio Contributors
Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
See LICENSE in the repository root for details.

.SYNOPSIS
    Downloads, installs, or repairs FFmpeg, FFprobe, and Whisper CLI on Windows.
.DESCRIPTION
    Audits CPU instruction support (AVX2), downloads the required binaries,
    and installs them into %APPDATA%\CapStudio\bin\.
.EXAMPLE
    .\third_party\scripts\update\update_binaries.ps1
#>

$ErrorActionPreference = "Stop"

# Setup Paths
$appData = if ($env:APPDATA) { $env:APPDATA } else { Join-Path $env:USERPROFILE "AppData\Roaming" }
$binDir = Join-Path $appData "CapStudio\bin"
$tempDir = Join-Path $appData "CapStudio\temp_update"

Write-Host "==============================================" -ForegroundColor DarkYellow
Write-Host "   CapStudio Binary Updater & Repair Utility  " -ForegroundColor Cyan
Write-Host "==============================================" -ForegroundColor DarkYellow
Write-Host "Target Directory: $binDir" -ForegroundColor Gray
Write-Host ""

# Create directories if they do not exist
if (-not (Test-Path $binDir)) {
    New-Item -ItemType Directory -Path $binDir -Force | Out-Null
}
if (-not (Test-Path $tempDir)) {
    New-Item -ItemType Directory -Path $tempDir -Force | Out-Null
}

# -------------------------------------------------------------
# 1. Detect CPU Features (AVX2 Support)
# -------------------------------------------------------------
Write-Host "[1/4] Detecting CPU Capabilities..." -ForegroundColor Yellow
$hasAvx = $false
try {
    $cpuid = Add-Type -PassThru -Name CPUID -MemberDefinition @"
      [System.Runtime.InteropServices.DllImport("kernel32.dll")]
      public static extern bool IsProcessorFeaturePresent(int feature);
"@
    $hasAvx = $cpuid::IsProcessorFeaturePresent(40) # Feature 40 = PF_AVX2_INSTRUCTIONS_AVAILABLE
} catch {
    Write-Host "AVX2 detection failed, defaulting to safe generic fallback." -ForegroundColor Gray
}

if ($hasAvx) {
    Write-Host "  -> CPU supports AVX2. Using optimized x64 build." -ForegroundColor Green
    $whisperUrl = "https://github.com/ggml-org/whisper.cpp/releases/download/v1.9.5/whisper-bin-x64.zip"
} else {
    Write-Host "  -> CPU does not support AVX2. Downloading standard upstream build (for pure non-AVX fallback, compile via build/build_whisper_desktop_generic.ps1)." -ForegroundColor Yellow
    $whisperUrl = "https://github.com/ggml-org/whisper.cpp/releases/download/v1.9.5/whisper-bin-x64.zip"
}

# -------------------------------------------------------------
# 2. Download and Configure FFmpeg & FFprobe
# -------------------------------------------------------------
Write-Host ""
Write-Host "[2/4] Downloading and Installing FFmpeg & FFprobe..." -ForegroundColor Yellow
$ffmpegUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip"
$ffmpegZip = "$tempDir\ffmpeg.zip"

Write-Host "  Downloading FFmpeg essentials from Gyan.dev..." -ForegroundColor Gray
Invoke-WebRequest -Uri $ffmpegUrl -OutFile $ffmpegZip -UserAgent "Mozilla/5.0"

Write-Host "  Extracting FFmpeg package..." -ForegroundColor Gray
$ffmpegExtractPath = "$tempDir\ffmpeg_extracted"
Expand-Archive -Path $ffmpegZip -DestinationPath $ffmpegExtractPath -Force

# Locate and copy ffmpeg.exe
$ffmpegExe = Get-ChildItem -Path $ffmpegExtractPath -Filter "ffmpeg.exe" -Recurse | Select-Object -First 1
if ($ffmpegExe) {
    Copy-Item -Path $ffmpegExe.FullName -Destination "$binDir\ffmpeg.exe" -Force
    Write-Host "  [✓] ffmpeg.exe successfully installed!" -ForegroundColor Green
} else {
    throw "Could not locate ffmpeg.exe inside the downloaded archive."
}

# Locate and copy ffprobe.exe
$ffprobeExe = Get-ChildItem -Path $ffmpegExtractPath -Filter "ffprobe.exe" -Recurse | Select-Object -First 1
if ($ffprobeExe) {
    Copy-Item -Path $ffprobeExe.FullName -Destination "$binDir\ffprobe.exe" -Force
    Write-Host "  [✓] ffprobe.exe successfully installed!" -ForegroundColor Green
} else {
    Write-Host "  [!] Warning: ffprobe.exe not found in archive." -ForegroundColor Yellow
}

# -------------------------------------------------------------
# 3. Download and Configure Whisper CLI
# -------------------------------------------------------------
Write-Host ""
Write-Host "[3/4] Downloading and Installing Whisper CLI..." -ForegroundColor Yellow
$whisperZip = "$tempDir\whisper.zip"

Write-Host "  Downloading Whisper CLI from GitHub releases..." -ForegroundColor Gray
Invoke-WebRequest -Uri $whisperUrl -OutFile $whisperZip -UserAgent "Mozilla/5.0"

Write-Host "  Extracting Whisper CLI package..." -ForegroundColor Gray
$whisperExtractPath = "$tempDir\whisper_extracted"
Expand-Archive -Path $whisperZip -DestinationPath $whisperExtractPath -Force

# Locate and copy main executable (prefer whisper-cli.exe, then main.exe; exclude bench/server)
$whisperExe = Get-ChildItem -Path $whisperExtractPath -Filter "*.exe" -Recurse | 
    Where-Object { ($_.Name -eq "whisper-cli.exe" -or $_.Name -eq "main.exe" -or $_.Name -like "*whisper*") -and $_.Name -notlike "*bench*" -and $_.Name -notlike "*server*" } | 
    Select-Object -First 1

if ($whisperExe) {
    Copy-Item -Path $whisperExe.FullName -Destination "$binDir\whisper-cli.exe" -Force
    Write-Host "  [✓] Copied executable: $($whisperExe.Name) -> whisper-cli.exe" -ForegroundColor Green
} else {
    throw "Could not locate Whisper executable inside the archive."
}

# Copy companion DLL files (e.g. ggml.dll, whisper.dll)
Get-ChildItem -Path $whisperExtractPath -Filter "*.dll" -Recurse | ForEach-Object {
    Copy-Item -Path $_.FullName -Destination "$binDir\$($_.Name)" -Force
    Write-Host "  [✓] Copied companion DLL: $($_.Name)" -ForegroundColor Gray
}

# -------------------------------------------------------------
# 4. Clean Up Temporary Files
# -------------------------------------------------------------
Write-Host ""
Write-Host "[4/4] Cleaning up temporary files..." -ForegroundColor Yellow
if (Test-Path $tempDir) {
    Remove-Item -Path $tempDir -Recurse -Force -ErrorAction SilentlyContinue | Out-Null
}

Write-Host ""
Write-Host "==============================================" -ForegroundColor Green
Write-Host "   Update Completed Successfully!" -ForegroundColor Green
Write-Host "   FFmpeg, FFprobe & Whisper CLI are ready." -ForegroundColor Green
Write-Host "==============================================" -ForegroundColor Green

if ([Environment]::UserInteractive -and -not [Console]::IsInputRedirected) {
    Write-Host "Press any key to close this window..."
    [void][System.Console]::ReadKey($true)
}
