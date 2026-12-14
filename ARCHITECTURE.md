# CapStudio Architecture

## 5-Layer Strictly Isolated System Architecture

1. **Layer 1 — Pure Contracts (`crates/capstudio-api`)**
   - Zero OS, UI, GPU, SQLite, or network imports.
   - Defines `RationalTime` (exact rational ticks), `TrackId`/`ClipId`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `Redactor`, and versioned error/schema types.
2. **Layer 2 — Deterministic Core Engines**
   - `capstudio-timeline`: Single source of truth for timeline state, overlap/duration invariants, and atomic grouped Undo/Redo transactions (expanding with `loro-crdt` DAG history + SQLite WAL persistence).
   - `capstudio-graph` (planned Lane 3): Incremental evaluation graph (`salsa` + `petgraph`) & sandboxed `rhai` expressions.
   - `capstudio-media` (planned Lane 4): Zero-GPL container/codec adapters (`shiguredo_mp4`, `oximedia-container`, OS hardware codecs).
3. **Layer 3 — GPU Compositor & VFX (`wgpu` + WGSL + `vello`)**
   - `capstudio-render` / `capstudio-shaders` / `capstudio-vfx`: True 1:1 GPU Preview = Export, `kurbo` arclength SVG stroke-draw, 2.5D relighting, chroma key, color match.
4. **Layer 4 — AI, Privacy & Automation**
   - `capstudio-ai-provider`: `LlmProvider` registry supporting **OpenRouter (`:free` & paid)**, local Ollama/`llama.cpp`, and BYOK endpoints, wrapped with mandatory `LocalSecretRedactor`.
   - `capstudio-ai-offline` (planned Lanes 9–10): Quantized ONNX models (`ort`) for ASR, TTS, forced alignment, matting, and aesthetic scoring.
   - `capstudio-cli` & `capstudio-mcp` (planned Lane 11): 1:1 Command Bus parity for headless scripts and localhost-hardened MCP (`2026-07-28` spec).
5. **Layer 5 — Thin 6-Platform UI (`apps/capstudio_app` — Flutter 3.50+ / Dart 3.14+)**
   - Zero business logic or timeline math in Dart.
   - `50 MiB` `ImageCache` ceiling set before `runApp()`, `PopScope` predictive back, `MediaQuery.withClampedTextScaling`, and `120x240dp`–`3840x2160dp` zero-overflow layout guarantees.

## Data Flow Invariant
`UI / CLI / MCP / AI Agent` -> `Typed TimelineCommand` -> `CommandBus::execute()` -> `Atomic Transaction Group` -> `Immutable State Snapshot` -> `GPU Frame Evaluator (project, RationalTime) -> (Frame, Audio)`.
