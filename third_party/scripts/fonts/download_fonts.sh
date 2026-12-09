#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.

# CapStudio Font Download Script (Bash/macOS/Linux)
# Downloads curated typography and localized language fonts from Google Fonts.
# Creative design fonts are placed in assets/fonts/design/ (min size: 25 KB)
# Localized language fonts are placed in assets/fonts/languages/ (min size: 80 KB)
#
# Usage:
#   ./download_fonts.sh [--force] [--design-only] [--languages-only] [-h|--help]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"

DESIGN_DEST="$PROJECT_ROOT/assets/fonts/design"
LANG_DEST="$PROJECT_ROOT/assets/fonts/languages"
mkdir -p "$DESIGN_DEST" "$LANG_DEST"

BASE="https://github.com/google/fonts/raw/main/ofl"

FORCE=false
DESIGN_ONLY=false
LANGUAGES_ONLY=false

show_help() {
    cat <<EOF
CapStudio Font Download Utility (Bash)
Usage: $(basename "$0") [OPTIONS]

Options:
  --force           Forces re-download of fonts even if already present on disk
  --design-only     Downloads only creative design fonts into assets/fonts/design/
  --languages-only  Downloads only localized Noto fonts into assets/fonts/languages/
  -h, --help        Show this help message and exit
EOF
}

for arg in "$@"; do
    case "$arg" in
        --force)
            FORCE=true
            ;;
        --design-only)
            DESIGN_ONLY=true
            ;;
        --languages-only)
            LANGUAGES_ONLY=true
            ;;
        -h|--help)
            show_help
            exit 0
            ;;
        *)
            echo "Unknown option: $arg" >&2
            show_help
            exit 1
            ;;
    esac
done

get_file_size() {
    local file="$1"
    local size=0
    size=$(stat -f%z "$file" 2>/dev/null || stat -c%s "$file" 2>/dev/null || echo 0)
    size=$(echo "$size" | tr -d '[:space:]')
    if ! [[ "$size" =~ ^[0-9]+$ ]]; then
        size=0
    fi
    echo "$size"
}

SUCCESS_COUNT=0
FAILED_COUNT=0
declare -a FAILED_LIST=()

download_font() {
    local url="$1" out="$2" min_size="${3:-25000}"
    local size=0

    if [ "$FORCE" = false ] && [ -f "$out" ]; then
        size=$(get_file_size "$out")
        if [ "$size" -ge "$min_size" ]; then
            echo "  [SKIP] $(basename "$out") (already present: $((size / 1024)) KB)"
            SUCCESS_COUNT=$((SUCCESS_COUNT + 1))
            return 0
        fi
    fi

    echo "Downloading $(basename "$out")..."
    for i in 1 2 3; do
        if curl -fsSL --retry 2 -o "$out" "$url"; then
            size=$(get_file_size "$out")
            if [ "$size" -ge "$min_size" ]; then
                echo "  [OK] $(basename "$out") ($((size / 1024)) KB)"
                SUCCESS_COUNT=$((SUCCESS_COUNT + 1))
                return 0
            fi
            echo "  WARNING: File too small ($size bytes < $min_size bytes), retrying..."
            rm -f "$out"
        fi
        sleep $((i * 2))
    done

    echo "  [FAIL] $(basename "$out")" >&2
    rm -f "$out"
    FAILED_COUNT=$((FAILED_COUNT + 1))
    FAILED_LIST+=("$(basename "$out")")
    return 1
}

if [ "$LANGUAGES_ONLY" = false ]; then
    echo "=== DOWNLOADING DESIGN FONTS ==="
    echo "Destination: $DESIGN_DEST (Min size threshold: 25 KB)"

    # Variable fonts (contain all weights)
    download_font "$BASE/montserrat/Montserrat%5Bwght%5D.ttf"              "$DESIGN_DEST/Montserrat-Variable.ttf" 25000 || true
    download_font "$BASE/outfit/Outfit%5Bwght%5D.ttf"                      "$DESIGN_DEST/Outfit-Variable.ttf" 25000 || true
    download_font "$BASE/raleway/Raleway%5Bwght%5D.ttf"                    "$DESIGN_DEST/Raleway-Variable.ttf" 25000 || true
    download_font "$BASE/orbitron/Orbitron%5Bwght%5D.ttf"                  "$DESIGN_DEST/Orbitron-Variable.ttf" 25000 || true
    download_font "$BASE/urbanist/Urbanist%5Bwght%5D.ttf"                  "$DESIGN_DEST/Urbanist-Variable.ttf" 25000 || true
    download_font "$BASE/fraunces/Fraunces%5BSOFT%2CWONK%2Copsz%2Cwght%5D.ttf" "$DESIGN_DEST/Fraunces-Variable.ttf" 25000 || true
    download_font "$BASE/gabarito/Gabarito%5Bwght%5D.ttf"                  "$DESIGN_DEST/Gabarito-Variable.ttf" 25000 || true
    download_font "$BASE/oswald/Oswald%5Bwght%5D.ttf"                      "$DESIGN_DEST/Oswald-Variable.ttf" 25000 || true
    download_font "$BASE/caveat/Caveat%5Bwght%5D.ttf"                      "$DESIGN_DEST/Caveat-Variable.ttf" 25000 || true
    download_font "$BASE/exo2/Exo2%5Bwght%5D.ttf"                          "$DESIGN_DEST/Exo2-Variable.ttf" 25000 || true
    download_font "$BASE/nunito/Nunito%5Bwght%5D.ttf"                      "$DESIGN_DEST/Nunito-Variable.ttf" 25000 || true
    download_font "$BASE/spacegrotesk/SpaceGrotesk%5Bwght%5D.ttf"          "$DESIGN_DEST/SpaceGrotesk-Variable.ttf" 25000 || true
    download_font "$BASE/playfairdisplay/PlayfairDisplay%5Bwght%5D.ttf"    "$DESIGN_DEST/PlayfairDisplay-Variable.ttf" 25000 || true
    download_font "$BASE/dancingscript/DancingScript%5Bwght%5D.ttf"        "$DESIGN_DEST/DancingScript-Variable.ttf" 25000 || true

    # Static fonts (single weight)
    download_font "$BASE/anton/Anton-Regular.ttf"                          "$DESIGN_DEST/Anton-Regular.ttf" 25000 || true
    download_font "$BASE/bebasneue/BebasNeue-Regular.ttf"                  "$DESIGN_DEST/BebasNeue-Regular.ttf" 25000 || true
    download_font "$BASE/bangers/Bangers-Regular.ttf"                      "$DESIGN_DEST/Bangers-Regular.ttf" 25000 || true
    download_font "$BASE/poppins/Poppins-Bold.ttf"                         "$DESIGN_DEST/Poppins-Bold.ttf" 25000 || true
    download_font "$BASE/poppins/Poppins-ExtraBold.ttf"                    "$DESIGN_DEST/Poppins-ExtraBold.ttf" 25000 || true
    download_font "$BASE/dmserifdisplay/DMSerifDisplay-Regular.ttf"        "$DESIGN_DEST/DMSerifDisplay-Regular.ttf" 25000 || true
    download_font "$BASE/comicneue/ComicNeue-Bold.ttf"                     "$DESIGN_DEST/ComicNeue-Bold.ttf" 25000 || true
    download_font "$BASE/rubikglitch/RubikGlitch-Regular.ttf"              "$DESIGN_DEST/RubikGlitch-Regular.ttf" 25000 || true
    download_font "$BASE/pacifico/Pacifico-Regular.ttf"                    "$DESIGN_DEST/Pacifico-Regular.ttf" 25000 || true
    download_font "$BASE/blackhansans/BlackHanSans-Regular.ttf"            "$DESIGN_DEST/BlackHanSans-Regular.ttf" 25000 || true
    download_font "$BASE/righteous/Righteous-Regular.ttf"                  "$DESIGN_DEST/Righteous-Regular.ttf" 25000 || true
    download_font "$BASE/lobster/Lobster-Regular.ttf"                      "$DESIGN_DEST/Lobster-Regular.ttf" 25000 || true
    download_font "$BASE/pressstart2p/PressStart2P-Regular.ttf"            "$DESIGN_DEST/PressStart2P-Regular.ttf" 25000 || true
fi

if [ "$DESIGN_ONLY" = false ]; then
    echo ""
    echo "=== DOWNLOADING NOTO LANGUAGE FONTS ==="
    echo "Destination: $LANG_DEST (Min size threshold: 80 KB)"

    download_font "$BASE/notosans/NotoSans%5Bwdth%2Cwght%5D.ttf"                     "$LANG_DEST/NotoSans-Variable.ttf" 80000 || true
    download_font "$BASE/notosansdevanagari/NotoSansDevanagari%5Bwdth%2Cwght%5D.ttf" "$LANG_DEST/NotoSansDevanagari-Variable.ttf" 80000 || true
    download_font "$BASE/notosansarabic/NotoSansArabic%5Bwdth%2Cwght%5D.ttf"         "$LANG_DEST/NotoSansArabic-Variable.ttf" 80000 || true
    download_font "$BASE/notosansthai/NotoSansThai%5Bwdth%2Cwght%5D.ttf"             "$LANG_DEST/NotoSansThai-Variable.ttf" 80000 || true
    download_font "$BASE/notosanshebrew/NotoSansHebrew%5Bwdth%2Cwght%5D.ttf"         "$LANG_DEST/NotoSansHebrew-Variable.ttf" 80000 || true
    download_font "$BASE/notosanstamil/NotoSansTamil%5Bwdth%2Cwght%5D.ttf"           "$LANG_DEST/NotoSansTamil-Variable.ttf" 80000 || true
    download_font "$BASE/notosanstelugu/NotoSansTelugu%5Bwdth%2Cwght%5D.ttf"         "$LANG_DEST/NotoSansTelugu-Variable.ttf" 80000 || true
    download_font "$BASE/notosansbengali/NotoSansBengali%5Bwdth%2Cwght%5D.ttf"       "$LANG_DEST/NotoSansBengali-Variable.ttf" 80000 || true
    download_font "$BASE/notosansgujarati/NotoSansGujarati%5Bwdth%2Cwght%5D.ttf"     "$LANG_DEST/NotoSansGujarati-Variable.ttf" 80000 || true
    download_font "$BASE/notosanskannada/NotoSansKannada%5Bwdth%2Cwght%5D.ttf"       "$LANG_DEST/NotoSansKannada-Variable.ttf" 80000 || true
    download_font "$BASE/notosansmalayalam/NotoSansMalayalam%5Bwdth%2Cwght%5D.ttf"   "$LANG_DEST/NotoSansMalayalam-Variable.ttf" 80000 || true
    download_font "$BASE/notosansgurmukhi/NotoSansGurmukhi%5Bwdth%2Cwght%5D.ttf"     "$LANG_DEST/NotoSansGurmukhi-Variable.ttf" 80000 || true
    download_font "$BASE/notosansoriya/NotoSansOriya%5Bwdth%2Cwght%5D.ttf"           "$LANG_DEST/NotoSansOriya-Variable.ttf" 80000 || true
    download_font "$BASE/notosanssinhala/NotoSansSinhala%5Bwdth%2Cwght%5D.ttf"       "$LANG_DEST/NotoSansSinhala-Variable.ttf" 80000 || true
    download_font "$BASE/notosansmyanmar/NotoSansMyanmar%5Bwdth%2Cwght%5D.ttf"       "$LANG_DEST/NotoSansMyanmar-Variable.ttf" 80000 || true
    download_font "$BASE/notosanskhmer/NotoSansKhmer%5Bwdth%2Cwght%5D.ttf"           "$LANG_DEST/NotoSansKhmer-Variable.ttf" 80000 || true
    download_font "$BASE/notosanslao/NotoSansLao%5Bwdth%2Cwght%5D.ttf"               "$LANG_DEST/NotoSansLao-Variable.ttf" 80000 || true
    download_font "$BASE/notosansgeorgian/NotoSansGeorgian%5Bwdth%2Cwght%5D.ttf"     "$LANG_DEST/NotoSansGeorgian-Variable.ttf" 80000 || true
    download_font "$BASE/notosansarmenian/NotoSansArmenian%5Bwdth%2Cwght%5D.ttf"     "$LANG_DEST/NotoSansArmenian-Variable.ttf" 80000 || true
    download_font "$BASE/notosansethiopic/NotoSansEthiopic%5Bwdth%2Cwght%5D.ttf"     "$LANG_DEST/NotoSansEthiopic-Variable.ttf" 80000 || true
    download_font "$BASE/notonastaliqurdu/NotoNastaliqUrdu%5Bwght%5D.ttf"            "$LANG_DEST/NotoNastaliqUrdu-Variable.ttf" 80000 || true
fi

echo ""
echo "=== SUMMARY ==="
TOTAL_DESIGN=$(find "$DESIGN_DEST" -name "*.ttf" 2>/dev/null | wc -l | tr -d ' ')
TOTAL_LANG=$(find "$LANG_DEST" -name "*.ttf" 2>/dev/null | wc -l | tr -d ' ')
echo "Verified/Downloaded: $SUCCESS_COUNT"
echo "Failed downloads:    $FAILED_COUNT"
echo "Design fonts on disk:   $TOTAL_DESIGN files"
echo "Language fonts on disk: $TOTAL_LANG files"

if [ "$FAILED_COUNT" -gt 0 ]; then
    echo ""
    echo "Error: The following $FAILED_COUNT font(s) failed to download:" >&2
    for item in "${FAILED_LIST[@]}"; do
        echo "  - $item" >&2
    done
    exit 1
fi

echo "All requested fonts successfully verified and ready!"
exit 0
