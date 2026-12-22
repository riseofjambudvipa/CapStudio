# Milestone 22 Research Blueprint — Cinema Color, Planar VFX, Spatial FOA & Script-to-Timeline Pro Studio

**Date:** 2026-12-22  
**Status:** Ready for Autonomous Execution (`M22.1`–`M22.7`)  
**Governance:** Clean-Room Apache-2.0 · Zero GPL/LGPL · Zero New Crates (`34/34` workspace crates) · Zero New External Dependencies · Version Lock (`0.1.0` / `0.1.0+1`) · `< 500 LOC` per file · `0` Compiler/Clippy/Analyzer Warnings

---

## Executive Summary

With Milestone 21 (`M21.1`–`M21.7`) complete—delivering Optical Flow slow-motion, Broadcast EBU R128 / ATSC A/85 loudness compliance, Audio-Reactive FFT keyframes, Magnetic J/L/Ripple/Roll/Slip/Slide trimming, Smart Proxy auto-relink, `76/76` C-ABI FFI parity, and `dhat-heap` zero-leak gates—Milestone 22 closes the remaining studio-grade post-production gaps found in modern cinema and broadcast NLEs:

1. **Cinema Color Interchange & Gamut Safety (`M22.1`)**: Industry-standard ASC CDL v1.2 (Slope/Offset/Power + Rec.709 Luma Saturation) paired with ACES Reference Gamut Compression (RGC) in both deterministic CPU Rust and WGSL shader paths.
2. **Planar Surface Tracking & Corner-Pin VFX (`M22.2`)**: 8-DoF planar homography solver using Hartley-normalized Direct Linear Transformation (DLT) with deterministic PCG RANSAC outlier rejection and perspective corner-pin warping.
3. **Spatial Ambisonics Audio (`M22.3`)**: 4-channel First-Order Ambisonics (AmbiX ACN/SN3D `W, Y, Z, X`) encoder, SO(3) yaw/pitch/roll head-tracked rotator, and stereo/binaural decoder.
4. **Script-to-Timeline Auto-Assembly (`M22.4`)**: Offline Smith–Waterman local sequence alignment over normalized Latin and Devanagari transcript tokens with multi-take scoring and deterministic timeline assembly.
5. **Broadcast EDL & Dynamic HDR10+ Interchange (`M22.5`)**: Bidirectional CMX 3600 EDL parser/writer (supporting `* ASC_SOP`, `* ASC_SAT`, and `M2` speed lines), FCPXML 1.14 compatibility hooks, and SMPTE ST 2094-40 (HDR10+) ITU-T T.35 dynamic metadata serialization.
6. **Full `81/81` Rust↔Flutter C-ABI & Liquid Glass UI (`M22.6`)**: Five new C-ABI JSON symbols (`#77`–`#81`), Dart bindings/models, 5 Liquid Glass UI cards across the 4-viewport matrix (`120x240` to `3840x2160`), `Semantics` accessibility, and 12-locale L10n including Arabic RTL and Hindi.
7. **CLI Parity, Golden QA & `dhat-heap` Zero-Leak Gates (`M22.7`)**: Headless CLI commands (`m22-probe`, `edl-export`, `edl-verify`), deterministic QA golden gates, `dhat-heap` zero-leak verification for all M22 symbols, and `< 450 LOC` hygiene verification.

---

## Primary References

- **ACES Core (Apache-2.0):** <https://github.com/aces-aswf/aces-core>
- **ACES Reference Gamut Compression (RGC):** <https://github.com/ampas/aces-vwg-gamut-mapping-2020>
- **ASC Color Decision List (CDL v1.2):** <https://en.wikipedia.org/wiki/ASC_CDL>
- **Direct Linear Transformation (DLT) Homography:** <https://en.wikipedia.org/wiki/Direct_linear_transformation>
- **Ambisonic Data Exchange Formats (AmbiX ACN/SN3D):** <https://en.wikipedia.org/wiki/Ambisonic_data_exchange_formats>
- **DaVinci Resolve 20 Script-to-Timeline Reference:** <https://www.blackmagicdesign.com/media/release/20250404-02>
- **Smith–Waterman Local Sequence Alignment:** <https://en.wikipedia.org/wiki/Smith%E2%80%93Waterman_algorithm>
- **OpenTimelineIO CMX 3600 Adapter Specification:** <https://opentimelineio.readthedocs.io/en/v0.15/api/python/opentimelineio.adapters.cmx_3600.html>
- **Apple Final Cut Pro Release Notes (FCPXML 1.14):** <https://support.apple.com/en-in/102825>
- **HDR10+ (SMPTE ST 2094-40) Overview:** <https://en.wikipedia.org/wiki/HDR10+>

---

## Detailed Task Breakdown (`M22.1`–`M22.7`)

### M22.1 — ASC CDL v1.2 + ACES Reference Gamut Compression (`capstudio-shaders`)
- **Files:**
  - `crates/capstudio-shaders/src/asc_cdl_rgc.rs` (`< 450 LOC`)
  - `crates/capstudio-shaders/src/wgsl/asc_cdl_rgc.wgsl`
  - `crates/capstudio-shaders/tests/asc_cdl_rgc_e2e.rs`
- **Mathematical Contract:**
  - **ASC CDL v1.2:** For each RGB channel $c \in \{R, G, B\}$:
    $$v_c = \max(0, c \cdot s_c + o_c)^{p_c}$$
    followed by Rec.709 luma saturation:
    $$L = 0.2126 \, v_R + 0.7152 \, v_G + 0.0722 \, v_B, \quad v'_c = L + \text{sat} \cdot (v_c - L)$$
  - **ACES RGC (Reference Gamut Compression):** Achromatic anchor $A = \max(R, G, B)$ (guarded for $A \le \epsilon$), normalized distance $d_c = (A - c) / |A|$, piecewise hyperbolic compression above threshold $t_c$ toward limit $l_c$ with power $p$, plus exact inverse mode for round-trip verification.
- **Fail-Closed Invariants:** Reject `NaN`/`Inf`, `slope < 0`, `power <= 0`, `saturation < 0`, invalid RGC threshold/limit (`t <= 0`, `t >= 1`, `l <= 1`), or empty/oversized pixel buffers.
- **C-ABI Target (`M22.6`):** `#77` `capstudio_asc_cdl_rgc_json`.

### M22.2 — 8-DoF Planar Homography & Perspective Corner-Pin Tracker (`capstudio-vfx`)
- **Files:**
  - `crates/capstudio-vfx/src/planar_homography.rs` (`< 450 LOC`)
  - `crates/capstudio-vfx/tests/planar_homography_e2e.rs`
- **Mathematical Contract:**
  - Hartley isotropic point normalization (centroid to origin, mean distance $\sqrt{2}$) for numerical stability.
  - Normalized 4-point DLT solving the $8 \times 8$ linear system via Gaussian elimination with partial pivoting (zero external linear algebra crates).
  - Deterministic PCG32 RANSAC loop (`seed` parameter) minimizing symmetric transfer error, followed by inlier refinement and bilinear perspective corner-pin warp.
- **Fail-Closed Invariants:** Require $\ge 4$ non-collinear finite correspondences, reject singular/degenerate homographies ($|\det(H)| < 10^{-9}$), cap iteration count (`<= 2048`), and reject non-finite coordinates.
- **C-ABI Target (`M22.6`):** `#78` `capstudio_planar_homography_json`.

### M22.3 — First-Order Ambisonics (AmbiX ACN/SN3D) Spatial Audio Engine (`capstudio-audio`)
- **Files:**
  - `crates/capstudio-audio/src/ambisonics_foa.rs` (`< 450 LOC`)
  - `crates/capstudio-audio/tests/ambisonics_foa_e2e.rs`
- **Mathematical Contract:**
  - **AmbiX ACN/SN3D 4-Channel Encoding:** Channel order `[W, Y, Z, X]` with SN3D gains:
    $$W = 1, \quad Y = \sin\theta \cos\phi, \quad Z = \sin\phi, \quad X = \cos\theta \cos\phi$$
    (azimuth $\theta$, elevation $\phi$, distance attenuation clamped to safe floor).
  - **SO(3) 3D Rotation:** Exact $3 \times 3$ rotation matrix applied to `(X, Y, Z)` leaving omnidirectional `W` invariant (energy-preserving: $W^2 + X^2 + Y^2 + Z^2$ constant within `1e-5`).
  - **Binaural / Stereo Decoder:** Cardioid/virtual-microphone stereo fold-down (`L`, `R`) with ITD/ILD shelf approximation and finite sample clamping.
- **Fail-Closed Invariants:** Reject empty audio, mismatched channel lengths, `sample_rate == 0`, non-finite angles/samples, or excessive frame lengths.
- **C-ABI Target (`M22.6`):** `#79` `capstudio_ambisonics_foa_json`.

### M22.4 — Script-to-Timeline Auto-Assembly Aligner (`capstudio-timeline`)
- **Files:**
  - `crates/capstudio-timeline/src/script_align.rs` (`< 450 LOC`)
  - `crates/capstudio-timeline/tests/script_align_e2e.rs`
- **Mathematical Contract:**
  - Unicode-aware tokenization supporting both Latin (case-folded ASCII/Unicode) and Devanagari (`\u{0900}`–`\u{097F}`) script lines without stripping combining matras.
  - Smith–Waterman local sequence alignment DP over script lines vs. timestamped transcript tokens from multiple takes, producing deterministic coverage scores, edit distances, and best-take selection per script line.
  - Generates ordered, non-overlapping timeline assembly segments with optional handle padding (`pre_roll_ms`, `post_roll_ms`).
- **Fail-Closed Invariants:** Reject empty scripts/takes, negative/inverted timestamps (`end_ms <= start_ms`), and cap DP matrix cells (`<= 2_000_000`) to prevent OOM DoS.
- **C-ABI Target (`M22.6`):** `#80` `capstudio_script_to_timeline_json`.

### M22.5 — CMX 3600 EDL (ASC_SOP/SAT/M2) & Dynamic HDR10+ ST 2094-40 Metadata (`capstudio-interchange`, `capstudio-container`)
- **Files:**
  - `crates/capstudio-interchange/src/cmx3600_edl.rs` (`< 450 LOC`)
  - `crates/capstudio-container/src/hdr10plus_meta.rs` (`< 450 LOC`)
  - `crates/capstudio-interchange/tests/m22_interchange_hdr_e2e.rs`
- **Contract:**
  - **CMX 3600 EDL:** Parse and emit standard `TITLE:`, `FCM: NON-DROP FRAME` / `DROP FRAME`, numbered edit events (`001`..`999`), reel/track/cut/dissolve tokens, `* FROM CLIP NAME:`, `* ASC_SOP (r g b)(r g b)(r g b)`, `* ASC_SAT s`, and `M2` speed ramp lines, with lossless round-trip verification and FCPXML 1.14 metadata bridge helper.
  - **HDR10+ (SMPTE ST 2094-40):** Construct and validate ITU-T T.35 payload bytes (`country_code = 0xB5`, `terminal_provider_code = 0x003C`, `terminal_provider_oriented_code = 0x0001`, `application_identifier = 4`, `application_version = 1`), maxRGB percentiles, Bezier tone-mapping anchors, and peak luminance bounds.
- **Fail-Closed Invariants:** Reject malformed timecodes (`HH:MM:SS:FF`), inverted ranges, out-of-range HDR10+ luminance (`> 10000 nits` or `<= 0`), or invalid Bezier anchor counts (`> 15`).
- **C-ABI Target (`M22.6`):** `#81` `capstudio_edl_hdr10plus_json`.

### M22.6 — `81/81` Rust↔Flutter C-ABI Parity & 5 Liquid Glass M22 UI Cards
- **Rust Bridge (`crates/capstudio-bridge/`):**
  - `src/ffi_m22_pro.rs` (`< 450 LOC`) exporting `#77`–`#81`:
    - `#77` `capstudio_asc_cdl_rgc_json`
    - `#78` `capstudio_planar_homography_json`
    - `#79` `capstudio_ambisonics_foa_json`
    - `#80` `capstudio_script_to_timeline_json`
    - `#81` `capstudio_edl_hdr10plus_json`
  - Update `src/lib.rs`, `tests/ffi_all_44_symbols_audit.rs` (`76 -> 81`), and add `tests/ffi_m22_pro_e2e.rs`.
- **Flutter (`apps/capstudio_app/`):**
  - Update `capstudio_ffi_bindings.dart` (`81/81`), add `capstudio_ffi_models_m22.dart`, `capstudio_engine_m22_mixin.dart`, `capstudio_l10n_m22_strings.dart` (15+ keys × 12 locales incl. `ar` RTL & `hi`).
  - Add 5 Liquid Glass UI cards (`AscCdlRgcCard`, `PlanarHomographyCard`, `AmbisonicsFoaCard`, `ScriptToTimelineCard`, `EdlHdr10PlusCard`), wire into host tabs, and verify via `test/m22_pro_ffi_ui_4vp_test.dart` across `120x240`, `390x844`, `1024x768`, and `3840x2160` with `Semantics` and RTL checks.

### M22.7 — CLI M22 Parity, Golden QA & `dhat-heap` Zero-Leak Gates
- **CLI (`crates/capstudio-cli/`):** Add `src/m22_cmd.rs` (`< 450 LOC`) with subcommands (`m22-probe`, `edl-export`, `edl-verify`, `cdl-grade`, `foa-rotate`, `script-align`) and `tests/cli_m22_e2e.rs`.
- **QA (`crates/capstudio-qa/`):** Add `tests/m22_golden_gates_e2e.rs` and expand `tests/heap_leak_dhat.rs` to exercise all 5 M22 C-ABI symbols (`#77`–`#81`) asserting `curr_blocks == 0` and `curr_bytes == 0`.
- **Hygiene:** Confirm `0` source files `>= 470 LOC` and `capstudio-verify.sh --all` 100% green.
