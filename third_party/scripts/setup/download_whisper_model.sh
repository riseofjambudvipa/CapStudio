#!/usr/bin/env bash
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.

set -euo pipefail

# Check if model is supported
SUPPORTED_MODELS=("tiny" "tiny.en" "base" "base.en" "small" "small.en" "medium" "medium.en" "large-v1" "large-v2" "large-v3" "large-v3-turbo")

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    echo "Usage: ./download_whisper_model.sh [MODEL_NAME] or bash third_party/scripts/setup/download_whisper_model.sh [MODEL_NAME]"
    echo ""
    echo "Downloads pre-quantized GGML Whisper model weights into assets/models/."
    echo "Supported models: ${SUPPORTED_MODELS[*]}"
    echo "Default: base"
    exit 0
fi

# Default to base model if no argument is provided
MODEL_NAME=${1:-base}

# Check if the model is in the list
VALID=false
for m in "${SUPPORTED_MODELS[@]}"; do
    if [ "$m" = "$MODEL_NAME" ]; then
        VALID=true
        break
    fi
done

if [ "$VALID" = false ]; then
    echo "ERROR: Unsupported model name: $MODEL_NAME" >&2
    echo "Supported models: ${SUPPORTED_MODELS[*]}" >&2
    exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "$SCRIPT_DIR/../../pubspec.yaml" ]; then
    PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
else
    PROJECT_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"
fi

# Download to assets/models
MODELS_DIR="$PROJECT_ROOT/assets/models"
mkdir -p "$MODELS_DIR"

URL="https://huggingface.co/ggml-org/whisper.cpp/resolve/main/ggml-${MODEL_NAME}.bin"
OUTPUT_FILE="$MODELS_DIR/ggml-${MODEL_NAME}.bin"

echo "----------------------------------------"
echo "Downloading Whisper model: $MODEL_NAME..."
echo "URL: $URL"
echo "Destination: $OUTPUT_FILE"
echo "----------------------------------------"

if command -v curl >/dev/null 2>&1; then
    curl -f -L --progress-bar "$URL" -o "$OUTPUT_FILE"
elif command -v wget >/dev/null 2>&1; then
    wget -O "$OUTPUT_FILE" "$URL"
else
    echo "ERROR: Neither curl nor wget is installed. Cannot download." >&2
    exit 1
fi

if [ ! -s "$OUTPUT_FILE" ]; then
    rm -f "$OUTPUT_FILE"
    echo "ERROR: Download failed or resulted in an empty file." >&2
    exit 1
fi

echo "----------------------------------------"
echo "Download completed successfully!"
echo "Model ready at: $OUTPUT_FILE"
echo "----------------------------------------"
