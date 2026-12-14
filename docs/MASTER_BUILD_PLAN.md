# CapStudio — Master Build Plan & 22-Lane Autonomous Schedule Matrix

> Single source of truth for CapStudio's autonomous build fleet. Every scheduled agent MUST read this file before writing code, work ONLY inside its assigned crate/directory, pass all gates (`cargo test`, `cargo clippy -- -D warnings`, `flutter analyze --fatal-infos --fatal-warnings`, `flutter test`, `python3 tools/capstudio-arch-guard.py`), and update its status below.

## Locked Non-Negotiable Rules
- **Monorepo Path:** `/home/spark/capstudio-monorepo` (NEVER edit `$HOME/CapStudio`).
- **Official Name:** `CapStudio` only (NEVER write `v2`).
- **License:** Single `Apache-2.0` (`LICENSE` + `NOTICE` + `deny.toml` Zero-GPL firewall).
- **Latest-Only Dependency Policy:** Zero outdated/deprecated packages; `flutter analyze --fatal-infos --fatal-warnings` and `cargo clippy --workspace --all-targets -- -D warnings` MUST return 0 issues.
- **File Limits:** `<500 LOC`/file, mandatory 15-20 line SPDX header, zero stubs (`todo!`, `unimplemented!`, `UnimplementedError`).

## Phase 1 — Core Foundation (Day 1 — LIVE)
- [x] **Lane 01 — Foundation & Contracts (`crates/capstudio-api`)**: `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `Redactor`.
- [x] **Lane 02 — Timeline & Atomic Undo/Redo (`crates/capstudio-timeline`)**: Exact rational clip/track math, grouped 1-click AI-turn Undo/Redo transactions, invariants.
- [x] **Lane 03 — AI Provider & Privacy (`crates/capstudio-ai-provider`)**: `OpenRouterProvider` (`:free` models + BYOK), `LocalOpenAiCompatibleProvider`, `LocalSecretRedactor`.
- [x] **Lane 04 — CLI Automation (`crates/capstudio-cli`)**: Headless CLI exercising `capstudio-api`, `capstudio-timeline`, and `capstudio-ai-provider`.
- [x] **Lane 05 — Flutter 6-Platform Shell (`apps/capstudio_app`)**: Flutter 3.50.3 zero-warning app, `50 MiB` `ImageCache` cap, `120x240dp`–`4K` overflow-tested shell.

## Phase 2 — Engine, Storage, GPU & Media (Autonomous Lanes 06–15)
- [ ] **Lane 06 — SQLite WAL Persistence (`crates/capstudio-storage`)**: Single SQLite WAL project DB, migrations, atomic crash-safe checkpoint save/load.
- [ ] **Lane 07 — Incremental Graph & Expressions (`crates/capstudio-graph`)**: `salsa` incremental evaluation graph + `petgraph` DAG + sandboxed `rhai` (`compact_str`) keyframe expressions.
- [ ] **Lane 08 — Zero-GPL Containers & fMP4 Resume (`crates/capstudio-container`)**: `shiguredo_mp4` + `oximedia-container` closed-GOP chunked fMP4 checkpoint resume (87%->100%).
- [ ] **Lane 09 — Audio DSP & Loudness (`crates/capstudio-audio`)**: `symphonia` + `rubato` + `ebur128` + `rustfft` + J/L-cut cosine crossfade + beat/plosive snap.
- [ ] **Lane 10 — GPU Compositor Core (`crates/capstudio-render`)**: `wgpu` + `vello` + `wesl` 1:1 Preview = Export frame graph + `MemoryHints::MemoryUsage`.
- [ ] **Lane 11 — WGSL Shaders & Transitions (`crates/capstudio-shaders`)**: Single-pass chroma key + despill + light-wrap, Oklab MKL color match, `gl-transitions` WGSL registry, 2.5D relighting.
- [ ] **Lane 12 — Text, Fonts & SVG Motion (`crates/capstudio-text`)**: `fontique` + `parley` + `harfrust` + `skrifa` (Devanagari/RTL/COLR v1 emoji) + `kurbo` arclength `trim_path`.
- [ ] **Lane 13 — Document & Brand Ingest (`crates/capstudio-ingest`)**: `hayro` pure-Rust Evidence Wall PDF rasterizer, Paste-a-Link zero-Chromium extractor, `quantette` Oklab Brand-Kit + WCAG contrast.
- [ ] **Lane 14 — Offline AI & Teleprompter (`crates/capstudio-ai-offline`)**: `ort` session manager, VAD/ASR/TTS/Matting trait adapters, `strsim` voice-synced teleprompter cursor lock.
- [ ] **Lane 15 — Localhost MCP & Skills Sandbox (`crates/capstudio-mcp`)**: `rmcp` stateless `POST`-only MCP server (`Host`/`Origin`/Bearer/UDS `0600` hardening), `json-patch` dry-run diff preview, `.vskill` Ed25519 verification.

## Phase 3 — Creator Workflows, Publishing & Flutter Features (Autonomous Lanes 16–20)
- [ ] **Lane 16 — Blender-Free 3D & Stabilization (`crates/capstudio-vfx`)**: Pure-Rust L1 stabilizer (`tpt-cv` + `clarabel`), 3D cutaway/roundfolk scene nodes.
- [ ] **Lane 17 — Publishing & Retention Analytics (`crates/capstudio-publish`)**: Platform safe-zone overlays (YT/IG/TikTok), cross-post metadata validators, local Retention CSV heatmap importer.
- [ ] **Lane 18 — Flutter Timeline & 120fps Playhead (`apps/capstudio_app/lib/features/timeline`)**: `signals_flutter` + `CustomPainter` `RepaintBoundary` 120fps playhead, responsive micro-UI controls.
- [ ] **Lane 19 — Flutter AI Assistant & OpenRouter UI (`apps/capstudio_app/lib/features/ai_studio`)**: BYOK/OpenRouter `:free` setup UI, dry-run diff preview card, 1-click Undo AI Turn.
- [ ] **Lane 20 — Flutter Bridge & Desktop/Mobile Adapters (`crates/capstudio-bridge`)**: `flutter_rust_bridge` typed bindings, Android `SurfaceProducer` lifecycle, desktop windowing.

## Phase 4 — Continuous Governance, QA & Packaging (Always-On Lanes 21–22)
- [x] **Lane 21 — Master Build Supervisor (Hourly)**: Reviews all lane progress, integrates workspace members cleanly, resolves blockers, updates `MASTER_BUILD_PLAN.md` & `CHANGELOG.md`.
- [x] **Lane 22 — Independent QA, License & Freshness Auditor (Hourly)**: Runs `cargo test`, `cargo clippy -- -D warnings`, `flutter analyze --fatal-infos --fatal-warnings`, `flutter test`, `flutter pub outdated`, `tools/capstudio-arch-guard.py`, and verifies Zero-GPL + A-to-Z doc parity.
