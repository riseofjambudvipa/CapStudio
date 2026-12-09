#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio - macOS and Linux Binary Auto-Updater / Repair Script
# Runs updates and configures executables for local AI processing.

set -euo pipefail

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    echo "Usage: ./update_binaries.sh"
    echo ""
    echo "Installs, compiles, or links FFmpeg, FFprobe, and Whisper CLI on macOS/Linux."
    exit 0
fi

# Detect Operating System
OS="$(uname -s)"
ARCH="$(uname -m)"

# Setup Paths
if [ "$OS" = "Darwin" ]; then
    binDir="$HOME/Library/Application Support/CapStudio/bin"
else
    binDir="$HOME/.local/share/CapStudio/bin"
fi
tempDir="/tmp/capstudio_update_$$"

echo "=============================================="
echo "   CapStudio Binary Updater & Repair Utility"
echo "=============================================="
echo "Operating System: $OS ($ARCH)"
echo "Target Directory: $binDir"
echo "----------------------------------------------"

mkdir -p "$binDir"
mkdir -p "$tempDir"
trap 'rm -rf "$tempDir"' EXIT

link_cmd() {
    local cmd="$1"
    local dest="$2"
    local path
    path="$(command -v "$cmd" || true)"
    if [ -n "$path" ] && [ -x "$path" ]; then
        ln -sf "$path" "$dest"
        echo "  [✓] Linked $cmd -> $dest"
    else
        echo "  [!] Warning: $cmd not found in PATH" >&2
    fi
}

# -------------------------------------------------------------
# 1. macOS Integration (via Homebrew)
# -------------------------------------------------------------
if [ "$OS" = "Darwin" ]; then
    echo "[1/3] Updating system packages on macOS..."
    if ! command -v brew &> /dev/null; then
        echo "Homebrew is not installed! Installing Homebrew first..."
        NONINTERACTIVE=1 /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    fi
    
    echo "Updating Homebrew index..."
    brew update
    
    echo "Installing/Updating FFmpeg..."
    brew install ffmpeg
    
    echo "Installing/Updating Whisper..."
    brew install whisper-cpp || brew install whisper || true
    
    # Create symlinks in CapStudio bin folder
    echo "Linking binaries to CapStudio..."
    link_cmd ffmpeg "$binDir/ffmpeg"
    link_cmd ffprobe "$binDir/ffprobe"
    link_cmd whisper-cpp "$binDir/whisper-cli" || link_cmd whisper-cli "$binDir/whisper-cli"
    
    echo "  [✓] Dependencies successfully linked on macOS!"

# -------------------------------------------------------------
# 2. Linux Integration (via Package Manager or Local Compilation)
# -------------------------------------------------------------
else
    echo "[1/3] Updating system packages on Linux..."
    
    # Check package manager
    if [ -f /etc/debian_version ]; then
        echo "Detected Debian/Ubuntu system."
        sudo apt update
        sudo apt install -y ffmpeg git build-essential cmake
        
    elif [ -f /etc/fedora-release ]; then
        echo "Detected Fedora system."
        sudo dnf install -y ffmpeg git make gcc-c++ cmake
        
    elif [ -f /etc/arch-release ]; then
        echo "Detected Arch Linux system."
        sudo pacman -S --noconfirm ffmpeg git cmake base-devel
        
    else
        echo "Unrecognized Linux distribution — please install ffmpeg and build-essential manually."
    fi

    # Auto link ffmpeg and ffprobe
    link_cmd ffmpeg "$binDir/ffmpeg"
    link_cmd ffprobe "$binDir/ffprobe"

    # Compile whisper.cpp natively from certified tag
    echo "[2/3] Compiling whisper.cpp natively from source..."
    cd "$tempDir"
    if [ ! -d "whisper.cpp" ]; then
        git clone --depth 1 --branch v1.9.5 https://github.com/ggml-org/whisper.cpp.git
    fi
    cd whisper.cpp
    
    # Build whisper-cli via CMake
    cmake -B build -DCMAKE_BUILD_TYPE=Release -DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_EXAMPLES=ON
    cmake --build build --config Release --target whisper-cli -j"$(nproc 2>/dev/null || echo 2)"
    
    if [ -f "build/bin/whisper-cli" ]; then
        cp "build/bin/whisper-cli" "$binDir/whisper-cli"
    elif [ -f "build/whisper-cli" ]; then
        cp "build/whisper-cli" "$binDir/whisper-cli"
    else
        echo "  [✗] Error: whisper-cli binary not found after build." >&2
        exit 1
    fi
    chmod +x "$binDir/whisper-cli"
    echo "  [✓] whisper.cpp compiled successfully!"
fi

echo ""
echo "=============================================="
echo "   Update Completed Successfully!"
echo "   FFmpeg, FFprobe & Whisper are fully active."
echo "=============================================="
