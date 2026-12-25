<!-- SPDX-License-Identifier: Apache-2.0 -->

# Milestone 27 — Next-Gen Pro NLE Finishing, Tracking, Broadcast True-Peak & Spatial ADM BWF Architecture

## 1. Executive Summary

Milestone 27 (`M27.1`–`M27.7`) closes five high-impact professional post-production gaps in CapStudio (`0.1.0`, `34/34` crates, zero new external dependencies, Clean-Room `Apache-2.0`, Zero-GPL):

| Task | Crate / App | Capability | Core Standard / Reference |
| --- | --- | --- | --- |
| `M27.1` | `capstudio-shaders` | Physical Anamorphic Bloom, Threshold Glow & Directional Shutter Motion Blur | Rec.709 linear light, $C^1$ quadratic soft-knee, WGSL compute (`naga` validated) |
| `M27.2` | `capstudio-vfx` | Kalman-Filtered Multi-Object Bounding-Box Tracker & Privacy Blur / Callout Pinning | 8-state constant-velocity Kalman (Joseph form) + IoU & 16-bin luma Bhattacharyya matching |
| `M27.3` | `capstudio-audio` | 4× Oversampled Polyphase FIR Lookahead True-Peak Brickwall Limiter | ITU-R BS.1770-5 (48-tap Kaiser polyphase FIR, $O(N)$ monotonic lookahead) |
| `M27.4` | `capstudio-timeline` | Ripple-Linked Multi-Track Markers, Spanned Regions & YouTube/Podcast Chapters | Exact rational timebase (zero NTSC drift), 6-case region ripple semantics |
| `M27.5` | `capstudio-interchange` | Spatial Audio ADM BWF (`axml` + `chna`) Validator & Generator | ITU-R BS.2076 / EBU Tech 3364, XXE-hardened fail-closed RIFF/WAVE roundtrip |
| `M27.6` | `capstudio-bridge` + `capstudio_app` | C-ABI FFI `#102`–`#106` (`106/106`) + 5 Liquid Glass UI Cards + 12-Locale L10n | Zero-leak C-ABI + 4-viewport Flutter responsive QA (`120×240` to `1920×1080`) |
| `M27.7` | `capstudio-cli` + `capstudio-qa` | 5 Live CLI Subcommands + Golden E2E Gates + `dhat-heap` Zero-Leak Gate | Live binary smoke + `curr_blocks == 0` heap verification |

---

## 2. Subsystem Technical Specifications

### 2.1 `M27.1` — Physical Anamorphic Bloom & Directional Shutter Motion Blur (`capstudio-shaders`)
- **Pipeline**:
  1. Exact 0-LSB identity fast-path when `intensity == 0.0 && shutter_length_px == 0.0`.
  2. sRGB-to-linear decode (reusing `color_wheels_math::srgb_to_linear_f32`).
  3. Rec.709 luminance extraction ($Y = 0.2126R + 0.7152G + 0.0722B$) with $C^1$-continuous quadratic soft-knee threshold (`threshold`, `knee`).
  4. Separable 1D Gaussian horizontal anamorphic streak (`offset = round(k * anamorphic_ratio)`, unit-energy normalized weights) followed by vertical 1D Gaussian pass.
  5. Linear additive tint composite (`tint_rgb * intensity`) + centered symmetric directional linear shutter motion blur ($t_i = i/(N-1) - 0.5$, clamped bilinear sampling) + linear-to-sRGB encode with alpha preserved.
- **GPU Parity**: `src/wgsl/bloom_motion_blur.wgsl` uses `@group(0) @binding(0..2)`, `@compute @workgroup_size(16, 16, 1)`, and integer-coordinate `textureLoad` so `naga` passes `ValidationFlags::all()` under `Capabilities::empty()`. CPU↔WGSL parity within `<= 1` LSB.

### 2.2 `M27.2` — Kalman-Filtered Multi-Object Tracker & Privacy Blur (`capstudio-vfx`)
- **State Model**: Pure `f64` 8-state constant-velocity Kalman filter $[c_x, c_y, w, h, v_x, v_y, v_w, v_h]^T$ with 4×4 Gauss-Jordan innovation inversion (partial pivoting, singularity threshold `1e-12`) and Joseph-form covariance update $P = (I - KH)P(I - KH)^T + KRK^T$ plus explicit symmetrization.
- **Association**: Combined IoU + 16-bin luma histogram Bhattacharyya coefficient ($\rho = \sum \sqrt{p_b q_b}$) with deterministic sorted greedy assignment `(-score, track_id, det_idx)` and occlusion coasting (`Tentative` -> `Confirmed` -> `Lost`).
- **Privacy Blur & Callout Pinning**: `PrivacyBlurMode::{Pixelate, BoxBlur}` with inner-feather containment (pixels outside bounding box 100% untouched; interior variance reduced `> 80%`) and `export_callout_anchors` for UI/overlay pinning.

### 2.3 `M27.3` — ITU-R BS.1770-5 4× Oversampled True-Peak Limiter (`capstudio-audio`)
- **Oversampled Detector**: 4-phase, 12-taps-per-phase (48 total) Kaiser ($\beta = 6.0$) polyphase FIR filter with per-phase DC unity normalization and symmetric phase impulse responses, stereo/multichannel linked.
- **Lookahead Envelope**: $O(N)$ monotonic `VecDeque` sliding-window minimum over the lookahead window (`0.5–10.0 ms`, default `2.0 ms`) smoothed by a causal moving-average attack ramp and dual-stage program-dependent release (`fast_release_ms` / `slow_release_ms`) with denormal flush (`|v| < 1e-24 => 0.0`).
- **Broadcast Compliance**: Suppresses `fs/4` `45°`-phase `+3.01 dBTP` inter-sample-peak sine waves to `<= ceiling_dbtp + 0.05 dB` (cross-checked against `ebur128`) while remaining bit-transparent (`samples_attenuated == 0`) on `-12 dBFS` audio.

### 2.4 `M27.4` — Ripple-Linked Multi-Track Markers & YouTube/Podcast Chapters (`capstudio-timeline`)
- **Data Model**: `MarkerTrack` (`BTreeMap<String, TimelineMarker>`) embedded on `TimelineSnapshot` (`#[serde(default)]`) with 8 `MarkerColor`s, 5 `MarkerCategory` variants, `MarkerStatus::{Open, Resolved}`, point or spanned durations, and `MAX_MARKERS = 4_096`.
- **Ripple Semantics**: Exact rational arithmetic (zero NTSC `24000/1001`–`60000/1001` drift across 100+ edits) covering all 6 spanned-region overlap cases on ripple delete, integrated with `TimelineEngine` atomic Undo/Redo.
- **Chapter Export**: Strict YouTube chapter validation (`00:00` start, `>= 10s` spacing, `>= 3` chapters, integer `MM:SS`/`HH:MM:SS`), plus CSV and EDL note exporters.

### 2.5 `M27.5` — ITU-R BS.2076 ADM BWF (`axml` + `chna`) Validator & Generator (`capstudio-interchange`)
- **Binary `chna` Chunk**: 4-byte header (`numTracks`, `numUIDs`) + 40-byte `AdmAudioId` records (`trackIndex` u16 LE, 12B `ATU_xxxxxxxx`, 14B `AT_xxxxxxxx_xx`, 11B `AP_xxxxxxxx`, 1B `0x00` pad), capped at `MAX_CHNA_UIDS = 4_096`.
- **XML `axml` & RIFF/WAVE**: Full `AdmDocument` serializer/parser with strict fail-closed security (`MAX_ADM_XML_BYTES = 16 MiB`, `MAX_ADM_XML_DEPTH = 32`, rejecting `<!DOCTYPE`, `<!ENTITY`, NUL bytes, and malformed tags), odd-byte RIFF chunk padding, referential integrity validation (`chna` ↔ `axml`), and 3 built-in presets (`5.1 DirectSpeakers`, `7.1.4 Atmos + Object`, `HOA AmbiX`).

---

## 3. C-ABI Surface (`101/101` → `106/106`) & Quality Gates

- `#102` `capstudio_anamorphic_glow_blur_json`
- `#103` `capstudio_kalman_box_track_json`
- `#104` `capstudio_true_peak_limiter_json`
- `#105` `capstudio_marker_chapter_sync_json`
- `#106` `capstudio_adm_bwf_validate_json`

All modules enforce `< 470 LOC` per source file, `SPDX-License-Identifier: Apache-2.0`, `#![deny(clippy::all)]`, `#![deny(missing_docs)]`, zero `.unwrap()`/`.expect()` in production code, zero `dhat-heap` leaks (`curr_blocks == 0`), and 4-viewport Flutter UI coverage (`120×240`, `360×640`, `768×1024`, `1920×1080`) across all 12 locales including `ar` RTL.
