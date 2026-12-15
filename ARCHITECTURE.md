# CapStudio Architecture

## 5-Layer Strictly Isolated System Architecture

1. **Layer 1 — Pure Contracts (`crates/capstudio-api`)**
   - Zero OS, UI, GPU, SQLite, or network imports.
   - Defines `RationalTime` (exact NTSC `60000/1001`, `30000/1001`, `24000/1001`, and integer rational ticks with zero multi-hour drift), `TrackId`/`ClipId`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor`, and versioned error/schema types.
2. **Layer 2 — Deterministic Core Engines & Media Persistence**
   - `capstudio-timeline`: Single source of truth for timeline state, exact adjacency vs. 1-tick overlap invariants, atomic grouped Undo/Redo transactions with history-branch redo invalidation (100-step verified), and `< ±15 ms` A/V sync alignment (`59.94`/`29.97`/`23.976 fps` vs. `44.1`/`48 kHz`).
   - `capstudio-storage`: Single SQLite WAL project store (`rusqlite`), transactional schema migrations, and bounded crash-recovery snapshots.
   - `capstudio-graph`: Incremental `petgraph` DAG evaluation graph with dirty-bit propagation and sandboxed `rhai` keyframe expressions.
   - `capstudio-container`: Zero-GPL MP4/fMP4 (`shiguredo_mp4`) real AV1+Opus muxer/demuxer/time-scrubber (`mp4_pipeline`) and crash-resilient atomic `checkpoint.json` chunked export resume.
   - `capstudio-audio`: Zero-GPL Audio DSP (`ebur128` loudness, J/L-cut equal-power cosine crossfades, beat/zero-crossing snap, and Captiono-style humanized sound-synced caption SFX triggers).
   - `capstudio-ingest`: Pure-Rust Evidence Wall PDF inspector (`hayro-syntax`), zero-Chromium Paste-a-Link OpenGraph extractor with SSRF guard, and Oklab Brand-Kit + WCAG 2.x contrast guard.
3. **Layer 3 — GPU Compositor, 3D, Text/Emoji, Templates & Packaging (`wgpu` + WGSL + `vello`)**
   - `capstudio-render`: True 1:1 GPU Preview = Export compositor contract (`compositor` headless GPU/software pass & BT.709 `YUV420p` converter) with `wgpu-types` `MemoryHints::MemoryUsage` VRAM budgeting, deterministic CPU reference oracle, and `ADR-008` Vello Sparse Strips (`vello_cpu`/`vello_gpu`/`glifo`) compute-free parity proposal.
   - `capstudio-shaders`: `naga`-validated WGSL compute shader registry (chroma key + despill + light-wrap, Oklab MKL color match, and 2.5D virtual relighting).
   - `capstudio-vfx` & `capstudio-render-3d`: Blender-free 3D scene graph, parabolic `flyTo` camera rig, pure-Rust CSG cutaway/stencil SDF clipping, Roundfolk/Stickman 3D animation nodes, and L1 IRLS video stabilizer.
   - `capstudio-text` & `capstudio-packaging`: System font shaping (`fontique 0.14`), Devanagari/RTL/COLR v1 fallbacks, `kurbo` arclength SVG stroke-draw, 153-language offline Unicode CLDR + downloadable Ultra-HD Emoji Pack installer (`pack.json`, SHA-256 + `typed-path` Zip-Slip guard, `ADR-005`), and bit-exact deterministic `.capstudio` archives.
   - `capstudio-templates` & `capstudio-code2video`: 5 data-driven Pro Creator Templates (Evidence Wall, Guided Explainer, Talking Head Canvas, Giant Words Behind Subject, Paste-a-Link Promo) and pure-Rust deterministic Code-to-Video scene compiler.
4. **Layer 4 — AI, Privacy, Diagnostics, Publishing & Autonomous Creator Autopilot**
   - `capstudio-ai-provider`: `LlmProvider` registry supporting **OpenRouter (`:free` & BYOK)** and loopback-only local Ollama/`llama.cpp` endpoints over live `ureq` (`rustls` + `webpki-roots`) HTTP/HTTPS transport (`http_client`) with zero-redirect SSRF guard, non-loopback HTTPS enforcement, bounded response caps, and mandatory `LocalSecretRedactor`.
   - `capstudio-ai-offline`: RAM-bounded quantized ONNX session manager (SHA-256 + Zero-GPL guard), `strsim` voice-synced teleprompter tracker, `ADR-005` semantic multilingual emoji matcher, `ADR-006` permissive offline media baseline, and `ADR-007` MIT Kandinsky 6.0 synchronized audio-video / 2-step super-resolution proposal.
   - `capstudio-cli`, `capstudio-mcp`, `capstudio-skills`, `capstudio-diagnostics`: Headless CLI parity (`info`, `demo-tx`, `providers`), live loopback `127.0.0.1` HTTP/1.1 `POST`-only MCP (`2026-07-28`, 16 studio tools) with RFC 6902 dry-run diff, Ed25519 `.vskill`/`SKILL.md`/`Motion.md` verifier, and `ADR-004` opt-in redacted GitHub Issue exporter.
   - `capstudio-trends`, `capstudio-autopilot`, `capstudio-notify`, `capstudio-publish`, `capstudio-upload-youtube`, `capstudio-upload-social`, `capstudio-c2pa`: Live `ureq` (`rustls`) RSS/Atom trend fetcher (`http_fetch`) & trend queue, 9-stage resumable autonomous pipeline with human approval gate, live `ureq` (`rustls`) SSRF-guarded & secret-redacted Telegram/Discord/local alerts (`http_delivery`), safe-zone & retention CSV analytics, official YouTube Data API v3 (`containsSyntheticMedia`) + 5-platform social uploaders, and C2PA 2.4/2.5 `c2pa.hash.bmff.v3` Ed25519 Content Credentials.
   - `capstudio-bridge`: Compiled `cdylib`/`staticlib` C-ABI FFI router (`capstudio_*` symbols bound via `dart:ffi`), Android `SurfaceProducerRegistry` lifecycle guard, and 6-platform OS compliance checks.
5. **Layer 5 — Thin 6-Platform UI (`apps/capstudio_app` — Flutter 3.50.3 / Dart 3.14+)**
   - Uses `package:material_ui/material_ui.dart` (`1.14.0`) with zero timeline business math in Dart.
   - Apple/macOS Liquid Glass studio shell (`StudioHomeDashboard`, `ProStudioWorkspace` 3-pane NLE + 4-track timeline) unifying `EditorStudioScreen` (120 kinetic caption styles), `WordPanelScreen` (word CRUD, quality score, Auto-SFX, AI emoji, chapters), `EditorPanelsScreen` (B-Roll, stock, 12 transitions, 8 zooms, Hook Title, WGSL FX), `ExportStudioScreen` (4K60, LUFS mastering, Auto-Reframe, batch), `ContentToolsScreen` (16 AI tools, 12-lang L10n/RTL), `StudioManagerScreen` (packs, `.vskill`, comments), `TimelineStudioScreen`, `CodeStudioScreen`, `AiStudioScreen`, `AutopilotDashboardScreen`, and `BugReportPreviewDialog` (`ADR-004`).
   - Offline Zero-GPL asset suite (`227` bundled assets: `153`-language CLDR split emoji `.json.gz`, `54` studio SFX, `8` custom stickers, `2` shadow catalogs, `260`-font SIL OFL 1.1 catalog + `5` bundled core fonts) verified by pure-Dart FIPS 180-4 SHA-256 `AssetManifestHealer` and `CldrEmojiRepository`.
   - Enforces `50 MiB` (`200` entries) `ImageCache` ceiling before `runApp()`, `PopScope` predictive back, `MediaQuery.withClampedTextScaling(0.85..1.35)`, and `120x240dp`–`3840x2160dp` zero-`RenderFlex`-overflow matrix QA.

## Cross-Platform & Governance Invariants
- **Data Flow:** `UI / CLI / MCP / AI Agent` -> `Typed TimelineCommand` -> `CommandBus::execute()` -> `Atomic Transaction Group` -> `Immutable State Snapshot` -> `GPU Frame Evaluator (project, RationalTime) -> (Frame, Audio)`.
- **6-Platform CI/CD & Store Compliance (`.github/workflows/` & `.github/release/`):** Automated Rust/Flutter/Zero-GPL CI plus Android 16 KB / API 36, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, and Web OPFS COOP/COEP release gates.
- **OS Portability:** Zero hardcoded OS user paths in production source code (Linux, Windows, macOS, Android, iOS, Web); enforced mechanically by `tools/capstudio-arch-guard.py`.
- **Single License & Zero-GPL:** `Apache-2.0` (`LICENSE`, `NOTICE`, `deny.toml`, `ADR-001`, 100% `SPDX-License-Identifier: Apache-2.0` across all source files).
- **ADRs:** `docs/adr/ADR-001` through `ADR-008`.
