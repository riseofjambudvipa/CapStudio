<!-- SPDX-License-Identifier: Apache-2.0 -->
# CapStudio Ground-Truth Engineering Gap Roadmap

This document records the verified, side-by-side audit comparing retired CapStudio 1.0 (`/home/spark/CapStudio-retired`, read-only) against CapStudio 2.0 (`/home/spark/capstudio-monorepo`) across UI/UX, naming hygiene, real media pipelines, assets/L10n, and 6-platform build readiness. All scheduled maintenance runs must execute against these concrete gaps rather than adding new synthetic JSON probe cards.

## 1. Naming Hygiene & Debt Burn-Down (Ratchet: `tools/naming_debt_ratchet.json`)
- **Current Debt:** `272` source/test files carry roadmap-numbered filenames (`m[0-9]+`, `milestone`, `wave`, `v1_parity`), alongside `72` Dart classes/mixins and `52` Rust `mod` declarations.
- **Hard Guard:** `tools/capstudio-arch-guard.py` now enforces `ROADMAP_FILENAME_PATTERN` against `tools/naming_debt_ratchet.json`. Zero new roadmap-named files can be added; every cleanup pass must rename/consolidate files to clean domain names and remove them from `tools/naming_debt_ratchet.json` until the count reaches `0`.
- **CI Reference Watchlist:** `.github/workflows/qa-gates.yml` (lines 52–61) references `dhat_m*_heap_zero_leak` test filenames directly; rename those Rust test files and update `qa-gates.yml` atomically in the same commit.

## 2. CapStudio 1.0 -> 2.0 Real Product & UX Gaps (Highest Priority)
1. **Real Video/Audio Playback & SFX Auditioning:** `pro_studio_stage.dart` currently runs a `Ticker` + synthetic FFI preview fallback, and `emoji_sfx_sticker_pickers.dart` has no live audio playback. Wire real decoded frame & audio playback plus SFX preview.
2. **Real Multi-Track Timeline State:** Replace hardcoded static tracks (`Main_Cam_4K_ProRes.mov`, `City_Drone_4K`, `Studio_Macro`) in `pro_studio_timeline.dart` with real imported video, B-roll, BGM, and chapter clips, drag-to-trim handles, and per-track mute/lock headers.
3. **Quarantine Synthetic Probe Cards:** Move JSON probe/telemetry cards (`m34_m37`/`m38`/`m39`/`m40` studio cards, `frame_cache_telemetry_card.dart`, `mcp_telemetry_card.dart`, `ExportDryRunSummaryCard`) behind Diagnostics/Labs so primary editor and export screens stay clean and creator-focused.
4. **Restore Dedicated Creator Dialogs:** Replace stubbed Home Dashboard redirects (`onImportProject`, `onOpenBrandKits`, `onOpenAiThumbnails`, `onDemoMode`) and restore deep Word Panel dialogs (Time Edit, Caption Line Settings, Right-Click Word Context Menu, Chapter Generator, Review Comments).
5. **Streamline Export Studio & Root L10n/Routing:** Group `export_studio_screen.dart` into core Export vs collapsible Pro Interchange (C2PA/EDL/HDR10+/OPFS), wire root `Directionality`/locale switching in `main.dart`, and consolidate fragmented L10n string shards into feature-grouped files.

## 3. Real Media Engine & Assets Wiring Gaps
1. **Real Video/Audio Codec Pipeline:** `crates/capstudio-bridge/src/ffi_media.rs` currently writes uncompressed I420 bytes into an `av01` track and hardcoded 12-byte silence packets into an `Opus` track, and `ffi_preview.rs`/`ffi_export_jobs.rs` render a sliding colored rectangle instead of the live `TimelineEngine` + imported media. Wire real timeline rendering, caption burn-in, and real Zero-GPL codec encoding/decoding.
2. **Real Emoji Pack Downloads & 1,000+ UHD Pack Index:** Replace placeholder `expectedSha256` hashes (`a1b2c3d4...`) in `studio_manager_models.dart` with real release digests, wire a real HTTP `PackTransferRunner` instead of `_runSimulatedTransfer()`, and replace the 32-tile hardcoded `kEmojiPackCatalog` with a real installed-pack index loader.
3. **Fonts & Caption Visual Fidelity:** Support on-demand font pack downloads (restoring access beyond the 7 bundled TTFs + `NotoColorEmoji.ttf`) and upgrade `KineticCaptionStyle` with explicit gradient/shadow/multi-line/animation fields instead of hash-derived preview recipes.

## 4. 6-Platform Native Bridge Build Readiness (`.github/workflows/release-6-platforms.yml`)
- **Linux & Windows x64:** Native `capstudio-bridge` is built and bundled in CI.
- **macOS:** `libcapstudio_bridge.dylib` is copied to `Contents/Frameworks/`; ensure `<exe_dir>/../Frameworks/libcapstudio_bridge.dylib` lookup and `install_name_tool` / ad-hoc signing in CI.
- **Android (`android-api36-16kb`):** Missing `cargo-ndk` cross-compile + `jniLibs/<abi>/libcapstudio_bridge.so` bundling (with 16 KB ELF alignment).
- **iOS (`ios-mobile`):** Missing `aarch64-apple-ios` staticlib/xcframework build and Xcode link step.
- **Web (`web-opfs-coop-coep`):** Needs Rust-to-WASM compilation wired into `capstudio_native_bridge_web.dart` beyond the JS OPFS export worker.
