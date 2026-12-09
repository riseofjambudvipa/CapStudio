#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio - Compile whisper.cpp as a Shared Library (.so / .dylib) for FFI
set -euo pipefail

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ] || [ "${1:-}" = "help" ]; then
    echo "Usage: $0"
    echo ""
    echo "Compiles whisper.cpp as a dynamic shared library (.so on Linux, .dylib on macOS)"
    echo "and copies it to the respective runner directory for Flutter FFI binding."
    echo ""
    echo "Requires: cmake and a C/C++ compiler toolchain (clang / gcc)."
    exit 0
fi

if ! command -v cmake >/dev/null 2>&1; then
    echo "ERROR: cmake is not installed or not in PATH."
    exit 1
fi

# Paths
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
WHISPER_ROOT="$PROJECT_ROOT/third_party/whisper.cpp"
BUILD_DIR="$WHISPER_ROOT/build_shared_local"

echo "=========================================================="
echo "  CapStudio Shared Whisper.cpp Library Compiler (.so/.dylib)"
echo "=========================================================="
echo "Source Path: $WHISPER_ROOT"
echo ""

# 1. Verify Submodule Source
if [ ! -f "$WHISPER_ROOT/CMakeLists.txt" ]; then
    echo "whisper.cpp submodule source is missing. Initializing..."
    git -C "$PROJECT_ROOT" submodule update --init --recursive third_party/whisper.cpp
    if [ ! -f "$WHISPER_ROOT/CMakeLists.txt" ]; then
        echo "Error: Failed to initialize whisper.cpp submodule."
        exit 1
    fi
fi

# 2. Configure CMake flags for Shared Library Build
CMAKE_FLAGS=(
    "-DCMAKE_BUILD_TYPE=Release"
    "-DBUILD_SHARED_LIBS=ON"
    "-DWHISPER_BUILD_TESTS=OFF"
    "-DWHISPER_BUILD_EXAMPLES=OFF"
)

# Detect OS
OS_TYPE="$(uname -s)"
if [ "$OS_TYPE" = "Darwin" ]; then
    echo "OS Detected: macOS"
    OUTPUT_LIB_DIR="$PROJECT_ROOT/macos"
    LIB_EXT="dylib"
else
    echo "OS Detected: Linux"
    OUTPUT_LIB_DIR="$PROJECT_ROOT/linux"
    LIB_EXT="so"
fi

# 3. Create build folder
rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR"

# 4. Configure Build
echo ""
echo "[1/3] Configuring CMake project..."
cmake -S "$WHISPER_ROOT" -B "$BUILD_DIR" "${CMAKE_FLAGS[@]}"

# 5. Compile Shared Library
echo ""
echo "[2/3] Compiling Shared Library (Release Mode)..."
cmake --build "$BUILD_DIR" --config Release --target whisper

# 6. Copy compiled libraries (whisper and companion ggml libraries)
echo ""
echo "[3/3] Copying dynamic libraries to Flutter runner..."
mkdir -p "$OUTPUT_LIB_DIR"

FOUND_LIBS=$(find "$BUILD_DIR" -type f \( -name "*whisper*.$LIB_EXT" -o -name "*ggml*.$LIB_EXT" \))

if [ -z "$FOUND_LIBS" ]; then
    echo "Error: Failed to locate compiled shared libraries (*.$LIB_EXT) in $BUILD_DIR"
    exit 1
fi

for lib in $FOUND_LIBS; do
    cp -f "$lib" "$OUTPUT_LIB_DIR/"
    echo "  [✓] Successfully copied $(basename "$lib") to $OUTPUT_LIB_DIR/"
done

echo ""
echo "Finished successfully!"
