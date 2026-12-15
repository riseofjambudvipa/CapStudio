#!/usr/bin/env bash
set -euo pipefail

# Prevent $BASH_ENV (~/.bashrc) from silently changing cwd inside bash-based CLI wrappers.
unset BASH_ENV

TMP_ROOT="${TMPDIR:-/tmp}"
export PATH="$HOME/.cargo/bin:/usr/local/cargo/bin:$HOME/flutter/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$TMP_ROOT/cargo_target}"
export PUB_CACHE="${PUB_CACHE:-$TMP_ROOT/pub_cache}"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

MODE="all"
CRATE_PATH=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --crate)
      MODE="crate"
      CRATE_PATH="${2:-}"
      shift 2
      ;;
    --rust)
      MODE="rust"
      shift
      ;;
    --flutter)
      MODE="flutter"
      shift
      ;;
    --guard)
      MODE="guard"
      shift
      ;;
    --all)
      MODE="all"
      shift
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 2
      ;;
  esac
done

echo "==> Storage check"
df -h "$HOME" "$TMP_ROOT" 2>/dev/null || true

if [[ -d "$CARGO_TARGET_DIR" ]]; then
  TARGET_KB=$(du -sk "$CARGO_TARGET_DIR" | awk '{print $1}')
  if (( TARGET_KB > 8388608 )); then
    echo "==> Pruning $CARGO_TARGET_DIR (>8 GiB)"
    rm -rf "$CARGO_TARGET_DIR"
  fi
fi

run_guard() {
  echo "==> Running CapStudio architecture guard"
  python3 "$REPO_ROOT/tools/capstudio-arch-guard.py"
}

run_rust_workspace() {
  echo "==> Running Rust workspace tests and clippy"
  cargo test --workspace
  cargo clippy --workspace --all-targets -- -D warnings
}

run_rust_crate() {
  if [[ -z "$CRATE_PATH" || ! -f "$REPO_ROOT/$CRATE_PATH/Cargo.toml" ]]; then
    echo "Crate manifest not found: $CRATE_PATH/Cargo.toml" >&2
    exit 1
  fi
  echo "==> Running scoped crate tests and clippy for $CRATE_PATH"
  cargo test --manifest-path "$REPO_ROOT/$CRATE_PATH/Cargo.toml"
  cargo clippy --manifest-path "$REPO_ROOT/$CRATE_PATH/Cargo.toml" --all-targets -- -D warnings
}

ensure_bridge_cdylib() {
  if [[ ! -f "$CARGO_TARGET_DIR/debug/libcapstudio_bridge.so" \
     && ! -f "$CARGO_TARGET_DIR/release/libcapstudio_bridge.so" \
     && ! -f "$CARGO_TARGET_DIR/debug/libcapstudio_bridge.dylib" \
     && ! -f "$CARGO_TARGET_DIR/release/libcapstudio_bridge.dylib" \
     && ! -f "$CARGO_TARGET_DIR/debug/capstudio_bridge.dll" \
     && ! -f "$CARGO_TARGET_DIR/release/capstudio_bridge.dll" ]]; then
    echo "==> Building capstudio-bridge cdylib for live dart:ffi tests"
    cargo build -p capstudio-bridge
  fi
}

run_flutter() {
  ensure_bridge_cdylib
  echo "==> Running Flutter analyze and tests in apps/capstudio_app"
  (
    cd "$REPO_ROOT/apps/capstudio_app"
    if ! flutter pub get --offline >/dev/null 2>&1; then
      echo "==> Hydrating Flutter pub cache in $PUB_CACHE"
      flutter pub get
    fi
    flutter analyze --fatal-infos --fatal-warnings
    flutter test --reporter expanded
  )
}

case "$MODE" in
  guard)
    run_guard
    ;;
  rust)
    run_guard
    run_rust_workspace
    ;;
  crate)
    run_guard
    run_rust_crate
    run_rust_workspace
    ;;
  flutter)
    run_guard
    run_flutter
    ;;
  all)
    run_guard
    run_rust_workspace
    run_flutter
    ;;
esac

echo "==> Verification PASSED ($MODE)"
