# CapStudio Milestone 25 Research Blueprint — Next-Gen Pro NLE Engine (`M25.1`–`M25.7`)

**Target FFI Surface:** `91/91` → **`96/96`** panic-safe C-ABI symbols (`#92`–`#96`)  
**Governance:** Clean-Room `Apache-2.0`, Zero-GPL (`deny.toml`), **`34/34` existing workspace crates** (zero new crates), **zero new external dependencies**, strictly `< 470 LOC`/file (target `< 450 LOC`), zero `.unwrap()`/`.expect()` in production Rust, fail-closed on NaN/±Inf/bounds.  
**De-Duplication Verified:** Checked against `docs/MASTER_BUILD_PLAN.md` (M1–M24), `docs/RESEARCH_M24_NEXTGEN_PRO_NLE.md`, and live `src/` listings of all 5 target crates.

## M25.1 — Periodic Cubic Spline Hue/Sat/Lum Grading Curves (`#92` `capstudio_hue_curves_grade_json`)
- **Target Crate & Files:** `crates/capstudio-shaders/src/hue_curves_grade.rs`, `crates/capstudio-shaders/src/hue_curves_spline.rs`, `crates/capstudio-shaders/src/wgsl/hue_curves_grade.wgsl`, `crates/capstudio-shaders/tests/hue_curves_grade_e2e.rs`
- **Dependencies Reused:** `naga = "31"`, `serde`, `thiserror` (zero new deps).
- **Algorithm & Invariants:**
  - Implements 6 pro colorist grading curves (`HueVsHue`, `HueVsSat`, `HueVsLum`, `LumVsSat`, `SatVsSat`, `SatVsLum`) in consistent cylindrical HSL space with **C2-continuous periodic (cyclic) natural cubic splines** (Sherman–Morrison tridiagonal solver) for `HueVs*` (`x ∈ [0, 1)` wrapping mod 1) and clamped natural cubic splines for `LumVs*` / `SatVs*` (`x ∈ [0, 1]`).
  - Bakes each curve into a `256`-sample `f32` LUT array for branch-free `O(1)` linear interpolation in `naga`-validated `8×8` WGSL compute shaders, paired with a deterministic CPU parity oracle.
  - Neutral flat curve is an exact bit-preserving identity pass; achromatic pixels (`S < eps`) bypass `HueVs*` rotation.
- **Acceptance Gates:** Identity curve `max |out - in| == 0` LSB across SDR `RGBA8`; periodic wrap continuity `|f(0.0) - f(1.0)| <= 1e-5` & `|f'(0.0) - f'(1.0)| <= 1e-4`; `<= 1` LSB CPU↔WGSL parity; fail-closed on `< 2` or `> 64` knots, duplicate `x`, non-finite inputs, or `8K+` frame dimensions.
- **Reference:** [Blackmagic Design — DaVinci Resolve Beginner's Guide (Hue vs Hue / Hue vs Sat Curves)](https://documents.blackmagicdesign.com/UserManuals/DaVinci-Resolve-16-Beginners-Guide.pdf)

## M25.2 — Roto Cubic Bézier Spline & Feathered Mask Rasterizer (`#93` `capstudio_roto_bezier_mask_json`)
- **Target Crate & Files:** `crates/capstudio-vfx/src/roto_bezier_mask.rs`, `crates/capstudio-vfx/src/roto_bezier_sdf.rs`, `crates/capstudio-vfx/tests/roto_bezier_mask_e2e.rs`
- **Dependencies Reused:** `serde`, `thiserror` (zero new deps).
- **Algorithm & Invariants:**
  - Closed multi-subpath cubic Bézier rotoscoping shape evaluator with De Casteljau flatness-adaptive subdivision, per-vertex corner/smooth tangent flags, and keyframed `Affine2D` / `3×3` homography transform binding (interoperable with `motion_tracker` and `planar_homography`).
  - Supports `NonZero` and `EvenOdd` winding fill rules (W3C SVG 2), exact point-to-polyline signed distance for variable inner/outer feather ramps, mask inversion, and boolean combine modes (`Add`, `Subtract`, `Intersect`).
  - Bounded `max_vertices`, `max_subpaths`, `max_subdivision_depth`, and `8K` raster dimension guards.
- **Acceptance Gates:** `100%` interior/exterior winding parity for convex, concave, self-intersecting (`EvenOdd` vs `NonZero`), and hole-cutout shapes; monotonic feather alpha strictly in `[0.0, 1.0]`; rigid transform preserves mask area within `±0.5%`; fail-closed on `< 2` vertices, NaN/±Inf, singular homography, or exceeded caps.
- **References:** [W3C SVG 2 Painting](https://www.w3.org/TR/SVG2/painting.html), [MDN SVG Paths](https://developer.mozilla.org/en-US/docs/Web/SVG/Tutorials/SVG_from_scratch/Paths)

## M25.3 — True-Stereo 8-Line Householder FDN Reverb & Early Reflections (`#94` `capstudio_fdn_reverb_json`)
- **Target Crate & Files:** `crates/capstudio-audio/src/fdn_reverb.rs`, `crates/capstudio-audio/src/fdn_filters.rs`, `crates/capstudio-audio/tests/fdn_reverb_e2e.rs`
- **Dependencies Reused:** `serde`, `thiserror` (zero new deps).
- **Algorithm & Invariants:**
  - Clean-room 8-channel Feedback Delay Network (Jot 1991) using an orthogonal `8×8` Householder feedback matrix (`H = I - (2/N) 11ᵀ`, `O(N)` per sample) and mutually prime delay-line lengths scaled by room size and sample rate (`8_000..=192_000 Hz`).
  - Stereo tapped delay line early reflections + configurable pre-delay (`0..=250 ms`), per-line 1-pole absorption damping filters for independent low/high `RT60` (`0.1..=12.0 s`), gentle LFO delay-tap modulation, equal-power dry/wet mix, and denormal flush (`|x| < 1e-24 => 0.0`).
- **Acceptance Gates:** Measured Schroeder `T30`-extrapolated `RT60` within `±10%` across `0.5 s`, `1.5 s`, `3.0 s` presets; monotonic energy decay with zero NaN/±Inf/denormals; L/R late-tail decorrelation `< 0.35`; bit-exact dry passthrough at `wet = 0.0`.
- **References:** [Aalborg University FDN Thesis (Jot & Chaigne)](https://projekter.aau.dk/projekter/files/473675406/Thesis_Report___Soren_Vogg_Lyster.pdf), [Directional Feedback Delay Network](https://www.researchgate.net/publication/336835646_Directional_Feedback_Delay_Network)

## M25.4 — Multi-Version Take-Lane Comping & Audition Engine (`#95` `capstudio_take_comping_json`)
- **Target Crate & Files:** `crates/capstudio-timeline/src/take_comping.rs`, `crates/capstudio-timeline/tests/take_comping_e2e.rs`
- **Dependencies Reused:** `capstudio-api`, `serde`, `serde_json` (zero new deps).
- **Algorithm & Invariants:**
  - Models Auditions and Take Selectors / Stacked Take Lanes: `AuditionSlot` holds aligned candidate takes (`take_id`, `source_id`, `src_in`, `src_out`, `rating`, `notes`, `sync_offset`) with exact integer `RationalTime` bounds.
  - Non-destructive `active_take_id` switching, segmented comping with automatic equal-power audio crossfade hints at internal splice boundaries, handle-coverage validation, and atomic `commit_comp_to_commands` emitting grouped `TimelineCommand` edits for 1-click Undo/Redo.
- **Acceptance Gates:** Exact integer `RationalTime` conservation (`sum(seg.duration) == slot.duration`, zero gaps/overlaps); zero NTSC (`24000/1001`, `30000/1001`, `60000/1001`) drift across 100+ switch/comp operations; atomic Undo/Redo roundtrip; fail-closed on duplicate `take_id`, empty takes, or out-of-bounds ranges.
- **References:** [Apple Final Cut Pro Auditions](https://support.apple.com/guide/final-cut-pro/intro-to-auditions-verbbd3587d/mac), [DaVinci Resolve Reference Manual](https://documents.blackmagicdesign.com/UserManuals/DaVinci_Resolve_12_Reference_Manual.pdf)

## M25.5 — Avid Log Exchange (ALE) Dailies Metadata & ASC CDL Sidecar Codec (`#96` `capstudio_ale_dailies_json`)
- **Target Crate & Files:** `crates/capstudio-interchange/src/ale_dailies_codec.rs`, `crates/capstudio-interchange/tests/ale_dailies_codec_e2e.rs`
- **Dependencies Reused:** `serde`, `serde_json`, `thiserror` (zero new deps).
- **Algorithm & Invariants:**
  - Pure-Rust tab-delimited `.ale` parser and writer handling `Heading`, `Column`, and `Data` sections, preserving custom dailies columns and order.
  - Typed extraction/validation for dailies fields (`Name`, `Tracks`, `Start`, `End`, `Tape`, `Scene`, `Take`, `Shoot Date`, `Sound Roll`, `UNC`) plus embedded `ASC_SOP` `((r g b)(r g b)(r g b))` and `ASC_SAT` grading metadata.
  - CRLF/LF normalization, UTF-8 BOM stripping, path/control-character sanitization, and bounded row/column/byte ceilings.
- **Acceptance Gates:** Lossless `parse -> emit -> parse` roundtrip preserving headings, columns, SMPTE timecodes, and `ASC_SOP`/`ASC_SAT` within `<= 1e-6`; fail-closed on missing `FIELD_DELIM`, column/data width mismatch, non-finite CDL values, invalid SMPTE timecode, or oversized inputs.
- **References:** [Avid Media Composer v2026.x Editing Guide](https://resources.avid.com/SupportFiles/attach/Media_Composer/2026/Media_Composer_v2026.x_Editing_Guide.pdf), [Avid Metadata Logging & Tracking](http://www.jobterburg.nl/Publications/avid_metadata_wpv2.pdf)

## M25.6 — `96/96` Rust↔Flutter C-ABI FFI (`#92`–`#96`), 5 Liquid Glass M25 UI Cards & 12-Locale L10n/RTL/A11y
- **Rust:** `crates/capstudio-bridge/src/ffi_m25_pro.rs` (`#92`–`#96`), `crates/capstudio-bridge/src/lib.rs`, `tests/ffi_all_44_symbols_audit.rs` (`96/96`), `tests/ffi_m25_pro_e2e.rs`.
- **Flutter:** `CapStudioFfiBindings` (`96`), `capstudio_ffi_models_m25.dart`, `capstudio_engine_m25_mixin.dart`, `capstudio_l10n_m25_strings.dart` (12 locales incl. `ar` RTL & `hi`), 5 responsive Liquid Glass cards (`HueCurvesGradeCard`, `RotoBezierMaskCard`, `FdnReverbCard`, `TakeCompingCard`, `AleDailiesCard`) with `Semantics`, and `test/m25_pro_ffi_ui_4vp_test.dart`.

## M25.7 — CLI M25 Parity, QA Golden & `dhat-heap` Zero-Leak Gates + `< 450 LOC` Hygiene
- **CLI:** `crates/capstudio-cli/src/m25_cmd.rs` (`m25-probe`, `ale-inspect`, `ale-roundtrip`, `hue-curves-eval`) + `crates/capstudio-cli/tests/cli_m25_e2e.rs`.
- **QA:** `crates/capstudio-qa/tests/m25_golden_gates_e2e.rs` + expand `crates/capstudio-qa/tests/heap_leak_dhat.rs` (`curr_blocks == 0`, `curr_bytes == 0`) + `< 470 LOC` (`< 450` target) hygiene.
