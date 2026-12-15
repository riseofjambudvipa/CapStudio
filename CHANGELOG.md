# Changelog

## [0.1.0-milestone5] - 2026-12-15
### Added
- **Word Panel & Chapter Studio (`apps/capstudio_app/lib/features/editor/word_panel/`)**: Word-level CRUD caption editor, Transcription Quality cards (`0–100` score, WPM, overlap/gap/micro-word diagnostics), round-robin Auto-Fill Sounds bar (`4` presets + density slider), multilingual English/Hindi AI Custom Emoji dialog, and YouTube-compliant Chapter Generator (`00:00` opening + multilingual topic-shift detection), wired into `CapStudioApp` (`124/124` Flutter tests passing).
- **Live Loopback MCP HTTP/1.1 Server (`capstudio-mcp`)**: Pure-Rust `std::net::TcpListener` JSON-RPC 2.0 server strictly bound to `127.0.0.1`, serving all 16 CapStudio studio tools (`initialize`, `tools/list`, `tools/call` with RFC 6902 dry-run patch preview), enforcing DNS-rebinding `Host`/`Origin`, constant-time `Mcp-Session-Id`, `POST`-only, and 1 MiB body cap, verified with live TCP E2E tests.
- **Full-Window Export Project Studio (`apps/capstudio_app/lib/features/exporter/`)**: Presets (`1080p60`/`4K30`/`Shorts 9:16`/`Draft 720p`), codecs (`H.264`/`HEVC`/`AV1`), Audio Mastering & Ducking (`-14`/`-16`/`-24` LUFS), Auto-Reframe (`16:9`/`9:16`/`1:1`/`4:5`), `.srt`/`.vtt`/`.ass` + burn-in, `.capstudio` portable bundle validator, and Batch Export queue sheet.
- **Multi-Track B-Roll, Stock, Transitions, Zooms, Hook Title & WGSL FX (`apps/capstudio_app/lib/features/editor_panels/`)**: Overlap-guarded multi-track B-Roll CRUD, offline/stock media filterable picker, 12 transition presets, 8 camera zoom presets, Hook Title safe-zone editor, and WGSL color/effects sliders.
- **Studio Manager (`apps/capstudio_app/lib/features/studio_manager/`)**: Onboarding & asset recovery checklist, Downloadable Pack Manager (5 UHD `emoji-pack-v1.0` packs + 4 Whisper models + SFX pack) with fail-closed SHA-256 & RAM/disk budget guards, `.vskill` Plugin Manager with Ed25519 + capability approval gates, and timestamped project collaboration comments.
- **Live Rust↔Flutter C-ABI FFI Bridge (`capstudio-bridge` + `apps/capstudio_app/lib/core/ffi/`)**: Compiled `cdylib`/`staticlib` exporting panic-safe `capstudio_*` C-ABI symbols (`capstudio_engine_new`, `capstudio_engine_execute_json`, `capstudio_engine_snapshot_json`, `capstudio_providers_json`, `capstudio_redact_text`, `capstudio_bytes_alloc`/`free`, `capstudio_string_free`) bound from pure `dart:ffi` with live `AddTrack`/`AddClip`/`Undo`/`Redo`, provider discovery, and secret redaction tests running against compiled `libcapstudio_bridge.so`.
- **Offline Speech & Subtitle Engine (`capstudio-ai-offline`)**: Complete `.srt`, `.vtt`, and `.ass` parser/serializer (preserving multi-line & Hindi Devanagari + active-word highlight tags), 16 kHz mono RIFF WAV parser/encoder, RMS/ZCR VAD silence cut-list detector, 256-point FFT spectral-centroid speaker diarizer, and Whisper model tier RAM/thread planner.
- **Full Editor Studio UI & 120 Kinetic Caption Styles (`apps/capstudio_app/lib/features/editor/`)**: 120 unique kinetic caption styles across 10 creator categories, `CaptionOverlay` + `EmojiMotionAnimator`, word-level CRUD controller with Auto-SFX, Undo/Redo, and `.srt` export dialog (`120x240`–`4K` zero-overflow verified).
- **12-Language L10n, 6 WCAG-AA Palettes & 16 Content Tools (`apps/capstudio_app/lib/core/` & `features/content_tools/`)**: 100% key-parity localization across 12 locales with Arabic RTL detection, 6 WCAG-AA (`>= 4.5`) studio palettes, and all 16 Viral Creator Content Tools wired into the root `CapStudioApp` shell (`110/110` Rust tests, `111/111` Flutter tests passing).

## [0.1.0] - 2026-12-14
### Added
- Clean-slate `Apache-2.0` CapStudio monorepo foundation (`LICENSE`, `NOTICE`, `deny.toml`, `tools/capstudio-arch-guard.py`).
- Living architecture & governance docs (`README.md`, `ARCHITECTURE.md`, `MASTER_BUILD_PLAN.md`, `DEFECT_PREVENTION.md`, `SECURITY.md`, `CONTRIBUTING.md`, `ADR-001` through `ADR-008`).
- `ADR-004`: Opt-in anonymous redacted GitHub bug reports and real E2E/visual QA standards (zero silent telemetry).
- `ADR-005`: Downloadable Ultra-HD Emoji Pack system (`pack.json`, SHA-256 + Zip-Slip protection, dual-resolution preview/export) and 3-tier multilingual CLDR + local ONNX + optional cloud Magic-Emoji pipeline.
- `ADR-006`: Permissive `Apache-2.0`/`MIT` offline TTS (Phonon 31M, Qwen3-TTS, Chatterbox), Wan 2.2 local video, and `wgpu` v30 / `ort` v2 baseline.
- `ADR-007`: MIT-licensed Kandinsky 6.0 Video (`3B Lite` / `29B Pro` synchronized 44 kHz audio + video + lip-sync) and `1.4B` 2-step Video Super-Resolution adapter proposal.
- `ADR-008`: Dual `Apache-2.0`/`MIT` Linebender Vello Sparse Strips (`vello_cpu`, `vello_gpu`, `glifo`) proposal for compute-free 6-platform GPU/WebGL2 + deterministic CPU vector parity.
- `capstudio-api`: Exact `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, and `SecretRedactor` contracts.
- `capstudio-timeline`: Exact rational timeline engine with overlap invariants and atomic grouped Undo/Redo transactions.
- `capstudio-ai-provider`: `OpenRouterProvider` (`:free` + BYOK), `LocalOpenAiCompatibleProvider` (loopback fail-safe), and hardened cross-platform `LocalSecretRedactor`.
- `capstudio-storage`: Crash-safe single SQLite WAL project store (`rusqlite 0.44`), transactional schema migrations, and bounded recovery snapshots.
- `capstudio-graph`: Incremental `petgraph` DAG evaluation graph with dirty-bit propagation and sandboxed `rhai 1.27` keyframe expression evaluator.
- `capstudio-cli`: Headless CLI verifying end-to-end Command Bus transactions and provider routing, plus live binary E2E smoke tests (`info`, `demo-tx`, `providers`).
- `apps/capstudio_app`: Zero-warning Flutter 3.50.3 6-platform UI shell (`package:material_ui/material_ui.dart`) with `50 MiB` `ImageCache` cap, 6 Studio screens (`home`, `timeline`, `code_studio`, `autopilot`, `ai_studio`, `diagnostics`), and `120x240dp`–`4K` zero-overflow matrix QA (`54/54` Flutter tests passing).
- Cross-platform developer tooling in `tools/`: `capstudio-verify.sh`, `capstudio-commit.sh`, `capstudio-backup.py`, and upgraded `capstudio-arch-guard.py` (enforcing `<500 LOC`, zero hardcoded OS paths, and brand version freeze).

### Changed
- Upgraded Flutter dependencies in `apps/capstudio_app` (`material_ui` `1.14.0`, `cupertino_icons` `2.0.0`, `vector_math` `2.4.4`) and Rust font crates (`fontique` `0.14.0`, `read-fonts` `0.47.0`).
- Wired all `29/29` Rust crates into the root workspace (`capstudio-container`, `capstudio-audio`, `capstudio-render`, `capstudio-shaders`, `capstudio-text`, `capstudio-ingest`, `capstudio-ai-offline`, `capstudio-mcp`, `capstudio-diagnostics`, `capstudio-vfx`, `capstudio-publish`, `capstudio-bridge`, `capstudio-skills`, `capstudio-code2video`, `capstudio-trends`, `capstudio-autopilot`, `capstudio-notify`, `capstudio-upload-youtube`, `capstudio-upload-social`, `capstudio-c2pa`, `capstudio-packaging`, `capstudio-templates`, `capstudio-render-3d`).
- Completed 6-platform `.github/workflows/` CI/CD & store compliance release gates (Android 16 KB / API 36, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, Web OPFS COOP/COEP).
- Completed all `36/36` roadmap items (`+36 Done / -0 Remaining`), including `ADR-004` opt-in `BugReportPreviewDialog` UI (`apps/capstudio_app/lib/features/diagnostics`), NTSC `59.94`/`29.97`/`23.976` zero-drift + 100-step Undo/Redo + history-branch redo invalidation + 1-tick overlap boundary + `SplitClip`/`MoveClip`/`TrimClip`/`RemoveClip` atomic group + `< ±15 ms` A/V sync property tests (`98/98` Rust tests passing), and full A-to-Z living documentation sync (`ARCHITECTURE.md`, `docs/modules/README.md`, `docs/api/README.md`).

### Fixed
- Added missing `SPDX-License-Identifier: Apache-2.0` headers across 18 Milestone 1–2 `.rs`/`.dart` source files, achieving `147/147` (100%) SPDX compliance across the workspace.
- Scoped the `smartstring` ban entry in `deny.toml` with `wrappers = ["rhai"]` so CI `cargo deny check licenses bans` passes with `rhai 1.27`'s `compact_str` build while continuing to block all other direct or transitive `smartstring` dependencies.
