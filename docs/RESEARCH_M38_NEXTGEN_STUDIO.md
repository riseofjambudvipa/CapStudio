# Research Dossier — Milestone 38: Frame-Accurate CRDT Review Loop, dotLottie v2.0 + Audio-Reactive Shader Graph, Beat-Synchronous Music Retargeting & ADM EAR + BT.2446 HDR/SDR QC

**Status:** Seeded (`M38.1–M38.5`, `#147–#150`, 0 new external crates)  
**License Policy:** 100% Clean-Room `Apache-2.0` / Zero-GPL (`deny.toml` enforced)

## Executive Summary
With Milestones 34–37 reaching full `146/146` Rust↔Flutter C-ABI parity (`62` Creator Tools, `12` locales + `ar` RTL, `dhat-heap` zero-leak gates), four high-impact 2026 pro-NLE & creator-studio workflows remain unaddressed in CapStudio's pure-Rust stack:
1. **Frame-Accurate Collaborative Review & Agentic Patch Resolution (`M38.1`, `#147`)**: Frame.io V4 & OTIO `0.18.1` markers paired with Loro `1.0` CRDT review branches and MCP `2026-07-28` automated review-to-patch resolution.
2. **dotLottie v2.0 Vector Motion Rig & Audio-Reactive Shader Graph (`M38.2`, `#148`)**: Pure-Rust `.lottie` v2.0 archive + finite-state machine + Oklab brand-kit theming (zero ThorVG C++), coupled with `petgraph`/`rhai`-sandboxed audio-reactive uniform graphs driving WGSL shaders.
3. **Beat-Synchronous Music Retargeting & Dialogue-Adaptive Spatial Ambience (`M38.3`, `#149`)**: Adobe Remix-class exact-duration music remixing via 12-bin chroma + 13-MFCC + RMS Self-Similarity Matrix and constrained DP/Dijkstra bar-phase pathfinding, plus dialogue-carved `1–4 kHz` spatial ambience beds.
4. **ITU-R BS.2127 ADM EAR Downmix Loudness/Phase QC & BT.2446-1 / BT.2124 `ΔE_ITP` HDR-to-SDR QC (`M38.4`, `#150`)**: Clean-room ADM Renderer (`7.1.4 -> 5.1 -> 2.0`) downmix loudness & mono-phase correlation audit + ITU-R BT.2446-1 / BT.2408-9 (`203 -> 100 cd/m²`) HDR-to-SDR mapping + `ICtCp` `ΔE_ITP` skin-tone accuracy gate (`> 3.0` flag).

## Architecture & Module Plan (`0` New Crates)

### M38.1 — Frame-Accurate CRDT Review Sync, OTIO/Frame.io V4 Markers & MCP Review-Edit Loop (`#147`)
- **Modules**: `crates/capstudio-collab/src/review_sync.rs`, `crates/capstudio-interchange/src/review_markers.rs`, `crates/capstudio-mcp/src/review_edit_loop.rs`.
- **Design**:
  - Extend Loro `1.0` `ReviewBranchDoc` with `RationalTime`-keyed comment threads, resolution states, and RDP-simplified normalized `[0, 1]²` spatial vector annotations.
  - Bidirectional OpenTimelineIO `0.18.1` `Marker` & Frame.io V4 comment JSON codec with strict fail-closed bounds.
  - MCP `review.list_unresolved`, `review.propose_patch` (RFC 6902 dry-run diff), and `review.resolve_with_receipt` loop.
- **Primary Sources**:
  - Frame.io V4 API Migration Guide: `https://developer.frame.io/platform/docs/resources/migration`
  - Loro CRDT `1.0` Documentation: `https://loro.dev/`
  - OpenTimelineIO `0.18.1` Documentation: `https://opentimelineio.readthedocs.io/en/v0.18.1/`

### M38.2 — Clean-Room dotLottie v2.0 Rig & Audio-Reactive Expression-to-WGSL Graph (`#148`)
- **Modules**: `crates/capstudio-text/src/dotlottie_rig.rs`, `crates/capstudio-graph/src/audio_shader_graph.rs`, `crates/capstudio-shaders/src/reactive_graph.rs`, `crates/capstudio-shaders/src/wgsl/reactive_graph.wgsl`.
- **Design**:
  - Parse `.lottie` v2.0 ZIP containers with `typed-path` Zip-Slip guard, cycle-safe precomp/parent resolution, deterministic trim-path wrapping, pure-Rust state machine transitions, and Oklab brand-kit theme slot injection (zero ThorVG C++).
  - Sandboxed `petgraph` + `rhai` (`MAX_OPS = 4096`) expression graph mapping FFT/onset/RMS audio drivers to `naga`-validated WGSL shader uniforms with `0-LSB` bypass identity.
- **Primary Sources**:
  - dotLottie v2.0 Specification: `https://dotlottie.io/spec/2.0/`
  - Vello GPU Crate (`vello_gpu`): `https://crates.io/crates/vello_gpu`
  - Lottie4J Releases & Format Notes: `https://lottie4j.com/releases/`

### M38.3 — Beat-Synchronous Exact-Duration Music Retargeting & Dialogue-Adaptive Ambience (`#149`)
- **Modules**: `crates/capstudio-audio/src/music_retarget.rs`, `crates/capstudio-audio/src/adaptive_ambience.rs`, `crates/capstudio-timeline/src/music_remix_cmd.rs`.
- **Design**:
  - Compute beat-aligned 12-bin chroma + 13-MFCC + RMS Self-Similarity Matrix (SSM) and solve constrained Dijkstra/DP pathfinding to hit exact target duration while preserving intro/outro anchors and bar-phase continuity.
  - Stitch transitions via equal-power zero-crossing crossfade with bounded `±3%` phase-vocoder residual time-stretch.
  - Pair with dialogue-adaptive `1–4 kHz` spectral-carved spatial ambience bed and atomic `TimelineCommand` undo/redo integration.
- **Primary Sources**:
  - Beat-Synchronous Music Retargeting / Audio Remix Literature: `https://arxiv.org/html/2305.07347`

### M38.4 — ITU-R BS.2127 ADM EAR Downmix QC & BT.2446-1 / BT.2124 `ΔE_ITP` HDR-to-SDR QC (`#150`)
- **Modules**: `crates/capstudio-audio/src/adm_ear_qc.rs`, `crates/capstudio-shaders/src/hdr_bt2446_sdr.rs`, `crates/capstudio-shaders/src/wgsl/hdr_bt2446_sdr.wgsl`, `crates/capstudio-qa/src/delta_e_itp_qc.rs`.
- **Design**:
  - Clean-room ITU-R BS.2127 ADM Renderer (`DirectSpeakers` / `Objects` VBAP / `HOA`) verifying `7.1.4 -> 5.1 -> 2.0` downmix loudness (`LUFS`/`dBTP`) and mono-phase correlation (`>= +0.2`).
  - `naga`-validated ITU-R BT.2446-1 / BT.2408-9 (`203 -> 100 cd/m²`) HDR-to-SDR tone mapping WGSL + CPU oracle.
  - ITU-R BT.2124 `ICtCp` `ΔE_ITP` perceptual color-difference gate flagging skin-tone drift `> 3.0`.
- **Primary Sources**:
  - EBU `libear` ITU-R BS.2127 Reference: `https://github.com/ebu/libear`
  - ITU-R Report BT.2408-9 (2026): `https://www.itu.int/dms_pub/itu-r/opb/rep/R-REP-BT.2408-9-2026-PDF-E.pdf`
  - ITU-R Report BT.2446-1 (2021): `https://www.itu.int/dms_pub/itu-r/opb/rep/R-REP-BT.2446-1-2021-PDF-E.pdf`
  - Dolby `ICtCp` Color Space White Paper: `https://professional.dolby.com/siteassets/pdfs/ictcp_dolbywhitepaper_v071.pdf`

### M38.5 — `150/150` C-ABI FFI (`#147–#150`), CLI `m38-probe`, `dhat_m38_heap_zero_leak` & Flutter `66` Creator Tools
- Export `#147–#150` panic-safe C-ABI symbols in `crates/capstudio-bridge/src/ffi_m38_nextgen_studio.rs` (`150/150` audited parity).
- Add `capstudio-cli m38-probe`, `dhat_m38_heap_zero_leak` CI gate (`curr_blocks == 0`), and Flutter `150/150` Dart FFI + `66` Creator Tools + 12-locale/RTL UI cards.
