# ADR-007: MIT-Licensed Synchronized Audio-Video Generation & 2-Step Super-Resolution

- **Status:** Proposed
- **Date:** 2026-12-15
- **License:** `SPDX-License-Identifier: Apache-2.0`

## Context
`ADR-006` established **Wan 2.2** (`Apache-2.0`) as CapStudio's permissive local video generation baseline because competing audio-video models (`LTX-2.5`, `MiniMax H3`, `HunyuanVideo 1.5`) carry annual-revenue caps or territory exclusions incompatible with CapStudio's clean commercial-safe `Apache-2.0`/`MIT` firewall (`ADR-001`). However, Wan 2.2 generates silent video only, requiring a separate TTS/foley synthesis and lip-sync alignment pass.

In October–November 2026, Kandinsky Lab released **Kandinsky 6.0 Video** (`3B Lite` and `29B Pro`, arXiv:2610.05608) and **Kandinsky 6.0 Video Super-Resolution** (`1.4B` latent upscaler) with code, model checkpoints, and Diffusers integration under the **MIT license**—with zero territory carve-outs and zero revenue thresholds.

## Decision
Add an optional, user-downloaded **Synchronized Audio-Video & Latent Upscaler Adapter** specification targeting `crates/capstudio-ai-offline` and `crates/capstudio-autopilot`:

1. **Consumer-GPU Synchronized Audio-Video (`MIT`):**
   - Support **Kandinsky 6.0 Lite (`3B`)** as the optional local text/image-to-audio-video (`T2AV` / `I2AV`) generator producing 5-second clips with native **44 kHz synchronized audio and lip-sync** on consumer 12–16 GB GPUs (with NF4/offloading), alongside **Kandinsky 6.0 Pro Distill (`29B`, 10-step π-Flow)** for workstation/server tiers.
   - Keep **Wan 2.2** (`TI2V-5B`, `Apache-2.0`) as the 8 GB VRAM silent B-roll default.
2. **2-Step Latent Video Super-Resolution (`MIT`):**
   - Support **Kandinsky 6.0 Video Super-Resolution (`1.4B` π-Flow DX distilled, 2 evaluations per tile)** as an optional local ×2 / ×2.25 / ×4 Full HD (`1920x1080`) upscaler for generated or low-res source clips.
3. **Provenance & Synthetic-Media Disclosure:**
   - Every clip generated via this adapter MUST automatically inherit CapStudio's C2PA `c2pa.hash.bmff.v3` content credentials (`crates/capstudio-c2pa`) and platform synthetic-media flags (`containsSyntheticMedia` on YouTube, `is_aigc` on TikTok).

## Consequences
- Creators gain a 100% commercially permissive (`MIT`) single-pass synchronized audio+video+lip-sync and 2-step Full HD upscaling path without touching revenue-capped or territory-restricted community licenses.
- All weights remain optional user-initiated downloads verified by SHA-256 and `ADR-001` Zero-GPL checks; core CapStudio binary size and budget-RAM guarantees remain unchanged.
