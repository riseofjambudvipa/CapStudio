# CapStudio — Engineering Roadmap & Subsystem Ownership

> Authoritative subsystem roadmap for CapStudio. Every engineering contribution MUST stay scoped to its target crate or feature module, follow Big-Tech domain naming (zero AI-meta names like `wave_`, `batch_`, `lane_`, `team_`, `schedule_`, `w_`), enforce zero hardcoded OS paths (Linux/Windows/macOS portability), keep versions frozen unless explicitly bumped, pass all build/QA/visual gates, and keep documentation synchronized.

## Non-Negotiable Engineering Standards
- **Active Monorepo:** Current repository root (resolved dynamically; legacy archive is strictly read-only).
- **Official Name & License:** `CapStudio` under single `Apache-2.0` (`LICENSE` + `NOTICE` + `deny.toml`).
- **Latest-Only & Zero-Warning Policy:** `cargo clippy --workspace --all-targets -- -D warnings` and `flutter analyze --fatal-infos --fatal-warnings` MUST return 0 issues.
- **Real Verification (No Fake Green Tests):** Positive + negative invariant tests, live CLI/binary smoke checks, and Flutter visual/golden screenshot checks (`120x240` to `4K`).
- **Zero Silent Telemetry:** Opt-in user-reviewed redacted GitHub Issue diagnostic export only (`ADR-004`).

## Milestone 1 — Core Foundation (Completed)
- [x] `crates/capstudio-api` — `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor`.
- [x] `crates/capstudio-timeline` — Exact rational timeline engine + atomic grouped Undo/Redo transactions.
- [x] `crates/capstudio-ai-provider` — `OpenRouterProvider` (`:free` + BYOK), `LocalOpenAiCompatibleProvider` (loopback fail-safe), `LocalSecretRedactor`.
- [x] `crates/capstudio-cli` — Headless CLI exercising live CommandBus and ProviderRegistry.
- [x] `apps/capstudio_app` — Flutter 3.50.3 6-platform UI shell (`package:material_ui`, `50 MiB` `ImageCache`, `120x240dp`–`4K` overflow verified).

## Milestone 2 — Storage, Media, GPU & Diagnostics (Completed)
- [x] `crates/capstudio-storage` — Single SQLite WAL project database, schema migrations, atomic save/load.
- [x] `crates/capstudio-graph` — Incremental evaluation graph (`petgraph`) & sandboxed `rhai` (`compact_str`) expressions.
- [x] `crates/capstudio-container` — Zero-GPL MP4/fMP4 (`shiguredo_mp4`) & crash-resilient chunked export resume.
- [x] `crates/capstudio-audio` — Zero-GPL Audio DSP (`ebur128`, J/L-cut cosine crossfade, beat/plosive snap, and **Captiono-style sound-synced caption SFX**: per-character/per-word humanized typewriter/mechanical-keystroke/pop/whoosh triggers with round-robin pitch/gain micro-variation and voice auto-ducking).
- [x] `crates/capstudio-render` — 1:1 GPU Preview = Export compositor (`wgpu` + `vello` + `MemoryHints::MemoryUsage`).
- [x] `crates/capstudio-shaders` — WGSL shader registry, chroma key + despill + light-wrap, Oklab color match, 2.5D relighting.
- [x] `crates/capstudio-text` — System fonts (`fontique`/`parley`, Devanagari/RTL/COLR v1), `kurbo` SVG stroke-draw, 153-language offline Unicode CLDR + custom Ultra-HD Emoji Pack index (`ADR-005`).
- [x] `crates/capstudio-ingest` — Pure-Rust Evidence Wall PDF (`hayro`), zero-Chromium link metadata, Oklab Brand-Kit + WCAG contrast.
- [x] `crates/capstudio-ai-offline` — Quantized ONNX runtime adapters (ASR/TTS/matting + multilingual semantic emoji fallback per `ADR-005`) & `strsim` voice-synced teleprompter tracker.
- [x] `crates/capstudio-mcp` — Hardened localhost MCP (`2026-07-28`), `json-patch` dry-run diff, `.vskill` Ed25519 verification.
- [x] `crates/capstudio-diagnostics` — Opt-in redacted anonymous bug report builder & pre-filled GitHub Issue URL exporter (`ADR-004`).

## Milestone 3 — VFX, Publishing & 6-Platform Flutter Features (In Progress)
- [x] `crates/capstudio-vfx` — Blender-free 3D cutaway/roundfolk scene nodes & pure-Rust L1 video stabilizer.
- [x] `crates/capstudio-publish` — Platform safe-zone masks, cross-post validators, local Retention CSV heatmap.
- [x] `crates/capstudio-bridge` — Typed Flutter↔Rust FFI bridge & OS platform adapters.
- [ ] `apps/capstudio_app/lib/features/timeline` — 120fps `RepaintBoundary` playhead, micro-screen timeline UI, and live sound-synced caption style preview gallery.
- [ ] `apps/capstudio_app/lib/features/ai_studio` — OpenRouter `:free`/BYOK setup, dry-run diff preview, 1-click Undo AI Turn.
- [ ] `apps/capstudio_app/lib/features/diagnostics` — Opt-in "Send Anonymous Bug Report to GitHub" preview dialog.

## Milestone 4 — Autonomous Creator Autopilot, Code-to-Video Skills & Multi-Platform Delivery (In Progress)
- [x] `crates/capstudio-skills` — `.vskill` / `SKILL.md` / `Motion.md` runtime loader, Ed25519 signature verifier, and AI Code-to-Video generator bridge.
- [x] `crates/capstudio-code2video` — Pure-Rust deterministic Code-to-Video scene compiler (procedural motion, kinetic typography, animated charts, stickman/roundfolk, WGSL effects).
- [x] `crates/capstudio-trends` — Autonomous topic & trend discovery engine (RSS/Atom, web signals, hook/angle scorer, zero-duplicate topic queue).
- [x] `crates/capstudio-autopilot` — End-to-end autonomous pipeline: Topic -> Script -> Storyboard -> Code-to-Video -> Voice/Captions -> Render -> Thumbnail -> C2PA.
- [x] `crates/capstudio-notify` — User delivery & approval adapters (Telegram Bot API preview + approve/reject flow, Discord/Webhook, local desktop/mobile alerts).
- [x] `crates/capstudio-upload-youtube` — Official YouTube Data API v3 resumable uploader with `containsSyntheticMedia` compliance and thumbnail/caption upload.
- [x] `crates/capstudio-upload-social` — Official Instagram Reels, Facebook Reels, TikTok (`is_aigc`), X, and LinkedIn publishing adapters with platform validators.
- [x] `crates/capstudio-c2pa` — C2PA 2.4/2.5 `c2pa.hash.bmff.v3` content credentials signer & verifier.
- [ ] `crates/capstudio-packaging` — Portable `.capstudio` archive packager & downloadable Ultra-HD Emoji Pack installer (`pack.json`, SHA-256 + `typed-path` Zip-Slip guard).
- [ ] `apps/capstudio_app/lib/features/autopilot` — Autonomous Creator Dashboard (Topics, Autopilot queue, Telegram/Social connectors, 1-click approve/publish).
- [ ] `apps/capstudio_app/lib/features/code_studio` — Live Code-to-Video editor & visual preview with instant scrub and AI code-edit undo.
- [ ] `crates/capstudio-templates` — Data-driven Pro Creator Template Engine (Evidence Wall, Guided Explainer, Talking Head Canvas, Giant Words Behind Subject, Paste-a-Link Promo, and **Captiono-style live sound-synced kinetic caption presets** with per-char/per-word SFX).
- [ ] `crates/capstudio-render-3d` — Blender-free 3D camera rig (`flyTo` parabolic zoom), CSG cutaway/stencil clipping, and roundfolk/stickman animation nodes.
- [ ] `.github/workflows/` — 6-Platform CI/CD, Android 16 KB / API 36 compliance, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, and Web OPFS COOP/COEP release gates.
