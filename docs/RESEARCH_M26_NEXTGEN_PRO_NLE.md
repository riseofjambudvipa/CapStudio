# CapStudio Milestone 26 Research Blueprint — Next-Gen Pro NLE Engine (`M26.1`–`M26.7`)

- **Target FFI Surface:** `96/96` → **`101/101`** panic-safe C-ABI symbols (`#97`–`#101`)
- **Governance:** Clean-Room `Apache-2.0`, Zero-GPL (`deny.toml`), **`34/34` existing workspace crates** (zero new crates), **zero new external dependencies** in `Cargo.lock`, strictly `< 470 LOC`/file (target `< 450 LOC`), zero `.unwrap()`/`.expect()` in production Rust, fail-closed on NaN/±Inf/bounds.
- **De-Duplication Verified:** Cross-checked against `docs/MASTER_BUILD_PLAN.md`, `docs/RESEARCH_M25_NEXTGEN_PRO_NLE.md`, and live `src/` listings of `capstudio-shaders`, `capstudio-vfx`, `capstudio-audio`, `capstudio-timeline`, and `capstudio-interchange`. None of `M26.1`–`M26.5` exist in `M1`–`M25`.

---

## M26.1 — Primary 3-Way LGG+Offset & Log S/M/H Color Wheels with Bradford/CAT16 White Balance & Pivot (`#97`)
- **Target Crate & Files:** `crates/capstudio-shaders/src/color_wheels_grade.rs`, `src/color_wheels_math.rs`, `src/wgsl/color_wheels_grade.wgsl`, `tests/color_wheels_grade_e2e.rs`
- **Dependencies Reused:** `naga 31`, `serde`, `thiserror` (zero new deps)
- **Algorithm & Invariants:**
  - Single-pass `O(1)`-per-pixel primary grading pipeline: IEC 61966-2-1 sRGB→Linear EOTF → precomputed `f64` `3×3` Chromatic Adaptation White Balance (`Kelvin ∈ [1700, 25000] K`, `Tint δ_uv ∈ [-0.05, +0.05]`, selectable **Bradford** or **CAT16** cone matrix against D65) → Primary 3-Way Lift/Gamma/Gain/Offset (`c₃ = gain * (max(c₁ + offset, 0) + lift * (1 - max(c₁ + offset, 0)))`, `c₄ = pow(max(c₃, 0), 1/gamma)`) → Pivot-centered Contrast (`Power` or `Linear`, `pivot ∈ [0.05, 0.95]`) → Log Shadows/Midtones/Highlights wheels with smooth partition-of-unity zone weights (`w_shd + w_mid + w_hlt = 1.0`, `low_range < high_range - 0.05`) → luma-preserving Saturation → sRGB OETF.
  - `@workgroup_size(16, 16, 1)` WGSL compute shader validated in `naga` with zero dynamic indexing/loops.
- **Acceptance Gates:** `validate_color_wheels_wgsl()` passes `naga` with zero errors; neutral identity produces exact `0 LSB` error; Bradford D65→A (`2856 K`) matrix matches reference within `<= 1e-4`; Log shadow boost shifts `Y=0.08` by `>= 0.12` while shifting `Y=0.85` by `< 1e-4`; pivot fixed-point stays within `<= 1 LSB`; fail-closed on NaN/±Inf, `gamma <= 0`, `low_range >= high_range`, and oversized/mismatched buffers (`<= 8192`).
- **Reference(s):** Bruce Lindbloom Chromatic Adaptation (Bradford/ASTM E308-01), Li et al. (2017) *CAM16/CAT16* (*Color Research & Application*), Academy S-2016-001 ACEScct.

## M26.2 — Telea Fast-Marching Method (FMM) Inpainting Inside Roto/Matte Masks (`#98`)
- **Target Crate & Files:** `crates/capstudio-vfx/src/telea_inpaint.rs`, `src/telea_fmm_ops.rs`, `tests/telea_inpaint_e2e.rs`
- **Dependencies Reused:** `serde`, `thiserror`, `std::collections::BinaryHeap` (zero new deps)
- **Algorithm & Invariants:**
  - Clean-room Telea (2004) Fast-Marching Method operating on tight ROI bounding box of mask `Ω` padded by `ε + 2` (`MAX_INPAINT_ROI_PIXELS = 4_194_304`, full 8K canvas allowed when ROI fits mobile RAM cap).
  - Direct bridge `inpaint_inside_roto_mask_rgba8()` consuming M25.2 `RotoMaskResult` / feathered alpha masks (`mask_threshold`, `mask_dilate_px ∈ [0, 8]`).
  - 4-quadrant upwind Eikonal solver (`|∇T| = 1`), deterministic `(T, y, x)` min-heap ordering, `dir · dst · lev` directional/distance/level-set weighting over `B_ε(p)` (`ε ∈ [1, 15]`), and first-order Taylor gradient extrapolation `I(q) + ∇I(q)·(p - q)` over `KNOWN` neighbors.
- **Acceptance Gates:** Solid-color hole fills to exact `L1 == 0.0`; smooth linear gradient 24×24 hole reconstructs at `PSNR >= 40.0 dB` (`mean_L1 <= 1.5 LSB`); thin 3 px wire across step edge achieves `PSNR >= 28.0 dB` and `boundary_continuity_L1 <= 4.0 LSB`; unmasked pixels remain bit-for-bit identical; `RotoMaskResult` E2E removes marker within `<= 3 LSB`; fail-closed on 100% mask, `ε == 0 || ε > 15`, oversized ROI, and mismatched buffers.
- **Reference(s):** A. Telea (2004), *An Image Inpainting Technique Based on the Fast Marching Method*, Journal of Graphics Tools 9(1):23–34.

## M26.3 — Broadcast Audio Restoration Suite: De-Click, De-Plosive, De-Clipper & 50/60 Hz Harmonic De-Hum (`#99`)
- **Target Crate & Files:** `crates/capstudio-audio/src/audio_restoration.rs`, `src/audio_restoration_dsp.rs`, `tests/audio_restoration_e2e.rs`
- **Dependencies Reused:** `serde`, `thiserror`, internal `m23_dsp::flush_denormal` (zero new deps)
- **Algorithm & Invariants:**
  - **50/60 Hz Harmonic De-Hum:** Cascaded TDF-II `f64` RBJ notch bank ($f_k = k \cdot f_0$, $k \le 12$, $f_k < 0.45 f_s$) with `flush_denormal` (`1e-24`) per sample.
  - **De-Plosive:** Sidechain low-band (`70 Hz`) vs. mid-band (`300–3000 Hz`) energy ratio detector smoothly engaging a 4th-order dynamic high-pass (`60–160 Hz`).
  - **AR/LPC De-Click:** Order-$p$ (`4..=32`, default `16`) Burg maximum-entropy AR estimator (`|k_m| < 1`), robust MAD residual threshold (`|e[n]| > λ · 1.4826 · MAD`), and Cholesky-solved Least-Squares AR (LSAR) gap interpolation with `+1e-9 I` Tikhonov ridge (`MAX_CLICK_RUN = 128`).
  - **De-Clipper:** Hard-plateau detection (`>= 2` samples at `|x| >= T_clip`) repaired via LSAR + C1 Hermite overshoot clamping (`<= +6 dB`) with finite headroom bounds `[-2.0, +2.0]`.
- **Acceptance Gates:** 50/100/150 Hz hum attenuated by `>= 40 dB` with `<= 0.25 dB` ripple at `1 kHz`; 20 synthetic impulses achieve `>= 18 dB` SNR improvement and `>= 95%` recall; hard-clipped `400 Hz` sine reduces THD by `>= 10 dB`; `65 Hz` plosive reduced `>= 12 dB` with `<= 0.5 dB` mid-band shift; fail-closed on NaN/±Inf, bad sample rate/channels/order, and long-burst DoS caps.
- **Reference(s):** R. Bristow-Johnson *Audio-EQ-Cookbook*; S. J. Godsill & P. J. W. Rayner, *Digital Audio Restoration* (Springer, 1998).

## M26.4 — Variable-BPM Tempo Map & Musical Grid Engine (`#100`)
- **Target Crate & Files:** `crates/capstudio-timeline/src/tempo_map.rs`, `src/tempo_map_ops.rs`, `tests/tempo_map_e2e.rs`
- **Dependencies Reused:** `capstudio-api` (`RationalTime`), `serde`, `serde_json` (zero new deps)
- **Algorithm & Invariants:**
  - Exact integer `PPQN = 960` ticks per quarter note and `bpm_micro: u64` (`BPM × 10^6`, `10.0..=999.0 BPM`) for zero-drift `i128` rational arithmetic on NTSC (`24000/1001`, `30000/1001`, `60000/1001`) timelines.
  - Supports **Step** (exact `i128` rational), **Linear** BPM ramp (analytic quadratic integral + Citardauq numerically stable inverse), and **Exponential** BPM ramp (closed-form log/exp integral, smooth degeneration when `B₁ ≈ B₀`), plus piecewise `TimeSignature` (`num ∈ [1, 64]`, `den ∈ {1,2,4,8,16,32}`) and `snap_time_to_grid` (`Bar`/`Beat`/`Half`/`Quarter`/`Eighth`/`Sixteenth`/`TripletEighth`/`TripletSixteenth`, `Nearest`/`Floor`/`Ceil`).
  - Integrated into `TimelineSnapshot` (`#[serde(default)]`) with atomic Undo/Redo `TempoMapCommand` transactions.
- **Acceptance Gates:** `10-hour` (`72_000` beats) constant-BPM NTSC `23.976`/`29.97` roundtrip has **exact `0` ticks and `0/1` s drift**; linear & exponential ramp roundtrips stay within `<= 1` tick; mixed `4/4 -> 7/8 -> 3/4` bar boundaries and triplets (`320` ticks) are exact; atomic Undo/Redo rollback is byte-identical; fail-closed on invalid BPM, bad denominator, duplicate/non-monotonic timestamps, and `>10_000` nodes.
- **Reference(s):** Exact rational timebase (`crates/capstudio-api/src/time.rs`); variable-tempo warp integral calculus (Aro).

## M26.5 — SMPTE ST 2067 IMF Package (`ASSETMAP` / `PKL` / `CPL`) Validator & Generator (`#101`)
- **Target Crate & Files:** `crates/capstudio-interchange/src/imf_package.rs`, `src/imf_xml.rs`, `tests/imf_package_e2e.rs`
- **Dependencies Reused:** `quick-xml 0.39`, workspace-locked `sha2 0.11` (zero new crates in `Cargo.lock`), clean-room FIPS 180-4 SHA-1 + Base64
- **Algorithm & Invariants:**
  - Full bidirectional `ASSETMAP.xml` (ST 429-9), `PKL.xml` (ST 429-8, SHA-1 + SHA-256), and `CPL.xml` (ST 2067-3 / ST 2067-2 / App #2E) XML parser, emitter, and cross-document integrity validator.
  - Enforces exact `i128` rational `Sequence` duration equality across every `Segment`, `0 <= EntryPoint <= IntrinsicDuration`, `0 < SourceDuration <= IntrinsicDuration - EntryPoint`, `TrackId` consistency, `Marker/Offset` bounds, and `urn:uuid` cross-references between `CPL`, `PKL`, and `ASSETMAP`.
  - Fail-closed security: explicit `<!DOCTYPE` / `<!ENTITY` XXE rejection, `16 MiB` XML cap, `32`-level nesting cap, `10_000` asset cap, and strict POSIX relative path guard rejecting `..`, leading `/`, `\`, drive letters, NUL bytes, and percent-encoded traversal.
- **Acceptance Gates:** Multi-segment `24000/1001` IMP (`MainImage`, 2× `MainAudio`, `Subtitles`, `Marker`) roundtrips losslessly with `0` issues; 1-bit essence tamper or 1-byte size change triggers exact `HashMismatch`/`SizeMismatch`; 1-sample sequence sync skew or OOB marker triggers exact ST 2067-3 error; XXE, depth-bomb, and 5 path-traversal payloads fail closed with `InterchangeError::ImfSecurity`.
- **Reference(s):** SMPTE ST 2067-2 / ST 2067-3 / ST 2067-21 (IMF), SMPTE ST 429-8 (PKL) / ST 429-9 (AssetMap), NIST FIPS 180-4.

## M26.6 — `101/101` Rust↔Flutter C-ABI FFI (`#97`–`#101`), 5 Liquid Glass M26 UI Cards & 12-Locale L10n/RTL/A11y
- **Rust:** `crates/capstudio-bridge/src/ffi_m26_pro.rs`, `src/lib.rs`, `tests/ffi_m26_pro_e2e.rs`, `tests/ffi_all_44_symbols_audit.rs` (`EXPECTED_C_ABI_SYMBOL_COUNT = 101`).
- **Flutter:** `capstudio_ffi_models_m26.dart`, `capstudio_engine_m26_mixin.dart`, `capstudio_l10n_m26_strings.dart` (×12 locales incl. `hi`/`ar` RTL), 5 Liquid Glass cards (`ColorWheelsGradeCard`, `TeleaInpaintCard`, `AudioRestorationCard`, `TempoMapGridCard`, `ImfPackageCard`) wired into `ProM7Inspector` tabs (`pro_m7_inspector_lutfx_tab.dart`, `pro_m7_inspector_audio_tab.dart`, `pro_m7_inspector_curves_reframe_tabs.dart`), plus `test/m26_pro_ffi_ui_4vp_test.dart` (`120x240`, `360x640`, `1920x1080`, `3840x2160` + `ar` RTL / `hi` Devanagari).

## M26.7 — CLI M26 Parity, QA Golden & `dhat-heap` Zero-Leak Gates + `< 470 LOC` Hygiene
- **CLI:** `crates/capstudio-cli/src/m26_cmd.rs` (`m26-probe`, `imf-validate`, `tempo-grid`) + `tests/cli_m26_e2e.rs`.
- **QA:** `crates/capstudio-qa/tests/m26_golden_gates_e2e.rs` (`5/5` golden gates), refactor `crates/capstudio-qa/tests/heap_leak_dhat.rs` (`460 LOC` hotspot → extract `heap_leak_cycles.rs` helper so all files stay `< 450 LOC`) and verify `M1–M26` `curr_blocks == 0, curr_bytes == 0`, plus `< 470 LOC` hygiene pass.
