#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.

set -euo pipefail

# ==============================================================================
# CapStudio Android Release Keystore Generator (Linux / macOS)
# ==============================================================================

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    echo "Usage: ./generate_android_keystore.sh [KEYSTORE_PATH] [ALIAS]"
    echo ""
    echo "Generates an RSA 2048-bit Android release signing keystore and formats GitHub CI secrets."
    echo "Default Keystore: android/app/capstudio-release.jks"
    echo "Default Alias: capstudio"
    exit 0
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"

KEYSTORE_PATH="${1:-$PROJECT_ROOT/android/app/capstudio-release.jks}"
ALIAS="${2:-capstudio}"

# Ensure absolute path
if [[ "$KEYSTORE_PATH" != /* ]]; then
    KEYSTORE_PATH="$PROJECT_ROOT/$KEYSTORE_PATH"
fi

echo "=========================================================="
echo "   CapStudio Android Production Keystore Generator        "
echo "=========================================================="
echo "Target Keystore: $KEYSTORE_PATH"
echo ""

if ! command -v keytool &> /dev/null; then
    echo "Error: keytool was not found on PATH. Please install JDK." >&2
    exit 1
fi

read -rsp "Enter password for keystore and alias: " PASSWORD
echo ""

if [ ${#PASSWORD} -lt 6 ]; then
    echo "Error: Password must be at least 6 characters." >&2
    exit 1
fi

mkdir -p "$(dirname "$KEYSTORE_PATH")"

echo "Generating keystore at: $KEYSTORE_PATH..."

keytool -genkeypair -v \
    -keystore "$KEYSTORE_PATH" \
    -alias "$ALIAS" \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -storepass "$PASSWORD" \
    -keypass "$PASSWORD" \
    -dname "CN=CapStudio, OU=Engineering, O=CapStudio, L=Global, ST=Global, C=US"

chmod 600 "$KEYSTORE_PATH"
echo "Keystore generated successfully!"

BASE64_PATH="${KEYSTORE_PATH}.base64.txt"
base64 < "$KEYSTORE_PATH" | tr -d '\r\n' > "$BASE64_PATH"
chmod 600 "$BASE64_PATH"

echo "----------------------------------------------------------"
echo "  GITHUB ACTIONS CI SECRETS CONFIGURATION                 "
echo "----------------------------------------------------------"
echo "Add these 4 secrets to your GitHub repository (Settings -> Secrets -> Actions):"
echo ""
echo "  KEYSTORE_BASE64   : (Copied to $BASE64_PATH)"
echo "  KEYSTORE_PASSWORD : [REDACTED - Set to chosen password]"
echo "  KEY_ALIAS         : $ALIAS"
echo "  KEY_PASSWORD      : [REDACTED - Set to chosen password]"
echo "----------------------------------------------------------"

KEY_PROPS="$PROJECT_ROOT/android/key.properties"
cat > "$KEY_PROPS" <<EOF
storePassword=$PASSWORD
keyPassword=$PASSWORD
keyAlias=$ALIAS
storeFile=../app/$(basename "$KEYSTORE_PATH")
EOF
chmod 600 "$KEY_PROPS"

echo "Wrote local properties template to: $KEY_PROPS"
echo "SECURITY WARNING: Never commit .jks, .base64.txt, or key.properties to git."
