# Contributing to CapStudio

1. **License:** All contributions are licensed under `Apache-2.0`. Every source file MUST include `SPDX-License-Identifier: Apache-2.0` in its top header block.
2. **Naming:** Always use `CapStudio` (never version-tagged brand suffixes).
3. **Zero-Warning & Arch-Guard Gate:** Before committing, all four commands MUST pass with zero errors and zero warnings:
   - `cargo test --workspace`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `python3 tools/capstudio-arch-guard.py`
   - `cd apps/capstudio_app && flutter analyze --fatal-infos --fatal-warnings && flutter test`
4. **Modularity:** Keep every source file under 500 LOC, zero stubs (`todo!`, `unimplemented!`), and update A-to-Z docs alongside every architectural or API change.
