# CapStudio Modules Registry

## Rust Workspace Crates (`34/34` Wired)

| Crate | Layer | Responsibility |
|---|---|---|
| `crates/capstudio-api` | 1 | Pure typed contracts, `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor` |
| `crates/capstudio-timeline` | 2 | Exact rational timeline state, `kurbo` Bézier + $O(1)$ spring keyframes, `time_remap` (speed ramps/optical-flow planning), adjacency/overlap guards, `< ±15 ms` A/V sync, and atomic grouped Undo/Redo engine |
| `crates/capstudio-collab` | 2 | Offline-first CRDT collaborative timeline core (`loro 1.21.1` `LoroTree` nested compound clips, binary delta sync, 500-edit convergence) |
| `crates/capstudio-interchange` | 2 | Pure-Rust SMPTE ST 12-1 Drop-Frame/NDF timecode and bidirectional OpenTimelineIO (`.otio`) + FCPXML 1.11 / DaVinci Resolve interchange |
| `crates/capstudio-storage` | 2 | Single SQLite WAL project store (`rusqlite`), schema migrations, and bounded recovery snapshots |
| `crates/capstudio-graph` | 2 | Incremental `petgraph` DAG evaluator and sandboxed `rhai` keyframe expression runtime |
| `crates/capstudio-container` | 2 | Zero-GPL 6-platform `hw_codec` (H.264/HEVC/AV1), streaming `shiguredo_mp4` mux/demux/probe, and atomic `checkpoint.json` chunked export resume |
| `crates/capstudio-audio` | 2 | Zero-GPL Audio DSP (`symphonia` decode/resample/waveforms, 2-pass `ebur128` mastering + true-peak limiter + sidechain ducking, `parametric_eq_deesser`, `neural_stem_separator` (`HTDemucs` MIT 4-stem), J/L-cut crossfades, Captiono SFX) |
| `crates/capstudio-ingest` | 2 | Pure-Rust Evidence Wall PDF (`hayro-syntax`), SSRF-safe Paste-a-Link OpenGraph, Oklab Brand-Kit + WCAG |
| `crates/capstudio-render` | 3 | 1:1 GPU Preview = Export render graph (`LayerSource::RgbaTexture`, BT.709 `YUV420p` WGSL & CPU parity oracle), `wgpu-types` `MemoryHints::MemoryUsage` (`ADR-008`) |
| `crates/capstudio-shaders` | 3 | `naga`-validated WGSL compute shaders (chroma key + despill + light-wrap, Oklab color match, `hsl_power_window`, 2.5D relight, 4 linear-light transitions, Adobe `.cube` 3D LUTs) |
| `crates/capstudio-vfx` | 3 | Blender-free 3D cutaway/roundfolk scene graph, `motion_tracker` (2D planar/point tracking), and pure-Rust L1 IRLS video stabilizer |
| `crates/capstudio-render-3d` | 3 | Parabolic `flyTo` 3D camera rig, CSG cutaway/stencil SDF clipping, Roundfolk/Stickman animation nodes |
| `crates/capstudio-text` | 3 | `fontique 0.14` Devanagari/RTL/COLR v1 catalog, `kurbo` SVG `trim_path`, 153-language CLDR + Emoji index |
| `crates/capstudio-packaging` | 3 | Bit-exact `.capstudio` archive packager and `ADR-005` Ultra-HD Emoji Pack verifier (`typed-path` Zip-Slip guard) |
| `crates/capstudio-templates` | 3 | 5 Pro Creator Templates and Captiono-style live sound-synced kinetic caption presets |
| `crates/capstudio-code2video` | 3 | Pure-Rust deterministic Code-to-Video scene compiler (springs, kinetic typography, charts, stickman, WGSL) |
| `crates/capstudio-ai-provider` | 4 | Live `ureq`/`rustls` OpenRouter (`:free`/BYOK) + loopback-only Local OpenAI-compatible provider + `LocalSecretRedactor` |
| `crates/capstudio-ai-offline` | 4 | Fail-closed SPDX AI firewall, `<128 MiB` sequential ONNX orchestrator, `earshot` neural VAD, Whisper STT, cosine AHC diarization, 1-Euro 9:16 Auto-Reframe, `strsim` teleprompter, `realtime_speech_voxtral`, `realtime_speech_captions` & `realtime_diarized_transcript` (`Voxtral Mini 4B Realtime` Apache-2.0 `< 200 ms` streaming ASR, live SRT/WebVTT captions & speaker-attributed FTS5 transcript indexing) |
| `crates/capstudio-plugin-wasm` | 4 | Zero-JIT 6-platform `wasmi 2.0.6` `.vskill` WASM plugin sandbox (SHA-256 verification, deterministic fuel traps, 64 MiB `ResourceLimiter`, deny-by-default host ABI) |
| `crates/capstudio-plugin-sdk` | 4 | Zero-dependency `#![no_std]` guest ABI SDK crate (`VskillDescriptor`, `CapabilityFlag`, `PluginStatus`, reference caption emphasis kernel) |
| `crates/capstudio-qa` | 4 | Automated perceptual visual regression (`ssimulacra2` + `image-compare` `rgba_hybrid_compare`), ITU-R BT.1359 A/V sync analyzer, deterministic CPU `bench_suite`, and `dhat` zero-leak heap CI gate |
| `crates/capstudio-cli` | 4 | Headless CLI (50+ subcommands including `info`, `providers`, `demo-tx`, `export-sample`, `probe`, `c2pa-sign`, `c2pa-verify`, `interchange-export`, `interchange-verify`, `bench`, `qa-audit`, and domain probes) with live binary E2E tests |
| `crates/capstudio-mcp` | 4 | Live loopback `127.0.0.1` HTTP/1.1 MCP (`2026-07-28`, 29 tools), RFC 6902 `json-patch` dry-run diff, Ed25519 `.vskill` verifier |
| `crates/capstudio-skills` | 4 | `.vskill` / `SKILL.md` / `Motion.md` loader, Zero-GPL allowlist, Ed25519 signature verifier, sandboxed registry |
| `crates/capstudio-diagnostics` | 4 | `ADR-004` zero-silent-telemetry opt-in redacted bug report builder and pre-filled GitHub Issue URL exporter |
| `crates/capstudio-trends` | 4 | Live `ureq`/`rustls` SSRF-safe RSS/Atom fetcher & parser, zero-duplicate topic queue, and deterministic hook/angle scorer |
| `crates/capstudio-autopilot` | 4 | 9-stage resumable autonomous creator pipeline with checkpoint resume, token budget, and approval gate |
| `crates/capstudio-notify` | 4 | Live `ureq`/`rustls` Telegram Bot API Approve/Reject adapter, Discord webhook embed builder, and redacted local alerts |
| `crates/capstudio-publish` | 4 | YT/IG/TikTok safe-zone masks, cross-post metadata validators, and local Retention CSV heatmap importer |
| `crates/capstudio-upload-youtube` | 4 | Official YouTube Data API v3 resumable uploader (`containsSyntheticMedia`, 256 KiB chunk resume) |
| `crates/capstudio-upload-social` | 4 | Official IG/FB Reels, TikTok (`is_aigc`), X, and LinkedIn adapters with mandatory human approval gate |
| `crates/capstudio-c2pa` | 4 | C2PA 2.4/2.5 `c2pa.hash.bmff.v3` ISO-BMFF hard-binding hasher, JUMBF embedder, Ed25519 signer/verifier |
| `crates/capstudio-bridge` | 4 | Compiled `cdylib`/`staticlib` C-ABI FFI router (`178/178` `capstudio_*` symbols spanning timeline, media/probe, preview/waveforms/async export, Pro NLE FX, broadcast QC, offline AI, CRDT, and perceptual rate control), Android `SurfaceProducerRegistry`, and 6-platform OS compliance guards |

## 6-Platform Flutter Application (`apps/capstudio_app`)

| Module | Responsibility |
|---|---|
| `lib/main.dart` & `lib/core/` | Thin Material 3 Liquid Glass shell (`package:material_ui/material_ui.dart`), `50 MiB` (`200` entries) `ImageCache` cap, 6 WCAG-AA palettes, 12-lang L10n/RTL, pure-Dart `dart:ffi` bridge, and FIPS 180-4 SHA-256 `AssetManifestHealer` (`229` Zero-GPL assets) |
| `lib/features/studio/` | Apple/macOS Liquid Glass `StudioHomeDashboard`, `ProStudioWorkspace` 3-pane NLE (resizable splitters, 5-platform safe-zone silhouettes, magnetic snap, keyboard shortcuts), and 4-tab `ProM7Inspector` |
| `lib/features/editor/` | `EditorStudioScreen` (`141/141` kinetic caption styles + live customizer), `WordPanelScreen` (word CRUD, quality score, Auto-SFX, AI emoji, YouTube chapters) |
| `lib/features/editor_panels/` | Multi-track B-Roll CRUD, offline/stock media picker, 12 transitions, 8 camera zooms, Hook Title safe-zone editor, and WGSL color/FX sliders |
| `lib/features/exporter/` | `ExportStudioScreen` (4K60, LUFS mastering & ducking, Auto-Reframe, `.srt`/`.vtt`/`.ass`, `.capstudio` bundle validator, Batch Export queue) |
| `lib/features/content_tools/` | 94 Viral Creator Content Tools with deterministic dry-run execution and 12-language RTL preview |
| `lib/features/studio_manager/` & `lib/features/plugins/` | Onboarding & asset recovery checklist, Downloadable Pack Manager, `.vskill` Ed25519 manager, timestamped collaboration comments, and `WasmPluginManagerScreen` (SHA-256, capability badges, fuel/RAM telemetry) |
| `lib/features/{timeline,code_studio,ai_studio,autopilot,diagnostics}/` | `120fps` `RepaintBoundary` timeline, Code-to-Video studio, OpenRouter/Ollama AI studio with dry-run diff & 1-click Undo, Autopilot dashboard, and `ADR-004` opt-in `BugReportPreviewDialog` |

## Developer Tooling (`tools/`) & Release Gates (`.github/`)

| Path | Responsibility |
|---|---|
| `tools/capstudio-arch-guard.py` | Enforces `<500 LOC`, `Apache-2.0` headers, crate layer isolation, zero hardcoded OS paths, zero stubs/fake tests, and living docs (`ADR-001`–`ADR-008`). |
| `tools/capstudio-verify.sh` | Unified verification runner (`--guard`, `--rust`, `--crate <path>`, `--flutter`, `--all`) with `BASH_ENV` isolation, automatic `capstudio-bridge` cdylib build, and temp build caching. |
| `tools/capstudio-commit.sh` | Lock-protected (`flock`), path-scoped Git commit wrapper for safe concurrent builds. |
| `tools/capstudio-backup.py` | Cross-platform repository backup utility creating professionally named Git bundles (`capstudio-backup-YYYYMMDD-HHMMSS.bundle`). |
| `tools/test_*.py` | Unit tests covering `capstudio-arch-guard.py` and `generate_gallery.py`, executed in CI via `python3 -m unittest discover -s tools -p "test_*.py" -v`. |
| `.github/workflows/` & `.github/release/` | 6-platform CI/CD (`ci.yml`, `qa-gates.yml`, `release-6-platforms.yml`), Android 16 KB / API 36, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, Web OPFS COOP/COEP. |
