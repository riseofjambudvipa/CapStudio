# Contributing to CapStudio

Thank you for contributing to CapStudio! Every change in this monorepo is held to strict **Zero-GPL**, **deterministic**, and **cross-platform** engineering standards.

## Non-Negotiable Engineering Invariants

1. **Zero-GPL Commercial Safety**: All Rust crates, Flutter packages, models, and assets must be permissively licensed (`Apache-2.0`, `MIT`, `BSD`, `ISC`, `MPL-2.0`, `Zlib`, `CC0-1.0`, `Unicode-3.0`, `OFL-1.1`). Enforced by `deny.toml` (`cargo deny check`).
2. **SPDX License Headers**: Every source and tool file must begin with `SPDX-License-Identifier: Apache-2.0`.
3. **500-LOC Modularity Ceiling**: Keep every source file cleanly modular and under `500` lines of code.
4. **Zero Stubs & Zero Hardcoded Paths**: Never commit `todo!()`, `unimplemented!()`, `UnimplementedError`, or hardcoded OS user directory paths.
5. **Version Freeze**: Keep the repository version pinned at `0.1.0` (`0.1.0+1` in Flutter) until an official release promotion is explicitly approved.
6. **6-Platform Compatibility**: Any code in `apps/capstudio_app/lib/` that touches `dart:ffi` or `dart:io` must be isolated behind conditional imports/exports (`if (dart.library.js_interop)`) so `flutter build web --release` stays green alongside native targets.

## Local Development Workflow

```bash
# Rust workspace tests & zero-warning clippy
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Flutter static analysis, tests, and Web build
cd apps/capstudio_app
dart analyze --fatal-infos --fatal-warnings .
flutter test
flutter build web --release
cd ../..

# Architecture & security scanners
python3 tools/capstudio-arch-guard.py
python3 tools/capstudio-security-bug-hunter.py
```

## Pull Request Checklist

- [ ] All Rust tests and `cargo clippy -- -D warnings` pass.
- [ ] `dart analyze --fatal-infos --fatal-warnings` and `flutter test` pass.
- [ ] `flutter build web --release` succeeds without `dart:ffi`/`dart:io` leaks.
- [ ] `python3 tools/capstudio-arch-guard.py` reports `PASSED`.
- [ ] `python3 tools/capstudio-security-bug-hunter.py` reports `CRITICAL/HIGH=0 | MEDIUM=0`.
- [ ] Relevant docs (`docs/api/README.md`, `docs/modules/README.md`, `CHANGELOG.md`) are updated in the same PR.

Please follow our [Code of Conduct](CODE_OF_CONDUCT.md) in all interactions.
