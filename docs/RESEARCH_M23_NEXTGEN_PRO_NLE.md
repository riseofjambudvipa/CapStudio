# CapStudio Milestone 23 — Next-Gen Pro NLE Engineering Blueprint (`M23.1`–`M23.7`)

> Clean-Room `Apache-2.0`, Zero-GPL, Zero-New-External-Dependencies roadmap expanding CapStudio from `81/81` to **`86/86`** verified Rust↔Flutter C-ABI FFI symbols across `34/34` existing workspace crates.

## Scope & Governance Guardrails
- **License & Supply Chain**: Strict Clean-Room `Apache-2.0` / `MIT` / `BSD`. Zero new external crates (`crates.io`) or Dart packages (`pub.dev`), zero new workspace crates (`34/34`), zero GPL/LGPL/AGPL/CC-BY-NC dependencies.
- **Version Freeze**: Keep `0.1.0` (Rust) and `0.1.0+1` (Flutter) locked unless explicitly bumped.
- **File Hygiene**: Every source file strictly `< 470 LOC` (hard CI ceiling `< 500 LOC`), `SPDX-License-Identifier: Apache-2.0`, zero `.unwrap()`/`.expect()` in production Rust, zero hardcoded OS paths, zero stubs/hollow tests.

## Research-Grounded Subsystem Specifications

### `M23.1` — Multi-Cam Audio Sync Engine: GCC-PHAT + Parabolic Subsample Peak + Drift `ppm` (`#82`)
- **Crate / Module**: `crates/capstudio-audio/src/multicam_sync.rs` + `tests/multicam_sync_e2e.rs`
- **Algorithm**:
  1. Bandpass pre-filter (`300–5000 Hz`) on reference and target tracks to reject low-frequency HVAC rumble and high-frequency hiss.
  2. Radix-2 FFT Generalized Cross-Correlation with Phase Transform (GCC-PHAT) weighting (`X · conj(Y) / max(|X · conj(Y)|, eps)`).
  3. 3-point parabolic subsample peak interpolation around the discrete lag maximum for sub-millisecond alignment accuracy.
  4. Peak-to-Sidelobe Ratio (PSR) confidence scoring (`>= 6.0` accepted; low-confidence/silent tracks fail closed).
  5. Multi-window OLS + MAD-robust outlier-rejected clock drift estimation in parts-per-million (`ppm`) for long multi-camera recordings.
- **Primary References**:
  - GCC-PHAT acoustic time-delay estimation & robustness: https://arxiv.org/html/2509.16926v1
  - Multi-cam audio sync & clock drift workflow notes (Mar 2026): https://forum.blackmagicdesign.com/viewtopic.php?f=33&t=234352

### `M23.2` — 3D LUT Tetrahedral `.cube` Parser/Exporter + CIE 1931 `xy` / CIE 1976 `u'v'` Chromaticity Scope (`#83`)
- **Crate / Module**: `crates/capstudio-shaders/src/lut_cube_cie.rs` + `src/wgsl/lut_tetrahedral_cie.wgsl` + `tests/lut_cube_cie_e2e.rs`
- **Algorithm**:
  1. Bidirectional Adobe `.cube` v1.0 parser and serializer supporting both 1D (`2..=4096`) and 3D (`2..=256`, bounded for mobile RAM) LUTs, `TITLE`, `DOMAIN_MIN`, and `DOMAIN_MAX` directives with fail-closed validation.
  2. 6-tetrahedra simplex interpolation guaranteeing exact neutral-axis monotonicity and `<= 1e-5` CPU↔WGSL parity (`naga`-validated compute shader).
  3. CIE 1931 `xy` and CIE 1976 `u'v'` chromaticity density histogram (`64×64` normalized grid) + Rec.709 / Display-P3 / Rec.2020 gamut boundary violation counter.
- **Primary References**:
  - Adobe Cube LUT Specification v1.0: https://kono.phpage.fr/images/a/a1/Adobe-cube-lut-specification-1.0.pdf
  - Tetrahedral interpolation & color-pipeline accuracy: https://arxiv.org/html/2610.00203v1
  - OpenColorIO 2.4 Release Notes: https://opencolorio.readthedocs.io/en/latest/releases/ocio_2_4.html
  - ITU-R BT.2100-3 (02/2025): https://www.itu.int/dms_pubrec/itu-r/rec/bt/R-REC-BT.2100-3-202502-I!!PDF-E.pdf

### `M23.3` — Gyro/MV Quaternion Video Stabilization & Rolling-Shutter Deskew (`#84`)
- **Crate / Module**: `crates/capstudio-vfx/src/gyro_stabilize.rs` + `tests/gyro_stabilize_e2e.rs`
- **Algorithm**:
  1. Unit-quaternion orientation integration from gyroscope/motion-vector angular velocity samples with hemisphere continuity alignment (`dot(q_prev, q_curr) < 0 => -q_curr`).
  2. Dual camera-path smoothers: Savitzky-Golay polynomial filter (`p ∈ {2, 4}`) and L1–L2 Iteratively Reweighted Least Squares (IRLS) cinema tripod/pan-lock smoother.
  3. Per-scanline rolling-shutter SLERP deskew across frame readout duration (`readout_ms`).
  4. Binary-search crop-aware auto-zoom solver enforcing a strict `max_zoom` ceiling (fail-closed if stabilization exceeds allowed crop).
- **Primary References**:
  - Rolling-shutter & gyro-assisted video stabilization (Jul 2025): https://pmc.ncbi.nlm.nih.gov/articles/PMC12292680/
  - Savitzky-Golay smoothing formulation: https://cinc.org/archives/2005/pdf/0763.pdf
  - Camera stabilization literature index: https://github.com/yourwanghao/awesome-camera-stabilization

### `M23.4` — Broadcast Dialogue Isolation + Parametric Dynamic EQ + Split-Band De-Esser (`#85`)
- **Crate / Module**: `crates/capstudio-audio/src/dynamic_eq_isolate.rs` + `tests/dynamic_eq_isolate_e2e.rs`
- **Algorithm**:
  1. Transposed Direct Form II (`f64` state) RBJ biquad parametric Dynamic EQ bands driven by per-band RMS sidechain envelope followers (`attack_ms`, `release_ms`, `threshold_db`, `max_cut_db`).
  2. Split-band sibilance-ratio De-Esser (`4.5–9.0 kHz` band vs. broadband energy) preventing dulling on non-sibilant transients.
  3. STFT (`N = 1024`, 75% Hann overlap-add) Berouti over-subtraction dialogue/stem isolation with spectral floor `beta >= 0.005` and explicit denormal flushing.
- **Primary References**:
  - W3C Audio EQ Cookbook (RBJ Biquads): https://www.w3.org/TR/audio-eq-cookbook/
  - Berouti spectral subtraction reference: https://github.com/audiojs/denoise

### `M23.5` — Broadcast Caption Compliance (CEA-608/708, EBU-TT-D/TTML2, Netflix Timing) & Multi-Script Shaping Guard (`#86`)
- **Crate / Module**: `crates/capstudio-interchange/src/caption_compliance.rs` + `tests/caption_compliance_e2e.rs`
- **Algorithm**:
  1. Multi-standard subtitle validator & auto-fixer covering CEA-608 (`32` chars/line), CEA-708 (`42` chars/line), EBU-TT-D / W3C TTML2, and Netflix Timed Text rules (`20f` min duration, `2f` min gap, `0.5 s` shot-change snap, `3–11f` gap closure at `24 fps`, CPS ceiling).
  2. Unicode UAX #29 Devanagari grapheme-cluster / virama (`\u{094D}`) / dependent-matra line-break guard ensuring zero broken Hindi conjuncts across wrapped lines.
  3. Unicode UAX #9 Arabic BiDi isolate (`FSI`/`PDI`) & mixed-script punctuation safety guard.
- **Primary References**:
  - Netflix Timed Text Style Guide — Subtitle Timing Guidelines: https://partnerhelp.netflixstudios.com/hc/en-us/articles/360051554394-Timed-Text-Style-Guide-Subtitle-Timing-Guidelines
  - W3C TTML2 Recommendation: https://www.w3.org/TR/2018/REC-ttml2-20181108/
  - W3C DAPT (Dubbing and Audio Description Profiles): https://www.w3.org/TR/dapt/
  - Unicode UAX #29 (Text Segmentation): http://www.unicode.org/reports/tr29/
  - Unicode UAX #9 (Bidirectional Algorithm): http://www.unicode.org/reports/tr9/
  - OpenTimelineIO Package Index: https://pypi.org/project/OpenTimelineIO/

### `M23.6` — `86/86` Rust↔Flutter C-ABI FFI Surface (`#82–#86`), 5 Liquid Glass M23 UI Cards & 12-Locale L10n/A11y
- **Rust (`crates/capstudio-bridge/src/ffi_m23_pro.rs`)**: Export `#82` `capstudio_multicam_sync_json`, `#83` `capstudio_lut_cube_cie_json`, `#84` `capstudio_gyro_stabilize_json`, `#85` `capstudio_dynamic_eq_isolate_json`, `#86` `capstudio_caption_compliance_json`.
- **Flutter (`apps/capstudio_app`)**: Bind `86/86` symbols in `CapStudioFfiBindings` + `capstudio_ffi_models_m23.dart` + `capstudio_engine_m23_mixin.dart` + `capstudio_l10n_m23_strings.dart` (12 locales incl. `ar` RTL & `hi`), build 5 Liquid Glass UI cards verified across `120x240`–`4K`.

### `M23.7` — CLI M23 Parity, QA Golden & `dhat-heap` Zero-Leak Gate Expansion + `< 450 LOC` Hygiene
- **CLI (`crates/capstudio-cli/src/m23_cmd.rs`)**: Add `m23-probe`, `lut-verify`, and `caption-audit` headless subcommands with live E2E tests.
- **QA (`crates/capstudio-qa`)**: Add `tests/m23_golden_gates_e2e.rs` and expand `tests/heap_leak_dhat.rs` (`curr_blocks == 0`, `curr_bytes == 0`), keeping all repo source files strictly `< 470 LOC`.
