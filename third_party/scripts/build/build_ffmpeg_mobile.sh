#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# ==============================================================================
# CapStudio Custom FFmpeg Native Build Script for Android & iOS
# ==============================================================================
# This script automates compiling a custom, optimized, size-reduced version of
# FFmpeg with libass support (required for burning styled subtitles) for
# mobile platforms using the ffmpeg-kit build system.
#
# Prerequisite Tools:
# - Android: ANDROID_NDK_HOME set to NDK 25+, cmake, nasm, yasm, autoconf, libtool.
# - iOS: macOS, Xcode command line tools installed.
# ==============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"

# Target branch matching the current ffmpeg_kit_flutter version (6.0)
FFMPEG_KIT_TAG="v6.0"
FFMPEG_KIT_URL="https://github.com/arthenica/ffmpeg-kit.git"
CLONE_DIR="$PROJECT_ROOT/third_party/ffmpeg-kit"

# Subtitle-burning required external libraries (libass requires GPL)
EXTERNAL_LIBS="--enable-gpl --enable-libass --enable-freetype --enable-fribidi --enable-harfbuzz --enable-fontconfig"

# Print usage information
usage() {
    local code="${1:-1}"
    echo "Usage: $0 [android | ios | clean | help]"
    echo ""
    echo "Commands:"
    echo "  android           Compile optimized FFmpeg .aar for Android (requires ANDROID_NDK_HOME)"
    echo "  ios               Compile optimized FFmpeg .xcframework for iOS (requires macOS & Xcode)"
    echo "  clean             Remove temporary build artifacts and cloned repositories"
    echo "  -h, --help, help  Show this help message"
    echo ""
    exit "$code"
}

# Setup build system repository
setup_ffmpeg_kit() {
    if [ ! -d "$CLONE_DIR" ]; then
        echo "Cloning ffmpeg-kit ($FFMPEG_KIT_TAG) to $CLONE_DIR..."
        git clone --depth 1 --branch "$FFMPEG_KIT_TAG" "$FFMPEG_KIT_URL" "$CLONE_DIR"
    else
        echo "ffmpeg-kit directory already exists at $CLONE_DIR"
    fi
}

build_android() {
    echo "----------------------------------------"
    echo "Building Custom FFmpeg for Android..."
    echo "----------------------------------------"

    # Auto-detect NDK if ANDROID_NDK_HOME is unset
    if [ -z "${ANDROID_NDK_HOME:-}" ]; then
        local sdk_root="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
        if [ -n "$sdk_root" ] && [ -d "$sdk_root/ndk" ]; then
            local ndk_cand
            ndk_cand=$(ls -d "$sdk_root/ndk"/* 2>/dev/null | tail -n 1)
            if [ -n "$ndk_cand" ]; then
                export ANDROID_NDK_HOME="$ndk_cand"
                echo "Auto-detected NDK at: $ANDROID_NDK_HOME"
            fi
        fi
    fi

    # Check NDK path
    if [ -z "${ANDROID_NDK_HOME:-}" ] || [ ! -d "${ANDROID_NDK_HOME}" ]; then
        echo "ERROR: ANDROID_NDK_HOME is not set or not a valid directory."
        echo "Example: export ANDROID_NDK_HOME=/Users/user/Library/Android/sdk/ndk/25.1.8937393"
        exit 1
    fi

    setup_ffmpeg_kit

    cd "$CLONE_DIR"

    # Run ffmpeg-kit android build script
    # We build arm64-v8a, armeabi-v7a, and x86_64 (excluding 32-bit x86 to save app size)
    echo "Executing ffmpeg-kit android.sh..."
    ./android.sh \
        --api=24 \
        --no-archive \
        --abi="arm64-v8a,armeabi-v7a,x86_64" \
        $EXTERNAL_LIBS

    echo ""
    echo "Android Compilation Successful!"
    echo "Built binaries are located in: $CLONE_DIR/prebuilt/android-aar"
    echo "To use these in Flutter, replace the package dependency with your custom .aar library."
    cd "$PROJECT_ROOT"
}

build_ios() {
    echo "----------------------------------------"
    echo "Building Custom FFmpeg for iOS..."
    echo "----------------------------------------"

    # Check for macOS
    if [ "$(uname)" != "Darwin" ]; then
        echo "ERROR: iOS compilation requires a macOS environment with Xcode."
        exit 1
    fi

    setup_ffmpeg_kit

    cd "$CLONE_DIR"

    # Run ffmpeg-kit ios build script
    # We build for arm64 (device) and arm64-simulator to keep compile time and size low.
    echo "Executing ffmpeg-kit ios.sh..."
    ./ios.sh \
        --no-archive \
        --xcframework \
        $EXTERNAL_LIBS

    echo ""
    echo "iOS Compilation Successful!"
    echo "Built frameworks are located in: $CLONE_DIR/prebuilt/ios-xcframework"
    echo "To use these in Flutter, reference the custom xcframework inside your ios/Podfile."
    cd "$PROJECT_ROOT"
}

clean_all() {
    echo "Cleaning up ffmpeg-kit build folders..."
    rm -rf "$CLONE_DIR"
    echo "Cleanup complete."
}

# Parse command line argument safely under set -u
case "${1:-help}" in
    android)
        build_android
        ;;
    ios)
        build_ios
        ;;
    clean)
        clean_all
        ;;
    help|-h|--help)
        usage 0
        ;;
    *)
        usage 1
        ;;
esac
