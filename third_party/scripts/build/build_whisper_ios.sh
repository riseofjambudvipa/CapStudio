#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio — iOS whisper.xcframework Builder
set -euo pipefail

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ] || [ "${1:-}" = "help" ]; then
    echo "Usage: $0"
    echo ""
    echo "Builds universal iOS static libraries and outputs whisper.xcframework"
    echo "for device and simulator targets."
    echo ""
    echo "Requires: macOS host with Xcode command line tools, cmake, and libtool."
    exit 0
fi

if [ "$(uname)" != "Darwin" ]; then
    echo "ERROR: iOS xcframework build requires macOS with Xcode installed."
    exit 1
fi

for tool in xcodebuild cmake libtool; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "ERROR: Required tool '$tool' is not installed or not in PATH."
        exit 1
    fi
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "$SCRIPT_DIR/../../pubspec.yaml" ]; then
    PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
else
    PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
fi

WHISPER_ROOT="$PROJECT_ROOT/third_party/whisper.cpp"
if [ ! -f "$WHISPER_ROOT/CMakeLists.txt" ]; then
    echo "Initializing whisper.cpp submodule..."
    git -C "$PROJECT_ROOT" submodule update --init --recursive third_party/whisper.cpp
fi

OUTPUT_DIR="$PROJECT_ROOT/ios/whisper_xcframework"
FRAMEWORK_NAME="whisper"

# Supported architectures
ARCHS_DEVICE="arm64"
ARCHS_SIMULATOR="arm64"

# Clean up previous builds
rm -rf "$OUTPUT_DIR"
rm -rf "$WHISPER_ROOT/build_ios_device"
rm -rf "$WHISPER_ROOT/build_ios_sim"

# Build for device
echo "Building for iOS device (arm64)..."
cmake -G Xcode \
    -DCMAKE_SYSTEM_NAME=iOS \
    -DCMAKE_OSX_SYSROOT=iphoneos \
    -DCMAKE_OSX_ARCHITECTURES="arm64" \
    -DCMAKE_OSX_DEPLOYMENT_TARGET="16.0" \
    -DCMAKE_BUILD_TYPE=Release \
    -DGGML_METAL=OFF \
    -DGGML_OPENMP=OFF \
    -DGGML_CCACHE=OFF \
    -DCMAKE_C_FLAGS="-w" \
    -DCMAKE_CXX_FLAGS="-w" \
    -DBUILD_SHARED_LIBS=OFF \
    -DWHISPER_BUILD_TESTS=OFF \
    -DWHISPER_BUILD_EXAMPLES=OFF \
    -Wno-deprecated \
    -B "$WHISPER_ROOT/build_ios_device" \
    "$WHISPER_ROOT"

cmake --build "$WHISPER_ROOT/build_ios_device" \
    --config Release \
    -- -sdk iphoneos -quiet

# Build for simulator (Apple Silicon arm64)
echo "Building for iOS simulator (arm64)..."
cmake -G Xcode \
    -DCMAKE_SYSTEM_NAME=iOS \
    -DCMAKE_OSX_SYSROOT=iphonesimulator \
    -DCMAKE_OSX_ARCHITECTURES="arm64" \
    -DCMAKE_OSX_DEPLOYMENT_TARGET="16.0" \
    -DCMAKE_BUILD_TYPE=Release \
    -DGGML_METAL=OFF \
    -DGGML_OPENMP=OFF \
    -DGGML_CCACHE=OFF \
    -DCMAKE_C_FLAGS="-w" \
    -DCMAKE_CXX_FLAGS="-w" \
    -DBUILD_SHARED_LIBS=OFF \
    -DWHISPER_BUILD_TESTS=OFF \
    -DWHISPER_BUILD_EXAMPLES=OFF \
    -Wno-deprecated \
    -B "$WHISPER_ROOT/build_ios_sim" \
    "$WHISPER_ROOT"

cmake --build "$WHISPER_ROOT/build_ios_sim" \
    --config Release \
    -- -sdk iphonesimulator -quiet

# Create xcframework
echo "Creating xcframework..."
mkdir -p "$OUTPUT_DIR"

# Find and combine only final product static libraries (ignoring intermediate object archives in build/)
echo "Combining device static libraries..."
DEVICE_LIBS=$(find "$WHISPER_ROOT/build_ios_device" -type f -name "lib*.a" ! -path "*/build/*" ! -name "*combined*")
if [ -z "$DEVICE_LIBS" ]; then
    echo "ERROR: No device static libraries found in $WHISPER_ROOT/build_ios_device"
    exit 1
fi
echo "Found device libraries: $DEVICE_LIBS"
libtool -static -o "$WHISPER_ROOT/build_ios_device/libwhisper_combined.a" $DEVICE_LIBS

echo "Combining simulator static libraries..."
SIM_LIBS=$(find "$WHISPER_ROOT/build_ios_sim" -type f -name "lib*.a" ! -path "*/build/*" ! -name "*combined*")
if [ -z "$SIM_LIBS" ]; then
    echo "ERROR: No simulator static libraries found in $WHISPER_ROOT/build_ios_sim"
    exit 1
fi
echo "Found simulator libraries: $SIM_LIBS"
libtool -static -o "$WHISPER_ROOT/build_ios_sim/libwhisper_combined.a" $SIM_LIBS

# Consolidate all required public headers (whisper.h + ggml.h and its dependencies)
TEMP_HEADERS_DIR="$WHISPER_ROOT/build_headers"
rm -rf "$TEMP_HEADERS_DIR"
mkdir -p "$TEMP_HEADERS_DIR"
cp "$WHISPER_ROOT/include/whisper.h" "$TEMP_HEADERS_DIR/"
cp "$WHISPER_ROOT/ggml/include/"*.h "$TEMP_HEADERS_DIR/"

xcodebuild -create-xcframework \
    -library "$WHISPER_ROOT/build_ios_device/libwhisper_combined.a" \
    -headers "$TEMP_HEADERS_DIR" \
    -library "$WHISPER_ROOT/build_ios_sim/libwhisper_combined.a" \
    -headers "$TEMP_HEADERS_DIR" \
    -output "$OUTPUT_DIR/whisper.xcframework"

rm -rf "$TEMP_HEADERS_DIR"

echo "Copying xcframework to ios/Runner/whisper_xcframework/ for Xcode reference compatibility..."
mkdir -p "$PROJECT_ROOT/ios/Runner/whisper_xcframework"
rm -rf "$PROJECT_ROOT/ios/Runner/whisper_xcframework/whisper.xcframework"
cp -R "$OUTPUT_DIR/whisper.xcframework" "$PROJECT_ROOT/ios/Runner/whisper_xcframework/"

echo "Done. xcframework at: $OUTPUT_DIR/whisper.xcframework"
