<!-- SPDX-License-Identifier: Apache-2.0 -->
# Next-Generation Local Studio Research Blueprint (2026–2027)

This blueprint defines three high-impact, Zero-GPL, local-first engineering pillars for CapStudio's post-M40 evolution. Every pillar is designed for pure Rust + WGSL + optional permissive INT8 ONNX execution within CapStudio's `< 128 MiB` mobile RAM ceiling and zero-GPL license firewall.

---

## Pillar 1 — CineFocus: Temporally-Stabilized Physical Rack-Focus & Depth-Normal Relighting

### Problem
Creator and mobile footage lacks controllable depth-of-field rack-focus transitions and key-light shaping after capture, while naive depth-blur produces harsh foreground haloing and frame-to-frame depth flicker.

### Zero-GPL Architecture
- **Weights**: Reuses CapStudio's existing `Depth Anything V2 Small` (Apache-2.0, INT8 ONNX, ~25 MB) — zero new model downloads required.
- **Temporal Stabilization**: Warps previous depth maps via `capstudio-shaders::optical_flow` with bidirectional occlusion gating and EMA smoothing (`temporal_denoise` pattern) to eliminate z-flicker across cuts.
- **Physical Circle-of-Confusion (CoC) Bokeh**: Separable scattered-gather WGSL shader (`Rgba16Float` linear light) driven by focal plane distance, aperture f-stop, and foreground edge-bleed suppression.
- **Virtual Relighting**: Computes screen-space surface normals via Sobel gradients of the stabilized depth field and evaluates a Blinn-Phong / GGX directional key-light + rim-light rig in linear space.
- **Verification**: 0-LSB bypass when aperture is infinite / relight intensity is 0; Naga WGSL validation; CPU/GPU parity within `<= 1 LSB`; `dhat` `curr_blocks == 0`.

---

## Pillar 2 — IntelliSearch: Local Multimodal Media Intelligence & Semantic Auto-B-Roll

### Problem
Creators managing hundreds of clips cannot search footage by visual content, spoken dialogue, or mood without uploading raw media to cloud services.

### Zero-GPL Architecture
- **Vision-Language Encoder**: `SigLIP 2 Base/So400m` or `MobileCLIP-S2` (Apache-2.0, INT8 quantized ONNX, sequential `< 128 MiB` residency via `capstudio-ai-offline` orchestrator).
- **Local Index (`capstudio-storage` SQLite Schema v3)**:
  - Stores L2-normalized INT8/FP16 keyframe embeddings per scene-cut (`scene_cut_detector`) alongside FTS5 transcript tokens.
  - Hybrid Reciprocal Rank Fusion (RRF) merges visual cosine similarity + FTS5 transcript hits in `< 15 ms` for 10,000 indexed keyframes.
- **MCP Integration**: Exposes `media.semantic_search` in `capstudio-mcp` so AI agents can pull verified local B-roll clips into dry-run RFC 6902 timeline patches without cloud uploads.

---

## Pillar 3 — Prompt-to-Mask: Interactive Object Segmentation & Content-Addressed Temporal Propagation

### Problem
Roto-scoping moving subjects for behind-subject captions, background replacement, or selective color grading requires frame-by-frame manual bezier keyframes.

### Zero-GPL Architecture
- **Segmentation Backbone**: `SAM 2.1 Tiny` or `EdgeSAM` (Apache-2.0, INT8 ONNX) prompted by user point/box clicks on a single keyframe.
- **Edge Refinement**: Refines coarse mask boundaries via `capstudio-shaders::guided_filter_matte` to preserve hair and fine edges.
- **Temporal Propagation**: Propagates keyframe masks across shots using bidirectional `optical_flow` warp + forward-backward consistency check, automatically re-invoking the ONNX decoder only on occlusion spikes or hard scene cuts.
- **Content-Addressed Alpha Cache**: Persists immutable SHA-256 keyed R8 alpha strips in `capstudio-storage` so scrubbing and re-exporting never recompute masks.
