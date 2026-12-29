<!-- SPDX-License-Identifier: Apache-2.0 -->
# Next-Generation Local Studio Research Blueprint (2026–2027)

This blueprint defines CapStudio's Zero-GPL, local-first engineering pillars for 2026–2027 and beyond. Every pillar is engineered for pure Rust + WGSL + optional permissive INT8 ONNX execution within CapStudio's `< 128 MiB` mobile RAM ceiling and strict commercial-safe license firewall (`Apache-2.0`, `MIT`, `BSD`, `CC0-1.0` only).

---

## Pillar 1 — CineFocus: Temporally-Stabilized Physical Rack-Focus & Depth-Normal Relighting

### Problem
Creator and mobile footage lacks controllable depth-of-field rack-focus transitions and key-light shaping after capture, while naive depth-blur produces harsh foreground haloing and frame-to-frame depth flicker.

### Zero-GPL Architecture
- **Commercial-Safe Weights**: Standardizes strictly on `Depth Anything V2 Small` (24.8M, **Apache-2.0**) and `Video Depth Anything Small` (28.4M, **Apache-2.0**). Explicitly blocks `Base`/`Large`/`Giant` variants (`CC-BY-NC-4.0`, non-commercial).
- **Temporal Stabilization**: Backward-warps previous depth maps via `capstudio-shaders::optical_flow` with forward-backward cycle-consistency occlusion gating ($\gamma_1 = 0.01, \gamma_2 = 0.5$) and EMA smoothing (`temporal_denoise` pattern) plus scene-cut reset to eliminate z-flicker.
- **Physical Circle-of-Confusion (CoC) Bokeh**: Separable/ring gather WGSL shader (`cine_focus.wgsl`, linear-light sRGB math) driven by focal plane distance, aperture f-stop, focal length, and foreground edge-bleed suppression.
- **Virtual Relighting**: Computes screen-space surface normals via 3×3 Sobel gradients of the stabilized depth field and evaluates GGX or Blinn-Phong directional key-light + rim-light rig in linear space.
- **Verification**: Exact 0-LSB bypass when aperture is infinite (`f >= 32.0` or `max_coc_px <= 0.0`) and `relight_intensity == 0.0`; Naga WebGPU baseline validation; CPU reference oracle parity; `< 32 MiB` VRAM at 1080p.

---

## Pillar 2 — IntelliSearch: Local Multimodal Media Intelligence & Semantic Auto-B-Roll

### Problem
Creators managing hundreds of clips cannot search footage by visual content, spoken dialogue, or mood without uploading raw media to cloud services.

### Zero-GPL Architecture
- **Commercial-Safe Vision-Language Encoder**: Standardizes strictly on **`SigLIP 2 Base`** (`google/siglip2-base-patch16-224` / NaFlex, **Apache-2.0** code & weights, 768-d, 109 languages; weight-only INT8 preserves `0.999+` cosine fidelity). Explicitly blocks `MobileCLIP-S2` (weights are under Apple ML Research non-commercial license).
- **Local Index (`capstudio-storage` SQLite Schema v3)**:
  - Stores L2-normalized INT8/FP16 keyframe embeddings per scene-cut alongside external-content FTS5 transcript tables with atomic `AFTER INSERT/UPDATE/DELETE` triggers.
  - Hybrid Reciprocal Rank Fusion (RRF, $k = 60$) merges visual cosine similarity + FTS5 BM25 transcript hits in `< 15 ms` for 10,000 indexed keyframes in pure Rust.
- **MCP Integration**: Exposes `media.semantic_search` in `capstudio-mcp` with fail-closed validation and optional RFC 6902 dry-run B-roll patch generation without cloud uploads.

---

## Pillar 3 — Prompt-to-Mask: Interactive Object Segmentation & Content-Addressed Temporal Propagation

### Problem
Rotoscoping moving subjects for behind-subject captions, background replacement, or selective color grading requires frame-by-frame manual bezier keyframes.

### Zero-GPL Architecture
- **Commercial-Safe Segmentation Backbone**: Standardizes strictly on **`SAM 2.1 Hiera-Tiny`** (38.9M, **Apache-2.0** code & checkpoints) behind a pluggable `MaskDecoderBackend` trait with a pure-Rust bilateral/color-affinity offline fallback. Explicitly blocks `EdgeSAM` (`S-Lab License 1.0`, non-commercial only).
- **Edge Refinement**: Refines coarse mask boundaries via `capstudio-vfx::guided_filter_matte::refine_matte_rgba8` ($O(1)$ per pixel) to preserve hair and fine edges.
- **Temporal Propagation**: Propagates keyframe masks across shots using bidirectional `capstudio-shaders::optical_flow` warp + forward-backward cycle-consistency occlusion check ($\gamma_1 = 0.01, \gamma_2 = 0.5$) + `scene_cut_detector`, automatically re-invoking the decoder on occlusion spikes or hard scene cuts.
- **Content-Addressed Alpha Cache**: Persists immutable SHA-256 keyed R8 alpha strips in `capstudio-storage` (Schema v3 `mask_alpha_cache`) so scrubbing and re-exporting never recompute masks.

---

## Post-2027 Autonomous Roadmap Pillars (Zero-GPL Verified)

1. **Neural Stem Separation & Realtime Speech (`Demucs`/`HTDemucs` MIT + `Voxtral Mini 4B Realtime` Apache-2.0)**: Local 4–6 stem music/vocal separation and `< 200 ms` streaming transcription. Explicitly blocks GPL-3.0 plugins and `CC-BY-NC-4.0` Foley weights (e.g., MMAudio V2).
2. **Real-Time 3D/4D Gaussian Splatting & Relighting (`gsplat` Apache-2.0 + WebGPU Compute Sorting)**: 100+ FPS local 3DGS camera fly-throughs and virtual studio relighting in `capstudio-render-3d`.
3. **Zero-Shot Local Lip-Sync & Dubbing (`MuseTalk` Apache-2.0)**: Offline lip-sync alignment coupled with `capstudio-audio::dubbing_isochrony` for multilingual creator localization.
