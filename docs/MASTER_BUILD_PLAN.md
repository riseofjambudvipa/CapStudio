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

## Milestone 3 — VFX, Publishing & 6-Platform Flutter Features (Completed)
- [x] `crates/capstudio-vfx` — Blender-free 3D cutaway/roundfolk scene nodes & pure-Rust L1 video stabilizer.
- [x] `crates/capstudio-publish` — Platform safe-zone masks, cross-post validators, local Retention CSV heatmap.
- [x] `crates/capstudio-bridge` — Typed Flutter↔Rust FFI bridge & OS platform adapters.
- [x] `apps/capstudio_app/lib/features/timeline` — 120fps `RepaintBoundary` playhead, micro-screen timeline UI, and live sound-synced caption style preview gallery.
- [x] `apps/capstudio_app/lib/features/ai_studio` — OpenRouter `:free`/BYOK setup, dry-run diff preview, 1-click Undo AI Turn.
- [x] `apps/capstudio_app/lib/features/diagnostics` — Opt-in "Send Anonymous Bug Report to GitHub" preview dialog.

## Milestone 4 — Autonomous Creator Autopilot, Code-to-Video Skills & Multi-Platform Delivery (Completed)
- [x] `crates/capstudio-skills` — `.vskill` / `SKILL.md` / `Motion.md` runtime loader, Ed25519 signature verifier, and AI Code-to-Video generator bridge.
- [x] `crates/capstudio-code2video` — Pure-Rust deterministic Code-to-Video scene compiler (procedural motion, kinetic typography, animated charts, stickman/roundfolk, WGSL effects).
- [x] `crates/capstudio-trends` — Autonomous topic & trend discovery engine (RSS/Atom, web signals, hook/angle scorer, zero-duplicate topic queue).
- [x] `crates/capstudio-autopilot` — End-to-end autonomous pipeline: Topic -> Script -> Storyboard -> Code-to-Video -> Voice/Captions -> Render -> Thumbnail -> C2PA.
- [x] `crates/capstudio-notify` — User delivery & approval adapters (Telegram Bot API preview + approve/reject flow, Discord/Webhook, local desktop/mobile alerts).
- [x] `crates/capstudio-upload-youtube` — Official YouTube Data API v3 resumable uploader with `containsSyntheticMedia` compliance and thumbnail/caption upload.
- [x] `crates/capstudio-upload-social` — Official Instagram Reels, Facebook Reels, TikTok (`is_aigc`), X, and LinkedIn publishing adapters with platform validators.
- [x] `crates/capstudio-c2pa` — C2PA 2.4/2.5 `c2pa.hash.bmff.v3` content credentials signer & verifier.
- [x] `crates/capstudio-packaging` — Portable `.capstudio` archive packager & downloadable Ultra-HD Emoji Pack installer (`pack.json`, SHA-256 + `typed-path` Zip-Slip guard).
- [x] `apps/capstudio_app/lib/features/autopilot` — Autonomous Creator Dashboard (Topics, Autopilot queue, Telegram/Social connectors, 1-click approve/publish).
- [x] `apps/capstudio_app/lib/features/code_studio` — Live Code-to-Video editor & visual preview with instant scrub and AI code-edit undo.
- [x] `crates/capstudio-templates` — Data-driven Pro Creator Template Engine (Evidence Wall, Guided Explainer, Talking Head Canvas, Giant Words Behind Subject, Paste-a-Link Promo, and **Captiono-style live sound-synced kinetic caption presets** with per-char/per-word SFX).
- [x] `crates/capstudio-render-3d` — Blender-free 3D camera rig (`flyTo` parabolic zoom), CSG cutaway/stencil clipping, and roundfolk/stickman animation nodes.
- [x] `.github/workflows/` — 6-Platform CI/CD, Android 16 KB / API 36 compliance, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, and Web OPFS COOP/COEP release gates.

## Milestone 5 — Real Production Engine, Live FFI, Old CapStudio Feature Parity & Assets (In Progress)
- [x] `crates/capstudio-bridge` + `apps/capstudio_app` — Live compiled Rust↔Flutter C-ABI/`dart:ffi` bridge wiring Flutter screens directly to Rust `TimelineEngine`, `Storage`, `Diagnostics`, and `ProviderRegistry` (zero mock Dart-only state).
- [x] `crates/capstudio-render` + `crates/capstudio-container` — Real `wgpu` GPU compositor pass (with headless software fallback for CI) and real MP4/fMP4 video+audio mux/demux pipeline (`shiguredo_mp4` + Zero-GPL codec hooks) to open, scrub, and export real `.mp4` files.
- [ ] `crates/capstudio-ai-provider` + `crates/capstudio-mcp` + `crates/capstudio-trends` + `crates/capstudio-notify` — Real HTTP transport (`Apache-2.0`/`MIT` rustls) for live OpenRouter/Ollama inference, live RSS/Atom fetch, and live Telegram/YouTube/Social delivery with SSRF & redaction guards (`capstudio-mcp` live loopback HTTP/1.1 JSON-RPC 2.0 16-tool server completed and TCP E2E verified).
- [x] `crates/capstudio-ai-offline` — Real on-device Whisper STT WAV adapter, RMS/ZCR VAD silence removal, FFT speaker diarization, and `.srt`/`.vtt`/`.ass` subtitle importer/exporter (parity with legacy `whisper` & `srt_importer`).
- [ ] `apps/capstudio_app/assets/` — Zero-GPL (`Apache-2.0`/`MIT`/`OFL`/`CC0`) asset port & manifest healer: 153-language CLDR split emoji database, offline font catalog, 54 studio SFX files, studio styles, and custom stickers with SHA-256 verification.
- [x] `apps/capstudio_app/lib/features/editor/` — Full Editor Studio UI: live preview canvas, `CaptionOverlay`, `EmojiMotionAnimator`, word CRUD + Auto-SFX bar, and adaptive `120x240`–`4K` zero-overflow layout.
- [x] `apps/capstudio_app/lib/features/editor/caption_styles/` — 120 Kinetic Caption Styles registry across 10 creator categories, searchable gallery, and Style Customizer.
- [x] `apps/capstudio_app/lib/features/editor/word_panel/` — Word-level CRUD caption editor, transcription quality cards, Auto-Fill Sounds bar, AI Custom Emoji dialog, and multilingual YouTube Chapter Generator.
- [x] `apps/capstudio_app/lib/features/editor_panels/` — Multi-track B-Roll panel, Stock Media picker, Transitions (12) & Camera Zoom (8) galleries, Hook Title panel, and WGSL/Color Effects panel.
- [x] `apps/capstudio_app/lib/features/exporter/` — Full-window Export Project Studio with Audio Mastering/Ducking card, Auto-Reframe (`16:9`/`9:16`/`1:1`/`4:5`), Subtitle export (`.srt`/`.vtt`/`.ass` + burn-in), `.capstudio` bundle import/export, and Batch Export queue sheet.
- [x] `apps/capstudio_app/lib/features/dashboard/` + `tools/` — 16-tool Viral Creator Content Tools catalog & interactive deterministic runner (`content_tools_catalog.dart`, `content_tools_screen.dart`).
- [x] `apps/capstudio_app/lib/l10n/` — 12-language UI localization (`en`, `ar`, `de`, `es`, `fr`, `hi`, `ja`, `ko`, `pt`, `ru`, `tr`, `zh`) with 100% key parity, Arabic RTL detection, and 6 WCAG-AA curated theme palettes.
- [x] `apps/capstudio_app/lib/features/studio_manager/` — Onboarding & asset recovery checklist, downloadable Emoji (5 UHD `emoji-pack-v1.0`) / Whisper / SFX Pack Manager with SHA-256 verification, `.vskill` plugin manager UI with Ed25519 + capability gates, and timestamped project collaboration comments.
- [ ] `windows/` + `macos/` + `linux/` + `android/` + `ios/` + `web/` — 6-platform native runners & store readiness (Android MediaStore Scoped Storage, Apple PhotoKit + `PrivacyInfo.xcprivacy`, Web COOP/COEP WASM, Windows MSIX/InnoSetup, Linux `.deb`/AppImage, macOS DMG).
