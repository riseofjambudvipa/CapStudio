# CapStudio Architecture

## 5-Layer Strictly Isolated System Architecture

1. **Layer 1 — Pure Contracts (`crates/capstudio-api`)**
   - Zero OS, UI, GPU, SQLite, or network imports.
   - Defines `RationalTime` (exact rational ticks), `TrackId`/`ClipId`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor`, and versioned error/schema types.
2. **Layer 2 — Deterministic Core Engines**
   - `capstudio-timeline`: Single source of truth for timeline state, overlap/duration invariants, and atomic grouped Undo/Redo transactions.
   - `capstudio-storage` *(planned)*: Single SQLite WAL project store, schema migrations, and crash-safe persistence.
   - `capstudio-graph` *(planned)*: Incremental evaluation graph and sandboxed `rhai` keyframe expressions.
   - `capstudio-container` & `capstudio-audio` *(planned)*: Zero-GPL MP4/fMP4 chunked resumable export (`shiguredo_mp4`) and audio DSP (`ebur128`, J/L-cut crossfades).
3. **Layer 3 — GPU Compositor, Text/Emoji & VFX (`wgpu` + WGSL + `vello`)**
   - `capstudio-render` / `capstudio-shaders` / `capstudio-render-3d` / `capstudio-vfx` *(planned)*: True 1:1 GPU Preview = Export, procedural 3D camera rigs, chroma key, Oklab color match, and 2.5D relighting.
   - `capstudio-text` & `capstudio-packaging` *(planned)*: System font shaping (`fontique`/`parley`), COLR v1 vector color emoji, downloadable Ultra-HD Emoji Packs (`pack.json`, SHA-256 + Zip-Slip guard), and 3-tier multilingual CLDR + AI emoji mapping (`ADR-005`).
4. **Layer 4 — AI, Privacy, Diagnostics & Automation**
   - `capstudio-ai-provider`: `LlmProvider` registry supporting **OpenRouter (`:free` & BYOK)** and local Ollama/`llama.cpp` endpoints, wrapped with mandatory `LocalSecretRedactor`.
   - `capstudio-ai-offline` *(planned)*: Local quantized ONNX models (`ort`) for ASR, TTS, matting, semantic multilingual emoji embeddings, and aesthetic scoring.
   - `capstudio-cli`, `capstudio-mcp`, `capstudio-diagnostics`, `capstudio-code2video`, `capstudio-autopilot` *(planned)*: Headless CLI parity, localhost-hardened MCP, opt-in redacted GitHub bug reporting (`ADR-004`), deterministic code-to-video, and autonomous creator workflows.
5. **Layer 5 — Thin 6-Platform UI (`apps/capstudio_app` — Flutter 3.50+ / Dart 3.14+)**
   - Uses `package:material_ui/material_ui.dart` with zero timeline business logic in Dart.
   - `50 MiB` `ImageCache` ceiling set before `runApp()`, `PopScope` predictive back, `MediaQuery.withClampedTextScaling`, and `120x240dp`–`3840x2160dp` zero-overflow layout guarantees.

## Cross-Platform & Governance Invariants
- **Data Flow:** `UI / CLI / MCP / AI Agent` -> `Typed TimelineCommand` -> `CommandBus::execute()` -> `Atomic Transaction Group` -> `Immutable State Snapshot` -> `GPU Frame Evaluator (project, RationalTime) -> (Frame, Audio)`.
- **OS Portability:** Zero hardcoded OS user paths in production source code (Linux, Windows, macOS, Android, iOS, Web); enforced mechanically by `tools/capstudio-arch-guard.py`.
- **Single License & Zero-GPL:** `Apache-2.0` (`LICENSE`, `NOTICE`, `deny.toml`, `ADR-001`).
- **ADRs:** `docs/adr/ADR-001` through `ADR-005`.
