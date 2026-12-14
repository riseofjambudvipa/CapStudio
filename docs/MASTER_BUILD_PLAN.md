# CapStudio — Engineering Roadmap & Subsystem Ownership

> Authoritative subsystem roadmap for CapStudio. Every engineering contribution MUST stay scoped to its target crate or feature module, follow Big-Tech domain naming (zero AI-meta names like `wave_`, `batch_`, `lane_`, `team_`, `schedule_`, `w_`), pass all build/QA/visual gates, and keep documentation synchronized.

## Non-Negotiable Engineering Standards
- **Active Monorepo:** `/home/spark/capstudio-monorepo` (Legacy archive `/home/spark/CapStudio-retired` is strictly read-only).
- **Official Name & License:** `CapStudio` under single `Apache-2.0` (`LICENSE` + `NOTICE` + `deny.toml`).
- **Latest-Only & Zero-Warning Policy:** `cargo clippy --workspace --all-targets -- -D warnings` and `flutter analyze --fatal-infos --fatal-warnings` MUST return 0 issues.
- **Real Verification (No Fake Green Tests):** Positive + negative invariant tests, live CLI/binary smoke checks, and Flutter visual/golden screenshot checks (`120x240` to `4K`).
- **Zero Silent Telemetry:** Opt-in user-reviewed redacted GitHub Issue diagnostic export only (ADR-004).

## Milestone 1 — Core Foundation (Completed)
- [x] `crates/capstudio-api` — `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor`.
- [x] `crates/capstudio-timeline` — Exact rational timeline engine + atomic grouped Undo/Redo transactions.
- [x] `crates/capstudio-ai-provider` — `OpenRouterProvider` (`:free` + BYOK), `LocalOpenAiCompatibleProvider`, `LocalSecretRedactor`.
- [x] `crates/capstudio-cli` — Headless CLI exercising live CommandBus and ProviderRegistry.
- [x] `apps/capstudio_app` — Flutter 3.50.3 6-platform UI shell (`package:material_ui`, `50 MiB` `ImageCache`, `120x240dp`–`4K` overflow verified).

## Milestone 2 — Storage, Media, GPU & Diagnostics (In Progress)
- [ ] `crates/capstudio-storage` — Single SQLite WAL project database, schema migrations, atomic save/load.
- [ ] `crates/capstudio-graph` — Incremental evaluation graph (`salsa` + `petgraph`) & sandboxed `rhai` (`compact_str`) expressions.
- [ ] `crates/capstudio-container` — Zero-GPL MP4/fMP4 (`shiguredo_mp4`) & crash-resilient chunked export resume.
- [ ] `crates/capstudio-audio` — Zero-GPL Audio DSP (`ebur128`, J/L-cut cosine crossfade, beat/plosive snap).
- [ ] `crates/capstudio-render` — 1:1 GPU Preview = Export compositor (`wgpu` + `vello` + `MemoryHints::MemoryUsage`).
- [ ] `crates/capstudio-shaders` — WGSL shader registry, chroma key + despill + light-wrap, Oklab color match, 2.5D relighting.
- [ ] `crates/capstudio-text` — System fonts (`fontique`/`parley`, Devanagari/RTL/COLR v1) + `kurbo` SVG stroke-draw.
- [ ] `crates/capstudio-ingest` — Pure-Rust Evidence Wall PDF (`hayro`), zero-Chromium link metadata, Oklab Brand-Kit + WCAG contrast.
- [ ] `crates/capstudio-ai-offline` — Quantized ONNX runtime adapters + `strsim` voice-synced teleprompter tracker.
- [ ] `crates/capstudio-mcp` — Hardened localhost MCP (`2026-07-28`), `json-patch` dry-run diff, `.vskill` Ed25519 verification.
- [ ] `crates/capstudio-diagnostics` — Opt-in redacted anonymous bug report builder & GitHub Issue pre-fill exporter.

## Milestone 3 — VFX, Publishing & 6-Platform Flutter Features
- [ ] `crates/capstudio-vfx` — Blender-free 3D cutaway/roundfolk scene nodes & pure-Rust L1 video stabilizer.
- [ ] `crates/capstudio-publish` — Platform safe-zone masks, cross-post validators, local Retention CSV heatmap.
- [ ] `crates/capstudio-bridge` — Typed Flutter↔Rust FFI bridge & OS platform adapters.
- [ ] `apps/capstudio_app/lib/features/timeline` — 120fps `RepaintBoundary` playhead & micro-screen timeline UI.
- [ ] `apps/capstudio_app/lib/features/ai_studio` — OpenRouter `:free`/BYOK setup, dry-run diff preview, 1-click Undo AI Turn.
- [ ] `apps/capstudio_app/lib/features/diagnostics` — Opt-in "Send Anonymous Bug Report to GitHub" preview dialog.
