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
- `apps/capstudio_app`: Zero-warning Flutter 3.50.3 6-platform UI shell (`package:material_ui/material_ui.dart`) with `50 MiB` `ImageCache` cap and `120x240dp`–`1920x1080dp` overflow tests.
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
