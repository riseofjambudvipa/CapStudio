# Changelog

## [0.1.0] - 2026-12-14
### Added
- Clean-slate `Apache-2.0` CapStudio monorepo foundation (`LICENSE`, `NOTICE`, `deny.toml`, `tools/capstudio-arch-guard.py`).
- Living architecture & governance docs (`README.md`, `ARCHITECTURE.md`, `MASTER_BUILD_PLAN.md`, `DEFECT_PREVENTION.md`, `SECURITY.md`, `CONTRIBUTING.md`, `ADR-001` through `ADR-006`).
- `ADR-004`: Opt-in anonymous redacted GitHub bug reports and real E2E/visual QA standards (zero silent telemetry).
- `ADR-005`: Downloadable Ultra-HD Emoji Pack system (`pack.json`, SHA-256 + Zip-Slip protection, dual-resolution preview/export) and 3-tier multilingual CLDR + local ONNX + optional cloud Magic-Emoji pipeline.
- `ADR-006`: Permissive `Apache-2.0`/`MIT` offline TTS (Phonon 31M, Qwen3-TTS, Chatterbox), Wan 2.2 local video, and `wgpu` v30 / `ort` v2 baseline.
- `capstudio-api`: Exact `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, and `SecretRedactor` contracts.
- `capstudio-timeline`: Exact rational timeline engine with overlap invariants and atomic grouped Undo/Redo transactions.
- `capstudio-ai-provider`: `OpenRouterProvider` (`:free` + BYOK), `LocalOpenAiCompatibleProvider` (loopback fail-safe), and hardened cross-platform `LocalSecretRedactor`.
- `capstudio-storage`: Crash-safe single SQLite WAL project store (`rusqlite 0.44`), transactional schema migrations, and bounded recovery snapshots.
- `capstudio-graph`: Incremental `petgraph` DAG evaluation graph with dirty-bit propagation and sandboxed `rhai 1.27` keyframe expression evaluator.
- `capstudio-cli`: Headless CLI verifying end-to-end Command Bus transactions and provider routing.
- `apps/capstudio_app`: Zero-warning Flutter 3.50.3 6-platform UI shell (`package:material_ui/material_ui.dart`) with `50 MiB` `ImageCache` cap and `120x240dp`–`4K` overflow tests.
- Cross-platform developer tooling in `tools/`: `capstudio-verify.sh`, `capstudio-commit.sh`, `capstudio-backup.py`, and upgraded `capstudio-arch-guard.py` (enforcing `<500 LOC`, zero hardcoded OS paths, and brand version freeze).

### Changed
- Upgraded Flutter dependencies in `apps/capstudio_app` (`cupertino_icons` `2.0.0`, `vector_math` `2.4.4`).
- Wired `crates/capstudio-container` (`shiguredo_mp4` ISO-BMFF `ftyp` + crash-resilient 87%→100% atomic `checkpoint.json` chunked fMP4 export resume).
- Wired `crates/capstudio-audio` (`ebur128` EBU R128 loudness, J/L-cut equal-power cosine crossfades, beat/zero-crossing cut snap, and Captiono-style sound-synced caption SFX scheduler).
- Wired `crates/capstudio-render` (1:1 Preview = Export render graph contract, `wgpu-types` `MemoryHints::MemoryUsage` VRAM budgeter, and deterministic CPU reference oracle).
- Wired `crates/capstudio-shaders` (`naga`-validated WGSL compute shader registry: single-pass chroma key + despill + light-wrap, Oklab MKL color match, and 2.5D virtual relighting).
- Wired `crates/capstudio-text` (`fontique` Devanagari/RTL/COLR v1 font catalog, `kurbo` arclength SVG `trim_path`, and 153-language offline CLDR + Ultra-HD Emoji Pack index).
- Wired `crates/capstudio-ingest` (`hayro-syntax 0.10` pure-Rust Evidence Wall PDF inspector, zero-Chromium Paste-a-Link OpenGraph extractor with SSRF guard, and Oklab Brand-Kit + WCAG 2.x contrast guard).
- Wired `crates/capstudio-ai-offline` (RAM-bounded ONNX session manager with SHA-256 verification and Zero-GPL guard, `strsim` voice-synced teleprompter tracker, and `ADR-005` semantic emoji matcher).
- Wired `crates/capstudio-mcp` (hardened MCP `2026-07-28` localhost `POST`-only middleware, RFC 6902 `json-patch` dry-run diff preview planner, and Ed25519 `.vskill` verifier).
- Wired `crates/capstudio-diagnostics` (`ADR-004` zero-silent-telemetry opt-in `BugReportBuilder`, `DiagnosticRedactor`, local JSON/Markdown export, and pre-filled GitHub Issue URL exporter).
- Wired `crates/capstudio-vfx` (Blender-free `VfxSceneGraph` with cycle guard, `CutawayPlane`, `RoundfolkRig`, and pure-Rust L1 IRLS video stabilizer).
- Wired `crates/capstudio-publish` (YT/IG/TikTok safe-zone overlay masks, cross-post metadata validator with UTF-8/UTF-16/max-5-hashtag rules, and local Retention CSV heatmap importer).
- Wired `crates/capstudio-bridge` (typed Flutter↔Rust FFI router, Android `SurfaceProducerRegistry` lifecycle state machine, and 6-platform `OsPlatformAdapter` compliance guards).
- Wired `crates/capstudio-skills` (`SKILL.md`/`Motion.md` frontmatter parser with Zero-GPL allowlist, Ed25519 `.vskill` verifier, and sandboxed Code-to-Video skill registry).
- Wired `crates/capstudio-code2video` (pure-Rust deterministic Code-to-Video scene compiler with damped springs, kinetic captions + SFX triggers, animated charts, stickman poses, and WGSL post-effects).
- Wired `crates/capstudio-trends` (pure-Rust RSS 2.0/Atom 1.0 parser with SSRF guard, zero-duplicate Jaccard/URL topic queue, and deterministic hook/angle scorer).
- Wired `crates/capstudio-autopilot` (9-stage resumable autonomous creator pipeline orchestrator with checkpoint resume, token budget guard, and human approval gate).
- Wired `crates/capstudio-notify` (Telegram Bot API Approve/Reject inline keyboard preview adapter, Discord webhook embed builder, and cross-platform local alerts with secret redaction).
- Wired `crates/capstudio-upload-youtube` (official YouTube Data API v3 resumable uploader with `containsSyntheticMedia`, 256 KiB chunk resume, thumbnail, and caption planners).
- Wired `crates/capstudio-upload-social` (official IG/FB Reels, TikTok `is_aigc` + 2,200 UTF-16 unit guard, X, and LinkedIn publishing adapters with mandatory human approval gate).
- Wired `crates/capstudio-c2pa` (C2PA 2.4/2.5 `c2pa.hash.bmff.v3` ISO-BMFF hard-binding hasher, JUMBF `uuid` box embedder/extractor, and Ed25519 Content Credentials signer/verifier).
- Wired `crates/capstudio-packaging` (deterministic `.capstudio` portable archive packager and `ADR-005` Ultra-HD Emoji Pack verifier with `typed-path` Zip-Slip guard).
- Wired `crates/capstudio-templates` (5 Pro Creator Templates + Captiono-style live sound-synced kinetic caption presets).
- Wired `crates/capstudio-render-3d` (Blender-free parabolic `flyTo` 3D camera rig, CSG cutaway/stencil SDF evaluator, and Roundfolk/Stickman 3D animation nodes).
- Completed 6-platform `.github/workflows/` CI/CD & store compliance release gates (Android 16 KB / API 36, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, Web OPFS COOP/COEP).
- Completed Flutter Studio UI modules (`timeline`, `code_studio`, `autopilot`, `ai_studio`) and `120px`–`4K` zero-overflow + `50 MiB` `ImageCache` QA matrix (`45/45` Flutter tests passing).
