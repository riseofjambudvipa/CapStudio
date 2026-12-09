#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio - macOS and Linux Mobile Dependency Auto-Updater for Developers
# Updates FFmpeg and whisper.cpp dependencies for iOS and Android.

set -euo pipefail

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    echo "Usage: ./update_mobile_dependencies.sh"
    echo ""
    echo "Updates FFmpeg and whisper.cpp dependencies for iOS and Android on macOS/Linux."
    exit 0
fi

GREEN='\033[0;32m'
CYAN='\033[0;36m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # Color Reset

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
WHISPER_DIR="$PROJECT_ROOT/third_party/whisper.cpp"
PUBSPEC_PATH="$PROJECT_ROOT/pubspec.yaml"
BUILD_IOS_SCRIPT="$PROJECT_ROOT/third_party/scripts/build/build_whisper_ios.sh"

echo -e "${CYAN}==================================================${NC}"
echo -e "${GREEN}   CapStudio Mobile Dependency Auto-Updater       ${NC}"
echo -e "${CYAN}==================================================${NC}"
echo "Project Root: $PROJECT_ROOT"
echo ""

# -------------------------------------------------------------
# 1. Check FFmpeg Kit Version in pubspec.yaml
# -------------------------------------------------------------
echo -e "${YELLOW}[1/3] Checking FFmpeg Kit Package Version...${NC}"
if grep -q "ffmpeg_kit_flutter_new:" "$PUBSPEC_PATH"; then
    CURRENT_VERSION=$(grep "ffmpeg_kit_flutter_new:" "$PUBSPEC_PATH" | awk '{print $2}')
    echo -e "Current FFmpeg Kit Package version: ${GREEN}$CURRENT_VERSION${NC}"
    
    read -p "Do you want to update FFmpeg Kit Package? (y/N): " UPDATE_FFMPEG
    if [[ "$UPDATE_FFMPEG" =~ ^[Yy]$ ]]; then
        read -p "Enter new version (e.g. ^4.2.2 or ^5.0.0): " NEW_VERSION
        if [ -n "$NEW_VERSION" ]; then
            if [[ "$OSTYPE" == "darwin"* ]]; then
                sed -i '' "s/ffmpeg_kit_flutter_new:.*/ffmpeg_kit_flutter_new: $NEW_VERSION/" "$PUBSPEC_PATH"
            else
                sed -i "s/ffmpeg_kit_flutter_new:.*/ffmpeg_kit_flutter_new: $NEW_VERSION/" "$PUBSPEC_PATH"
            fi
            echo -e "${GREEN}[✓] pubspec.yaml updated with FFmpeg Kit version $NEW_VERSION${NC}"
        fi
    fi
fi

# -------------------------------------------------------------
# 2. Update whisper.cpp Submodule Version
# -------------------------------------------------------------
echo ""
echo -e "${YELLOW}[2/3] Updating whisper.cpp Submodule...${NC}"

if [ ! -d "$WHISPER_DIR/.git" ] && [ ! -f "$WHISPER_DIR/CMakeLists.txt" ]; then
    echo "Initializing whisper.cpp git submodule..."
    (cd "$PROJECT_ROOT" && git submodule update --init --recursive)
fi

if [ -d "$WHISPER_DIR" ]; then
    cd "$WHISPER_DIR"
    echo "Fetching latest tags from GitHub..."
    git fetch --tags --all 2>/dev/null || true
    
    echo "Recent Whisper releases:"
    git tag -l | tail -n 10
    
    read -p "Enter target whisper.cpp release tag (e.g., v1.9.5): " WHISPER_TAG
    if [ -n "$WHISPER_TAG" ]; then
        echo "Checking out $WHISPER_TAG..."
        git checkout "$WHISPER_TAG"
        git submodule update --init --recursive
        echo -e "${GREEN}[✓] Submodule whisper.cpp successfully updated to $WHISPER_TAG${NC}"
    else
        echo "Keeping current whisper.cpp version."
    fi
    cd "$PROJECT_ROOT"
fi

# -------------------------------------------------------------
# 3. Compile Native Libraries for iOS
# -------------------------------------------------------------
echo ""
echo -e "${YELLOW}[3/3] Native Compilation Check...${NC}"
if [[ "$OSTYPE" == "darwin"* ]]; then
    read -p "Do you want to re-compile whisper.xcframework for iOS now? (y/N): " BUILD_IOS
    if [[ "$BUILD_IOS" =~ ^[Yy]$ ]]; then
        if [ -f "$BUILD_IOS_SCRIPT" ]; then
            chmod +x "$BUILD_IOS_SCRIPT"
            "$BUILD_IOS_SCRIPT"
        else
            echo -e "${RED}Error: iOS build script not found at $BUILD_IOS_SCRIPT${NC}"
        fi
    fi
else
    echo "Android uses dynamic CMake compilation via Gradle during 'flutter build apk'."
    echo "iOS xcframework compilation skipped (requires macOS)."
fi

# -------------------------------------------------------------
# 4. Fetch dependencies
# -------------------------------------------------------------
echo ""
echo -e "${YELLOW}Fetching Flutter Dependencies...${NC}"
cd "$PROJECT_ROOT"
flutter pub get

echo ""
echo -e "${GREEN}==================================================${NC}"
echo -e "${GREEN}   Mobile Dependencies Update Complete!           ${NC}"
echo -e "${GREEN}==================================================${NC}"
