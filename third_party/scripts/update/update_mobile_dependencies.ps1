<#
Copyright (c) 2026 CapStudio Contributors
Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
See LICENSE in the repository root for details.

.SYNOPSIS
    Automates upgrading FFmpeg and whisper.cpp mobile dependencies for Android and iOS on Windows.
.DESCRIPTION
    Checks and updates the FFmpeg Kit version in pubspec.yaml and updates the whisper.cpp submodule tag.
.EXAMPLE
    .\third_party\scripts\update\update_mobile_dependencies.ps1
#>

$ErrorActionPreference = "Stop"

# Paths
$projectRoot = (Resolve-Path "$PSScriptRoot\..\..\..").Path
$pubspecPath = Join-Path $projectRoot "pubspec.yaml"
$whisperDir = Join-Path $projectRoot "third_party\whisper.cpp"

Write-Host "==================================================" -ForegroundColor Cyan
Write-Host "   CapStudio Mobile Dependency Auto-Updater (Win) " -ForegroundColor Green
Write-Host "==================================================" -ForegroundColor Cyan
Write-Host "This script simplifies upgrading FFmpeg and Whisper for iOS & Android on Windows."
Write-Host "Project Root: $projectRoot" -ForegroundColor Gray
Write-Host ""

# -------------------------------------------------------------
# 1. Update FFmpeg Kit Version in pubspec.yaml
# -------------------------------------------------------------
Write-Host "[1/3] Checking FFmpeg Kit Package Version..." -ForegroundColor Yellow
$pubspecContent = Get-Content $pubspecPath -Raw -Encoding Utf8

$currentVersionLine = $pubspecContent -split "`r?`n" | Where-Object { $_ -match "^\s*ffmpeg_kit_flutter_new:" } | Select-Object -First 1
if ($currentVersionLine) {
    $currentVersion = $currentVersionLine.ToString().Split(":")[1].Trim()
    Write-Host "Current FFmpeg Kit Package version: $currentVersion" -ForegroundColor Green
    
    $updateFfmpeg = Read-Host "Do you want to update FFmpeg Kit Package? (y/N)"
    if ($updateFfmpeg -eq "y" -or $updateFfmpeg -eq "Y") {
        $newVersion = Read-Host "Enter new version (e.g. ^4.2.2 or ^5.0.0)"
        if ($newVersion) {
            $newContent = $pubspecContent -replace "ffmpeg_kit_flutter_new:\s*.*", "ffmpeg_kit_flutter_new: $newVersion"
            Set-Content $pubspecPath $newContent -Encoding Utf8
            Write-Host "[✓] pubspec.yaml updated with FFmpeg Kit version $newVersion" -ForegroundColor Green
        }
    } else {
        Write-Host "Skipped FFmpeg Kit update." -ForegroundColor Gray
    }
} else {
    Write-Host "ffmpeg_kit_flutter_new not explicitly declared in pubspec.yaml." -ForegroundColor Gray
}

# -------------------------------------------------------------
# 2. Update whisper.cpp Submodule Version
# -------------------------------------------------------------
Write-Host ""
Write-Host "[2/3] Updating whisper.cpp Submodule..." -ForegroundColor Yellow

if (-not (Test-Path "$whisperDir\.git") -and -not (Test-Path "$whisperDir\CMakeLists.txt")) {
    Write-Host "Initializing whisper.cpp git submodule..." -ForegroundColor Gray
    Push-Location $projectRoot
    try {
        git submodule update --init --recursive
    } finally {
        Pop-Location
    }
}

if (Test-Path $whisperDir) {
    Push-Location $whisperDir
    try {
        Write-Host "Fetching latest tags from GitHub..." -ForegroundColor Gray
        git fetch --tags --all
        
        Write-Host "Recent Whisper releases:" -ForegroundColor Gray
        git tag -l | Select-Object -Last 10
        
        $whisperTag = Read-Host "Enter target whisper.cpp release tag (e.g. v1.9.5)"
        if ($whisperTag) {
            Write-Host "Checking out $whisperTag..." -ForegroundColor Gray
            git checkout "$whisperTag"
            git submodule update --init --recursive
            Write-Host "[✓] Submodule whisper.cpp successfully updated to $whisperTag" -ForegroundColor Green
        } else {
            Write-Host "No tag entered. Keeping current version." -ForegroundColor Gray
        }
    } finally {
        Pop-Location
    }
}

# -------------------------------------------------------------
# 3. Notes on Native Compilation
# -------------------------------------------------------------
Write-Host ""
Write-Host "[3/3] Native Compilation Status:" -ForegroundColor Yellow
Write-Host "  Android: Dynamic CMake compilation handled automatically via Gradle on build." -ForegroundColor Green
Write-Host "  iOS:     xcframework compilation requires macOS with Xcode." -ForegroundColor Yellow

# -------------------------------------------------------------
# 4. Fetch dependencies
# -------------------------------------------------------------
Write-Host ""
Write-Host "Fetching Flutter Dependencies..." -ForegroundColor Yellow
Push-Location $projectRoot
try {
    flutter pub get
} finally {
    Pop-Location
}

Write-Host ""
Write-Host "==================================================" -ForegroundColor Green
Write-Host "   Mobile Dependencies Update Complete!" -ForegroundColor Green
Write-Host "==================================================" -ForegroundColor Green

if ([Environment]::UserInteractive -and -not [Console]::IsInputRedirected) {
    Write-Host "Press any key to close this window..."
    [void][System.Console]::ReadKey($true)
}
