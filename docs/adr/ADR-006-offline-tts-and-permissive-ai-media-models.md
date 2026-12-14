# ADR-006: Permissive Offline TTS, Local Video Models & `wgpu` v30 Baseline

- **Status:** Proposed
- **Date:** 2026-12-14
- **License:** `SPDX-License-Identifier: Apache-2.0`

## Context
CapStudio's autonomous creator autopilot and offline studio (`crates/capstudio-ai-offline`, `crates/capstudio-render`) require fast, commercially safe, Zero-GPL open-weight models and cross-platform GPU/ML runtimes that work on consumer laptops, budget phones, and WebAssembly without revenue or territory license traps.

## Decision
Adopt the following verified permissive (`Apache-2.0` / `MIT`) baseline for offline media generation and rendering:

1. **On-Device Offline TTS (`crates/capstudio-ai-offline`):**
   - **Default Ultra-Light Tier (6-Platform CPU/WASM):** **Phonon 31M** (`Apache-2.0`, ~64 MB weights, 37 voices, 30–100 ms first-audio latency on a single CPU core, native Rust/Swift/Android/WASM runtimes) and **Kokoro-82M** (`Apache-2.0`) as zero-GPU defaults. *(Note: exclude Phonon's CC BY-NC 4.0 gated 40M models to preserve commercial-safe `Apache-2.0` compliance.)*
   - **High-Expressiveness & Multilingual Cloning Tier (Optional Download):** **Qwen3-TTS** (`0.6B`/`1.7B`, `Apache-2.0` code and weights, ~97 ms streaming, 3-second cloning) and **Chatterbox** (`110M`–`500M`, `MIT`, 23 languages).
2. **Optional Local AI Video Generation (`Apache-2.0` Only):**
   - **Wan 2.2** (`TI2V-5B` / `A14B`, `Apache-2.0` with no revenue or territory restrictions) as the optional local B-roll/clip generator adapter. Explicitly avoid bundling community-licensed models with territory exclusions or revenue caps (e.g., MiniMax H3, HunyuanVideo 1.5, LTX-2.5) in CapStudio's default manifest.
3. **Rust GPU & ONNX Runtime Stack (`crates/capstudio-render`, `crates/capstudio-ai-offline`):**
   - Target **`wgpu` v30** + **WGSL** (`MIT OR Apache-2.0`) across Vulkan, Metal, DX12, and browser WebGPU (`rust-gpu` remains excluded as an upstream archived risk).
   - Target **`ort` v2** (`MIT OR Apache-2.0`) for Rust ONNX Runtime execution.

## Consequences
- Budget Android/desktop and browser users get sub-100 ms offline voiceovers in a ~64 MB footprint with zero cloud cost.
- Every default model and runtime preserves CapStudio's clean commercial-safe `Apache-2.0` / `MIT` license firewall (`ADR-001`).
