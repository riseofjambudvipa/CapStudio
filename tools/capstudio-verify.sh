#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

# Prevent $BASH_ENV (~/.bashrc) from silently changing cwd inside bash-based CLI wrappers.
unset BASH_ENV

TMP_ROOT="${TMPDIR:-/tmp}"
export PATH="$HOME/.cargo/bin:/usr/local/cargo/bin:$HOME/flutter/bin:$PATH"
# Avoid SIGBUS on small tmpfs/overlay /tmp when container env pre-sets CARGO_TARGET_DIR=/tmp/...
if [[ -z "${CARGO_TARGET_DIR:-}" || "${CARGO_TARGET_DIR}" == /tmp/* ]]; then
  export CARGO_TARGET_DIR="$HOME/.cache/capstudio-cargo-target"
fi
export PUB_CACHE="${PUB_CACHE:-$TMP_ROOT/pub_cache}"
# Keep workspace debug/test builds fast and well below small tmpfs/overlay caps.
export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
export RUSTFLAGS="${RUSTFLAGS:--C debuginfo=0}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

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

ensure_tmp_headroom() {
  local avail_kb
  avail_kb=$(df -Pk "$TMP_ROOT" 2>/dev/null | awk 'NR==2 {print $4}')
  if [[ -n "$avail_kb" && "$avail_kb" -lt 1572864 ]]; then
    echo "==> Freeing $CARGO_TARGET_DIR ($TMP_ROOT < 1.5 GiB available)"
    cargo clean >/dev/null 2>&1 || true
  fi
}

ensure_tmp_headroom

run_guard() {
  echo "==> Running CapStudio architecture guard"
  python3 -B "$REPO_ROOT/tools/capstudio-arch-guard.py"
  echo "==> Running CapStudio static bug & security vulnerability hunter"
  python3 -B "$REPO_ROOT/tools/capstudio-security-bug-hunter.py"
  echo "==> Running CapStudio tool script unit tests"
  python3 -B -m unittest discover -s "$REPO_ROOT/tools" -p "test_*.py" -v
}

run_rust_workspace() {
  echo "==> Running Rust workspace tests and clippy (-j $CARGO_BUILD_JOBS)"
  cargo test --workspace -j "$CARGO_BUILD_JOBS"
  ensure_tmp_headroom
  cargo clippy --workspace --all-targets -j "$CARGO_BUILD_JOBS" -- -D warnings
}

run_rust_crate() {
  if [[ -z "$CRATE_PATH" || ! -f "$REPO_ROOT/$CRATE_PATH/Cargo.toml" ]]; then
    echo "Crate manifest not found: $CRATE_PATH/Cargo.toml" >&2
    exit 1
  fi
  echo "==> Running scoped crate tests and clippy for $CRATE_PATH"
  cargo test --manifest-path "$REPO_ROOT/$CRATE_PATH/Cargo.toml" -j "$CARGO_BUILD_JOBS"
  cargo clippy --manifest-path "$REPO_ROOT/$CRATE_PATH/Cargo.toml" --all-targets -j "$CARGO_BUILD_JOBS" -- -D warnings
}

ensure_bridge_cdylib() {
  local candidate=""
  for path in \
    "$CARGO_TARGET_DIR/debug/libcapstudio_bridge.so" \
    "$CARGO_TARGET_DIR/release/libcapstudio_bridge.so" \
    "$CARGO_TARGET_DIR/debug/libcapstudio_bridge.dylib" \
    "$CARGO_TARGET_DIR/release/libcapstudio_bridge.dylib" \
    "$CARGO_TARGET_DIR/debug/capstudio_bridge.dll" \
    "$CARGO_TARGET_DIR/release/capstudio_bridge.dll"; do
    if [[ -f "$path" ]]; then
      candidate="$path"
      break
    fi
  done
  if [[ -z "$candidate" ]]; then
    ensure_tmp_headroom
    echo "==> Building capstudio-bridge cdylib for live dart:ffi tests"
    cargo build -p capstudio-bridge -j "$CARGO_BUILD_JOBS"
    for path in \
      "$CARGO_TARGET_DIR/debug/libcapstudio_bridge.so" \
      "$CARGO_TARGET_DIR/debug/libcapstudio_bridge.dylib" \
      "$CARGO_TARGET_DIR/debug/capstudio_bridge.dll"; do
      if [[ -f "$path" ]]; then
        candidate="$path"
        break
      fi
    done
  fi
  if [[ -n "$candidate" ]]; then
    export CAPSTUDIO_BRIDGE_LIB="$candidate"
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
