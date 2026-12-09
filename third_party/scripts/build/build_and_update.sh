#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
#
# CapStudio Master Build & Update Utility for macOS and Linux
# Runs updates and platform builds safely with verification.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
cd "$PROJECT_ROOT"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

write_header() {
    echo -e "\n${CYAN}================================================${NC}"
    echo -e "  ${YELLOW}$1${NC}"
    echo -e "${CYAN}================================================${NC}"
}

setup_java() {
    if [ -z "${JAVA_HOME:-}" ]; then
        if [[ "$OSTYPE" == "darwin"* ]]; then
            # macOS auto-detection
            if [ -x "/usr/libexec/java_home" ]; then
                export JAVA_HOME=$(/usr/libexec/java_home -v 17 2>/dev/null || /usr/libexec/java_home 2>/dev/null || true)
                echo "Auto-detected macOS JAVA_HOME: $JAVA_HOME"
            fi
        elif [[ "$OSTYPE" == "linux"* ]]; then
            # Linux auto-detection
            for dir in /usr/lib/jvm/java-17-openjdk-amd64 /usr/lib/jvm/default-java /usr/lib/jvm/java-11-openjdk-amd64; do
                if [ -d "$dir" ]; then
                    export JAVA_HOME="$dir"
                    export PATH="$dir/bin:$PATH"
                    echo "Auto-detected Linux JAVA_HOME: $JAVA_HOME"
                    break
                fi
            done
        fi
    fi

    if [ -z "${JAVA_HOME:-}" ]; then
        echo -e "${YELLOW}WARNING: JAVA_HOME is not set and could not be auto-detected.${NC}"
        echo -e "${YELLOW}Android builds may fail if JDK is missing.${NC}"
    else
        echo "Using JAVA_HOME: $JAVA_HOME"
    fi
}

clean_and_get() {
    write_header "Cleaning & Getting Dependencies"
    echo "Running flutter clean..."
    flutter clean || { echo -e "${RED}flutter clean failed.${NC}"; return 1; }
    echo "Running flutter pub get..."
    flutter pub get || { echo -e "${RED}flutter pub get failed.${NC}"; return 1; }
    echo -e "${GREEN}Dependencies successfully updated!${NC}"
}

run_verification() {
    write_header "Running System Verification"
    echo "Analyzing code structure (flutter analyze)..."
    flutter analyze || { echo -e "${RED}flutter analyze failed.${NC}"; return 1; }
    
    echo "Running full automated test suite (flutter test)..."
    flutter test || { echo -e "${RED}flutter test failed.${NC}"; return 1; }
    echo -e "${GREEN}Verification checks completed successfully! (100% GREEN)${NC}"
}

compile_android_debug() {
    setup_java
    write_header "Building Android Debug APK"
    flutter build apk --debug --target-platform android-arm64 || { echo -e "${RED}Android debug build failed.${NC}"; return 1; }
    echo -e "${GREEN}Success! APK generated in build/app/outputs/flutter-apk/app-debug.apk${NC}"
}

compile_android_release() {
    setup_java
    write_header "Building Android Release APK"
    flutter build apk --release --target-platform android-arm64 || { echo -e "${RED}Android release build failed.${NC}"; return 1; }
    echo -e "${GREEN}Success! APK generated in build/app/outputs/flutter-apk/app-release.apk${NC}"
}

compile_macos() {
    write_header "Building macOS Desktop Release"
    if [[ "$OSTYPE" != "darwin"* ]]; then
        echo -e "${RED}macOS builds require a Mac host system.${NC}"
        return 1
    fi
    flutter build macos --release || { echo -e "${RED}macOS release build failed.${NC}"; return 1; }
    echo -e "${GREEN}Success! Bundle built in build/macos/Build/Products/Release/CapStudio.app${NC}"
}

compile_web() {
    write_header "Building Web Production PWA"
    flutter build web --release --pwa-strategy offline-first || { echo -e "${RED}Web build failed.${NC}"; return 1; }
    echo -e "${GREEN}Success! Web files built in build/web/${NC}"
}

compile_linux() {
    write_header "Building Linux Desktop Release"
    if [[ "$OSTYPE" != "linux"* ]]; then
        echo -e "${RED}Linux builds require a Linux host system.${NC}"
        return 1
    fi
    flutter build linux --release || { echo -e "${RED}Linux release build failed.${NC}"; return 1; }
    echo -e "${GREEN}Success! Linux bundle built in build/linux/x64/release/bundle/${NC}"
}

compile_whisper_shared() {
    write_header "Compiling whisper.cpp Shared Library for FFI"
    local script="$SCRIPT_DIR/compile_whisper_shared.sh"
    if [ -f "$script" ]; then
        chmod +x "$script"
        "$script"
    else
        echo -e "${RED}Could not locate compile_whisper_shared.sh at $script${NC}"
        return 1
    fi
}

update_submodules() {
    write_header "Updating whisper.cpp Submodule"
    git submodule init
    git submodule update --recursive || { echo -e "${RED}Submodule update failed.${NC}"; return 1; }
    echo -e "${GREEN}Submodules updated!${NC}"
}

run_safe_upgrade() {
    write_header "Running Safe Package Upgrades"
    flutter pub upgrade || { echo -e "${RED}flutter pub upgrade failed.${NC}"; return 1; }
    flutter analyze || { echo -e "${RED}flutter analyze failed after upgrades.${NC}"; return 1; }
    echo -e "${GREEN}Upgrades successfully verified!${NC}"
}

show_usage() {
    echo "Usage: $0 [OPTION]"
    echo ""
    echo "CapStudio Master Build & Update Utility for macOS and Linux."
    echo "If run without arguments in an interactive shell, launches the interactive menu."
    echo ""
    echo "Options:"
    echo "  1, clean             Clean & Fetch Dependencies (flutter clean & pub get)"
    echo "  2, verify            Run Verification Checks (flutter analyze & test)"
    echo "  3, android-debug     Build Android Debug APK"
    echo "  4, android-release   Build Android Release APK"
    echo "  5, macos             Build macOS Desktop App"
    echo "  6, web               Build Web Production PWA"
    echo "  7, linux             Build Linux Desktop App"
    echo "  8, whisper-shared    Compile Shared whisper library (.dylib / .so)"
    echo "  9, submodules        Update whisper.cpp Native Submodule"
    echo "  10, upgrade          Perform Safe Dependency Upgrades"
    echo "  -h, --help, help     Show this help message"
}

dispatch_action() {
    case "$1" in
        1|clean)             clean_and_get ;;
        2|verify)            run_verification ;;
        3|android-debug)     compile_android_debug ;;
        4|android-release)   compile_android_release ;;
        5|macos)             compile_macos ;;
        6|web)               compile_web ;;
        7|linux)             compile_linux ;;
        8|whisper-shared)    compile_whisper_shared ;;
        9|submodules)        update_submodules ;;
        10|upgrade)          run_safe_upgrade ;;
        -h|--help|help)      show_usage; exit 0 ;;
        *)
            echo -e "${RED}Unknown action: $1${NC}" >&2
            show_usage >&2
            exit 1
            ;;
    esac
}

# Handle command-line argument dispatch
if [ $# -gt 0 ]; then
    dispatch_action "$1"
    exit $?
fi

# Guard against infinite loop in non-interactive environment
if [ ! -t 0 ]; then
    show_usage >&2
    exit 1
fi

# Interactive Menu Loop
while true; do
    echo -e "\n${YELLOW}================================================${NC}"
    echo -e "       ${CYAN}CapStudio Master Controller (Unix)${NC}"
    echo -e "${YELLOW}================================================${NC}"
    echo " 1. Clean & Fetch Dependencies (flutter clean)"
    echo " 2. Run Verification Checks (analyze & test)"
    echo " 3. Build Android Debug APK (Local Testing)"
    echo " 4. Build Android Release APK (Distribution)"
    echo " 5. Build macOS Desktop App"
    echo " 6. Build Web Production PWA"
    echo " 7. Build Linux Desktop App"
    echo " 8. Compile Shared whisper library (.dylib / .so)"
    echo " 9. Update whisper.cpp Native Submodule"
    echo " 10. Perform Safe Dependency Upgrades"
    echo " 11. Exit"
    echo -e "${YELLOW}================================================${NC}"
    
    read -p "Select an option (1-11): " choice
    
    case "$choice" in
        1) clean_and_get ;;
        2) run_verification ;;
        3) compile_android_debug ;;
        4) compile_android_release ;;
        5) compile_macos ;;
        6) compile_web ;;
        7) compile_linux ;;
        8) compile_whisper_shared ;;
        9) update_submodules ;;
        10) run_safe_upgrade ;;
        11) echo "Exiting Master Controller. Goodbye!"; break ;;
        *) echo -e "${RED}Invalid option. Please choose 1-11.${NC}" ;;
    esac
    
    echo ""
    read -p "Press Enter to return to menu..."
done
