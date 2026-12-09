#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio — Android NDK whisper.cpp FFI Compiler
set -euo pipefail

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ] || [ "${1:-}" = "help" ]; then
    echo "Usage: $0"
    echo ""
    echo "Compiles native JNI dynamic libraries (libwhisper.so, libggml*.so)"
    echo "for Android (arm64-v8a, armeabi-v7a, x86_64) and copies them into"
    echo "android/app/src/main/jniLibs/."
    echo ""
    echo "Requires: ANDROID_NDK_HOME (or ANDROID_HOME / ANDROID_SDK_ROOT with NDK installed) and CMake."
    exit 0
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"

# Verify ANDROID_NDK_HOME or auto-detect from ANDROID_HOME / ANDROID_SDK_ROOT
if [ -z "${ANDROID_NDK_HOME:-}" ]; then
    for sdk_dir in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}"; do
        if [ -n "$sdk_dir" ] && [ -d "$sdk_dir/ndk" ]; then
            # Auto-detect latest installed NDK version
            NDK_DIR=$(ls -d "$sdk_dir/ndk"/* 2>/dev/null | tail -n 1)
            if [ -n "$NDK_DIR" ]; then
                export ANDROID_NDK_HOME="$NDK_DIR"
                echo "Auto-detected NDK at: $ANDROID_NDK_HOME"
                break
            fi
        fi
    done
fi

if [ -z "${ANDROID_NDK_HOME:-}" ] || [ ! -d "$ANDROID_NDK_HOME" ]; then
    echo "ERROR: ANDROID_NDK_HOME is not set or not a valid directory."
    echo "Please set it to your Android NDK installation path."
    echo "Example: export ANDROID_NDK_HOME=/Users/user/Library/Android/sdk/ndk/25.1.8937393"
    exit 1
fi

TOOLCHAIN="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake"
if [ ! -f "$TOOLCHAIN" ]; then
    echo "ERROR: CMake toolchain not found at $TOOLCHAIN"
    exit 1
fi

WHISPER_ROOT="$PROJECT_ROOT/third_party/whisper.cpp"
if [ ! -f "$WHISPER_ROOT/CMakeLists.txt" ]; then
    echo "Initializing whisper.cpp submodule..."
    git -C "$PROJECT_ROOT" submodule update --init --recursive third_party/whisper.cpp
fi

OUTPUT_JNI_DIR="$PROJECT_ROOT/android/app/src/main/jniLibs"

# Supported architectures and target platforms
ABIS=("arm64-v8a" "armeabi-v7a" "x86_64")
ANDROID_API=24

echo "----------------------------------------"
echo "Building whisper.cpp for Android..."
echo "NDK path: $ANDROID_NDK_HOME"
echo "Target API: $ANDROID_API"
echo "----------------------------------------"

for ABI in "${ABIS[@]}"; do
    echo "Building for ABI: $ABI..."
    BUILD_DIR="$WHISPER_ROOT/build_android_$ABI"
    
    # Clean previous builds
    rm -rf "$BUILD_DIR"
    mkdir -p "$BUILD_DIR"
    
    # Configure CMake (-S replaces deprecated -H)
    cmake -S "$WHISPER_ROOT" -B "$BUILD_DIR" \
        -DCMAKE_TOOLCHAIN_FILE="$TOOLCHAIN" \
        -DANDROID_ABI="$ABI" \
        -DANDROID_PLATFORM=android-$ANDROID_API \
        -DANDROID_STL=c++_shared \
        -DCMAKE_BUILD_TYPE=Release \
        -DBUILD_SHARED_LIBS=ON \
        -DWHISPER_BUILD_TESTS=OFF \
        -DWHISPER_BUILD_EXAMPLES=OFF \
        -DWHISPER_BUILD_SERVER=OFF

    # Build shared library target
    cmake --build "$BUILD_DIR" --config Release --target whisper

    # Copy output binaries (libwhisper.so and companion libggml*.so)
    DEST_DIR="$OUTPUT_JNI_DIR/$ABI"
    mkdir -p "$DEST_DIR"
    
    FOUND_LIBS=$(find "$BUILD_DIR" -type f \( -name "libwhisper*.so" -o -name "libggml*.so" \))
    if [ -z "$FOUND_LIBS" ]; then
        echo "ERROR: Compiled libraries not found in $BUILD_DIR"
        exit 1
    fi

    for lib in $FOUND_LIBS; do
        cp -f "$lib" "$DEST_DIR/"
        echo "Successfully copied $(basename "$lib") to $DEST_DIR"
    done
done

echo "----------------------------------------"
echo "Android whisper build complete!"
echo "Libraries saved at: $OUTPUT_JNI_DIR"
echo "----------------------------------------"
