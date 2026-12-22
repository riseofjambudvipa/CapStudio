# CapStudio Milestone 24 Research Blueprint — Next-Gen Pro NLE Engine (`M24.1`–`M24.7`)

**Target FFI Surface:** `86/86` → **`91/91`** panic-safe C-ABI symbols (`#87`–`#91`)  
**Governance:** Clean-Room `Apache-2.0`, Zero-GPL (`deny.toml`), `34/34` existing workspace crates, zero new external crates/packages, strictly `< 470 LOC`/file, zero `.unwrap()`/`.expect()` in production Rust, fail-closed on NaN/±Inf/bounds.  
**De-Duplication Verified:** Excludes all M1–M23 modules (Optical Flow M21.1, Ambisonics FOA M22.3, ACES RGC/CDL M22.1, AgX/PQ/HLG M16.3a, Film Emulation M19.1, Beat Sync M17.2, CMX 3600 EDL M22.5, GCC-PHAT M23.1, 3D `.cube` LUT/CIE M23.2, Gyro Stabilization M23.3, Dynamic EQ/De-Esser/STFT Isolate M23.4, Broadcast Captions M23.5).

---

## M24.1 — Brown-Conrady Lens Distortion / Undistortion & Auto-Crop (`#87` `capstudio_lens_distortion_json`)
- **Target Crate & Files:** `crates/capstudio-shaders/src/lens_distortion.rs`, `crates/capstudio-shaders/src/wgsl/lens_distortion.wgsl`, `crates/capstudio-shaders/tests/lens_distortion_e2e.rs`
- **Algorithm & Invariants:**
  - Radial (`k1, k2, k3`) + tangential (`p1, p2`) Brown-Conrady camera distortion model on normalized sensor coordinates (`r^2 = x^2 + y^2`).
  - Forward distort + iterative Gauss-Newton / fixed-point undistort with bilinear resampling and `auto_crop_black_borders` binary-search FOV zoom solver.
  - Matching `naga`-validated WGSL compute shader + CPU parity oracle.
- **Acceptance Gates:** `<= 1e-4` normalized coordinate roundtrip (`distort -> undistort`), `<= 1` LSB CPU↔WGSL parity, fail-closed on NaN/±Inf or divergent distortion coefficients.
- **References:**
  - [MetriCal Camera Models — Brown-Conrady](https://docs.tangramvision.com/metrical/16.1/calibration_models/cameras/)
  - [OpenCV Lens Distortion Model Reference](https://forum.opencv.org/t/opencv-lens-distortion-model/3703)

## M24.2 — Fast `O(N)` Guided Image Filter Matte Refiner (`#88` `capstudio_guided_matte_refine_json`)
- **Target Crate & Files:** `crates/capstudio-vfx/src/guided_filter_matte.rs`, `crates/capstudio-vfx/tests/guided_filter_matte_e2e.rs`
- **Algorithm & Invariants:**
  - Linear-time `O(N)` Guided Image Filter (He, Sun & Tang) using integral-image / sliding-window box sums (`radius`, regularization `eps`) to refine coarse alpha mattes against a luma/RGB guidance image without bilateral gradient-reversal halos.
  - Optional separable morphological erode/dilate pre-pass for fringe cleanup.
- **Acceptance Gates:** Runtime invariant to radius `r` (`O(N)`), output alpha strictly clamped `[0.0, 1.0]`, flat regions (`var << eps`) smoothed while high-variance edges align cleanly to guidance image (measured PSNR/SSIM improvement vs coarse matte).
- **References:**
  - [Guided Image Filtering — He, Sun & Tang (ECCV 2010 PDF)](https://people.csail.mit.edu/kaiming/publications/eccv10guidedfilter.pdf)
  - [Guided Image Filtering — ResearchGate](https://www.researchgate.net/publication/236228168_Guided_Image_Filtering)

## M24.3 — Phase-Locked STFT Phase Vocoder Time-Stretch & Pitch-Shift (`#89` `capstudio_phase_vocoder_stretch_json`)
- **Target Crate & Files:** `crates/capstudio-audio/src/phase_vocoder_stretch.rs`, `crates/capstudio-audio/tests/phase_vocoder_stretch_e2e.rs`
- **Algorithm & Invariants:**
  - Pure-Rust Radix-2 STFT (`N=1024`/`2048`, 75% overlap Hann OLA) Phase Vocoder with Laroche–Dolson (1999) peak-based identity phase locking for artifact-free time-stretching (`0.25x–4.0x`) and pitch-shifting (`-12..+12` semitones), pairing directly with M18.1 speed ramps.
  - Spectral-flux transient detector resets synthesis phase on sharp percussive onsets to eliminate transient smearing ("phasiness").
- **Acceptance Gates:** Fundamental frequency drift `< 0.5%` on pure sine stretch, zero NaN/±Inf/denormals (`|x| < 1e-24 => 0.0`), output sample count within `±1` hop of target ratio, peak bounded by input `+ 3 dB` soft clamp.
- **References:**
  - [Laroche & Dolson (1999) — New Phase-Vocoder Techniques for Pitch-Shifting, Harmonizing and Other Exotic Effects (PDF)](https://www.ee.columbia.edu/~dpwe/papers/LaroD99-pvoc.pdf)

## M24.4 — Picture-Lock Timeline Reconform / Change-List Diff (`#90` `capstudio_reconform_diff_json`)
- **Target Crate & Files:** `crates/capstudio-timeline/src/reconform_diff.rs`, `crates/capstudio-timeline/tests/reconform_diff_e2e.rs`
- **Algorithm & Invariants:**
  - Myers `O((N+M)D)` shortest-edit-script diff over canonical clip fingerprints (`source_id`, `src_in`, `src_out`, `track`).
  - Classifies structured post-production turnover deltas (`Unchanged`, `Insert`, `Delete`, `TrimIn`, `TrimOut`, `Move`, `SpeedChange`) for color/sound reconform workflows.
- **Acceptance Gates:** Minimal edit distance matching Myers `D`, bounded `max_events` fail-closed guard, deterministic event ordering, exact integer frame conservation (`old_duration + net_frame_delta == new_duration`).
- **References:**
  - [The Myers Diff Algorithm — Part 1 (James Coglan)](https://blog.jcoglan.com/2017/02/12/the-myers-diff-algorithm-part-1/)
  - [How Text Diff Works — Myers O(ND)](https://dev.to/snappy_tools/how-text-diff-works-the-myers-algorithm-explained-30f5)

## M24.5 — Broadcast Wave (`bext` v2) & Production Sound `iXML` Metadata Codec (`#91` `capstudio_bwf_ixml_meta_json`)
- **Target Crate & Files:** `crates/capstudio-interchange/src/bwf_ixml_meta.rs`, `crates/capstudio-interchange/tests/bwf_ixml_meta_e2e.rs`
- **Algorithm & Invariants:**
  - Pure-Rust RIFF/WAVE chunk scanner & emitter for Broadcast Wave Format `bext` v2 (`Description`, `Originator`, `TimeReference` 64-bit sample offset, origination date/time, UMID) + production sound `iXML` XML chunk (`SCENE`, `TAKE`, `TAPE`, `PROJECT`, `SPEED/TIMECODE_RATE`, polyphonic track names via existing `quick-xml`).
- **Acceptance Gates:** Byte-exact roundtrip for `bext` fixed offsets & `iXML` fields, fail-closed on truncated/oversized RIFF chunks or integer overflow.
- **References:**
  - [Broadcast Wave Format (EBU Tech 3285 summary)](https://en.wikipedia.org/wiki/Broadcast_Wave_Format)
  - [iXML Specification — Gallery UK](http://www.gallery.co.uk/ixml/introduction.html)
  - [Netflix Image & Sound Specs — BWAV + iXML](https://studiopartner.netflix.net/studio/spec-image-sound-mps)

## M24.6 — `91/91` Rust↔Flutter C-ABI FFI (`#87`–`#91`), 5 Liquid Glass M24 UI Cards & 12-Locale L10n/A11y
- **Rust:** `crates/capstudio-bridge/src/ffi_m24_pro.rs` (`#87`–`#91`), update `crates/capstudio-bridge/src/lib.rs`, `tests/ffi_all_44_symbols_audit.rs` (`91/91`), `tests/ffi_m24_pro_e2e.rs`.
- **Flutter:** `CapStudioFfiBindings` (`totalSymbolCount = 91`), `capstudio_ffi_models_m24.dart`, `capstudio_engine_m24_mixin.dart`, `capstudio_l10n_m24_strings.dart` (12 locales incl. `ar` RTL & `hi`), 5 responsive Liquid Glass M24 cards (`120x240`–`3840x2160` zero overflow), `test/m24_pro_ffi_ui_4vp_test.dart`.

## M24.7 — CLI M24 Parity, QA Golden & `dhat-heap` Zero-Leak Gate Expansion + `< 450 LOC` Hygiene
- **CLI:** `crates/capstudio-cli/src/m24_cmd.rs` (`m24-probe`, `reconform-diff`, `bwf-inspect`) + `tests/cli_m24_e2e.rs`.
- **QA:** `crates/capstudio-qa/tests/m24_golden_gates_e2e.rs` + expand `crates/capstudio-qa/tests/heap_leak_dhat.rs` (`curr_blocks == 0`, `curr_bytes == 0`).
- **Hygiene:** Keep every source file strictly `< 470 LOC` (target `< 450 LOC`), zero warnings, `capstudio-verify.sh --all` 100% green.
