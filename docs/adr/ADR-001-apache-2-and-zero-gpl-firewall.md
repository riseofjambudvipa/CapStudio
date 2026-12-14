# ADR-001: Single Apache-2.0 License & Zero-GPL Commercial Firewall

- **Status:** Accepted
- **Date:** 2026-12-14

## Context
CapStudio targets 6 platforms including Apple App Store (iOS/macOS) and Google Play (Android), and must allow unrestricted commercial and open-source creator use without copyleft or non-commercial licensing traps.

## Decision
1. License all CapStudio code under **Apache-2.0** (`SPDX-License-Identifier: Apache-2.0`) with mandatory `LICENSE` and `NOTICE` files.
2. Enforce a mechanical Zero-GPL firewall via `deny.toml` allowing only `Apache-2.0`, `MIT`, `BSD-2/3-Clause`, `ISC`, `Zlib`, `Unicode-3.0`, `CC0-1.0`, `Unlicense`, and unmodified `MPL-2.0`.
3. Explicitly ban GPL, LGPL, AGPL, CC-BY-NC, PolyForm NC, and capped community licenses across all Rust crates, Dart packages, shaders, and ONNX models.

## Consequences
- 100% App Store & commercial compliance.
- Pure-Rust/permissive replacements (`shiguredo_mp4`, `hayro`, `quantette`, `rhai`, `clack-host`) replace legacy GPL tooling (`FFmpeg libx264`, `poppler`, `mupdf`, `vid.stab`).
