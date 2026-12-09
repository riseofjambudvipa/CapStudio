#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio — Build All Platforms Script
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
cd "$PROJECT_ROOT"

PLATFORM=${1:-"all"}

if [ "$PLATFORM" = "-h" ] || [ "$PLATFORM" = "--help" ] || [ "$PLATFORM" = "help" ]; then
    echo "Usage: $0 [android|ios|macos|windows|linux|web|all]"
    echo ""
    echo "Targets:"
    echo "  android    Build release split APKs / AAB"
    echo "  ios        Build release iOS Runner.app"
    echo "  macos      Build release macOS CapStudio.app"
    echo "  windows    Build release Windows desktop executable"
    echo "  linux      Build release Linux bundle & Debian package"
    echo "  web        Build release Web (PWA)"
    echo "  all        Sequentially build all supported platforms"
    exit 0
fi

case "$PLATFORM" in
    android|ios|macos|windows|linux|web|all) ;;
    *)
        echo "Usage: $0 [android|ios|macos|windows|linux|web|all]" >&2
        exit 1
        ;;
esac

VERSION=$(grep "^version:" pubspec.yaml | awk '{print $2}' | cut -d'+' -f1 | tr -d '\r')

echo "================================================"
echo "  CapStudio Build Script v$VERSION"
echo "================================================"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

log_ok()   { echo -e "${GREEN}✅ $1${NC}"; }
log_warn() { echo -e "${YELLOW}⚠️  $1${NC}"; }
log_err()  { echo -e "${RED}❌ $1${NC}"; }

# Step 1: Check Flutter
echo ""
echo "--- Checking Flutter ---"
flutter --version
flutter pub get
log_ok "Flutter OK"

# Step 2: Run analysis
echo ""
echo "--- Running Analysis ---"
flutter analyze
log_ok "Analysis passed"

# Step 3: Run tests
echo ""
echo "--- Running Automated Test Suite (flutter test) ---"
flutter test
log_ok "Tests passed"

# Step 4: Platform builds
build_android() {
    echo ""
    echo "--- Building Android ---"
    if [ -n "${KEYSTORE_FILE:-}" ]; then
        flutter build appbundle --release
        log_ok "Android App Bundle built: build/app/outputs/bundle/release/app-release.aab"
    else
        log_warn "KEYSTORE_FILE not set — building release split APKs"
        flutter build apk --release --split-per-abi
        log_ok "Android Split APKs built: build/app/outputs/flutter-apk/"
    fi
}

build_ios() {
    echo ""
    echo "--- Building iOS ---"
    if [[ "$OSTYPE" != "darwin"* ]]; then
        log_warn "iOS build requires macOS host — skipping"
        return
    fi
    # Check xcframework
    if [ ! -d "ios/whisper_xcframework/whisper.xcframework" ]; then
        log_warn "whisper.xcframework not found — building..."
        chmod +x third_party/scripts/build/build_whisper_ios.sh
        ./third_party/scripts/build/build_whisper_ios.sh
    fi
    if [ -d "ios" ]; then
        (cd ios && pod install --repo-update)
    fi
    flutter build ios --release --no-codesign
    log_ok "iOS build complete: build/ios/iphoneos/Runner.app"
}

build_macos() {
    echo ""
    echo "--- Building macOS ---"
    if [[ "$OSTYPE" != "darwin"* ]]; then
        log_warn "macOS build requires macOS host — skipping"
        return
    fi
    flutter build macos --release
    log_ok "macOS build complete: build/macos/Build/Products/Release/CapStudio.app"
}

build_windows() {
    echo ""
    echo "--- Building Windows ---"
    if [[ "$OSTYPE" != "msys"* && "$OSTYPE" != "cygwin"* && "$OSTYPE" != "win32"* ]]; then
        log_warn "Windows desktop build requires Windows host — skipping"
        return
    fi
    flutter build windows --release
    log_ok "Windows build complete: build/windows/x64/runner/Release/"
}

build_linux() {
    echo ""
    echo "--- Building Linux ---"
    if [[ "$OSTYPE" != "linux"* ]]; then
        log_warn "Linux desktop build requires Linux host — skipping"
        return
    fi
    flutter build linux --release
    log_ok "Linux build complete: build/linux/x64/release/bundle/"
    if [ -f "third_party/scripts/create_deb.sh" ]; then
        echo "Creating Debian package (.deb)..."
        chmod +x third_party/scripts/create_deb.sh
        ./third_party/scripts/create_deb.sh || log_warn "Debian packaging skipped or failed."
    fi
}

build_web() {
    echo ""
    echo "--- Building Web (Offline-First PWA) ---"
    flutter build web --release --pwa-strategy offline-first
    log_ok "Web build complete: build/web/"
}

case "$PLATFORM" in
    android) build_android ;;
    ios)     build_ios ;;
    macos)   build_macos ;;
    windows) build_windows ;;
    linux)   build_linux ;;
    web)     build_web ;;
    all)
        build_android
        build_ios
        build_macos
        build_windows
        build_linux
        build_web
        ;;
    -h|--help|help)
        echo "Usage: $0 [android|ios|macos|windows|linux|web|all]"
        echo ""
        echo "Targets:"
        echo "  android    Build release split APKs / AAB"
        echo "  ios        Build release iOS Runner.app"
        echo "  macos      Build release macOS CapStudio.app"
        echo "  windows    Build release Windows desktop executable"
        echo "  linux      Build release Linux bundle & Debian package"
        echo "  web        Build release Web (PWA)"
        echo "  all        Sequentially build all supported platforms"
        exit 0
        ;;
    *)
        echo "Usage: $0 [android|ios|macos|windows|linux|web|all]" >&2
        exit 1
        ;;
esac

echo ""
echo "================================================"
echo -e "  ${GREEN}Build Complete!${NC}"
echo "================================================"
