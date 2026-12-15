# CapStudio Modules Registry

## Rust Workspace Crates (`29/29` Wired)

| Crate | Layer | Responsibility |
|---|---|---|
| `crates/capstudio-api` | 1 | Pure typed contracts, `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor` |
| `crates/capstudio-timeline` | 2 | Exact rational timeline state, adjacency/overlap guards, `< ±15 ms` A/V sync, and atomic grouped Undo/Redo engine |
| `crates/capstudio-storage` | 2 | Single SQLite WAL project store (`rusqlite`), schema migrations, and bounded recovery snapshots |
| `crates/capstudio-graph` | 2 | Incremental `petgraph` DAG evaluator and sandboxed `rhai` keyframe expression runtime |
| `crates/capstudio-container` | 2 | Zero-GPL MP4/fMP4 (`shiguredo_mp4`) and crash-resilient atomic `checkpoint.json` chunked export resume |
| `crates/capstudio-audio` | 2 | Zero-GPL Audio DSP (`ebur128`, J/L-cut cosine crossfades, beat snap, Captiono-style caption SFX) |
| `crates/capstudio-ingest` | 2 | Pure-Rust Evidence Wall PDF (`hayro-syntax`), SSRF-safe Paste-a-Link OpenGraph, Oklab Brand-Kit + WCAG |
| `crates/capstudio-render` | 3 | 1:1 GPU Preview = Export render graph, `wgpu-types` `MemoryHints::MemoryUsage`, CPU parity oracle (`ADR-008`) |
| `crates/capstudio-shaders` | 3 | `naga`-validated WGSL compute shaders (chroma key + despill + light-wrap, Oklab color match, 2.5D relight) |
| `crates/capstudio-vfx` | 3 | Blender-free 3D cutaway/roundfolk scene graph and pure-Rust L1 IRLS video stabilizer |
| `crates/capstudio-render-3d` | 3 | Parabolic `flyTo` 3D camera rig, CSG cutaway/stencil SDF clipping, Roundfolk/Stickman animation nodes |
| `crates/capstudio-text` | 3 | `fontique 0.14` Devanagari/RTL/COLR v1 catalog, `kurbo` SVG `trim_path`, 153-language CLDR + Emoji index |
| `crates/capstudio-packaging` | 3 | Bit-exact `.capstudio` archive packager and `ADR-005` Ultra-HD Emoji Pack verifier (`typed-path` Zip-Slip guard) |
| `crates/capstudio-templates` | 3 | 5 Pro Creator Templates and Captiono-style live sound-synced kinetic caption presets |
| `crates/capstudio-code2video` | 3 | Pure-Rust deterministic Code-to-Video scene compiler (springs, kinetic typography, charts, stickman, WGSL) |
| `crates/capstudio-ai-provider` | 4 | OpenRouter (`:free`/BYOK) + loopback-only Local OpenAI-compatible provider + `LocalSecretRedactor` |
| `crates/capstudio-ai-offline` | 4 | RAM-bounded quantized ONNX session manager, `strsim` voice teleprompter, `ADR-005` emoji matcher, `ADR-006`/`ADR-007` offline media specs |
| `crates/capstudio-cli` | 4 | Headless CLI (`info`, `demo-tx`, `providers`) with live binary E2E smoke tests |
| `crates/capstudio-mcp` | 4 | Hardened localhost MCP (`2026-07-28`), RFC 6902 `json-patch` dry-run diff, Ed25519 `.vskill` verifier |
| `crates/capstudio-skills` | 4 | `.vskill` / `SKILL.md` / `Motion.md` loader, Zero-GPL allowlist, Ed25519 signature verifier, sandboxed registry |
| `crates/capstudio-diagnostics` | 4 | `ADR-004` zero-silent-telemetry opt-in redacted bug report builder and pre-filled GitHub Issue URL exporter |
| `crates/capstudio-trends` | 4 | SSRF-safe RSS/Atom parser, zero-duplicate topic queue, and deterministic hook/angle scorer |
| `crates/capstudio-autopilot` | 4 | 9-stage resumable autonomous creator pipeline with checkpoint resume, token budget, and approval gate |
| `crates/capstudio-notify` | 4 | Telegram Bot API Approve/Reject adapter, Discord webhook embed builder, and redacted local alerts |
| `crates/capstudio-publish` | 4 | YT/IG/TikTok safe-zone masks, cross-post metadata validators, and local Retention CSV heatmap importer |
| `crates/capstudio-upload-youtube` | 4 | Official YouTube Data API v3 resumable uploader (`containsSyntheticMedia`, 256 KiB chunk resume) |
| `crates/capstudio-upload-social` | 4 | Official IG/FB Reels, TikTok (`is_aigc`), X, and LinkedIn adapters with mandatory human approval gate |
| `crates/capstudio-c2pa` | 4 | C2PA 2.4/2.5 `c2pa.hash.bmff.v3` ISO-BMFF hard-binding hasher, JUMBF embedder, Ed25519 signer/verifier |
| `crates/capstudio-bridge` | 4 | Typed Flutter↔Rust FFI router, Android `SurfaceProducerRegistry`, and 6-platform OS compliance guards |

## 6-Platform Flutter Application (`apps/capstudio_app`)

| Module | Responsibility |
|---|---|
| `lib/main.dart` | Thin Material 3 shell (`package:material_ui/material_ui.dart`), `50 MiB` (`200` entries) `ImageCache` cap, clamped text scaling |
| `lib/features/timeline/` | `120fps` `RepaintBoundary` playhead painter, micro-to-4K timeline UI, live Captiono caption SFX gallery |
| `lib/features/code_studio/` | Live Code-to-Video editor & `RepaintBoundary` preview with instant scrub and 1-click AI Undo/Redo |
| `lib/features/ai_studio/` | OpenRouter (`:free`/BYOK) + loopback Ollama setup, dry-run diff preview card, 1-click Undo AI Turn |
| `lib/features/autopilot/` | Autonomous Creator Dashboard (topic queue, Telegram/YouTube/IG/FB connectors, 1-click Approve/Publish) |
| `lib/features/diagnostics/` | `ADR-004` opt-in "Send Anonymous Bug Report to GitHub" redacted preview dialog + local Markdown export |

## Developer Tooling (`tools/`) & Release Gates (`.github/`)

| Path | Responsibility |
|---|---|
| `tools/capstudio-arch-guard.py` | Enforces `<500 LOC`, `Apache-2.0` headers, crate layer isolation, zero hardcoded OS paths, zero stubs/fake tests, and living docs (`ADR-001`–`ADR-008`). |
| `tools/capstudio-verify.sh` | Unified verification runner (`--guard`, `--rust`, `--crate <path>`, `--flutter`, `--all`) with `BASH_ENV` isolation and temp build caching. |
| `tools/capstudio-commit.sh` | Lock-protected (`flock`), path-scoped Git commit wrapper for safe concurrent builds. |
| `tools/capstudio-backup.py` | Cross-platform repository backup utility creating professionally named Git bundles (`capstudio-backup-YYYYMMDD-HHMMSS.bundle`). |
| `.github/workflows/` & `.github/release/` | 6-platform CI/CD (`ci.yml`, `release-6-platforms.yml`), Android 16 KB / API 36, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, Web OPFS COOP/COEP. |
