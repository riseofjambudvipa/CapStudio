<!-- SPDX-License-Identifier: Apache-2.0 -->

# CapStudio Milestone 32–33 Research Dossier: Next-Gen Zero-GPL Pro-NLE & Creator Studio

**Date:** 2026-12-26  
**Baseline:** `HEAD 741717e` (`v0.1.0`, `34/34` crates, `124/124` C-ABI FFI symbols, `38` creator tools, `584/584` Flutter tests, `+230 Done / -1 Remaining`).  
**License Policy:** Strictly **Zero-GPL** (`Apache-2.0` / `MIT` / `BSD` / clean-room math; zero GPL/LGPL/AGPL/NC dependencies or models).

---

## 1. Codebase Gap Audit Summary (M26–M31 Parity Findings)

Static audit of `/home/spark/capstudio-monorepo` surfaced 4 concrete parity gaps closed in **Milestone 32**:

1. **Missing M31 CLI & QA Parity**: `crates/capstudio-cli/src/main.rs` stops at `m30_cmd` (no `m31_cmd.rs` / `m31-probe`); `crates/capstudio-qa/tests/` has no `dhat_m31_*` heap-leak gate wired into `.github/workflows/qa-gates.yml`; `crates/capstudio-bridge/tests/ffi_all_44_symbols_audit.rs` lists M30–M31 symbols in `inventory` (`124`) without runtime smoke calls in `ffi_audit_helpers/`.
2. **Orphaned / Unmounted Flutter UI Cards (`0` live callers in `lib/`)**:
   - `lib/features/content_tools/magic_erase_brush_canvas_card.dart` (M31)
   - `lib/features/content_tools/magic_erase_fx_card.dart` (M29)
   - `lib/features/content_tools/multi_roll_director_card.dart` (M29)
   - `lib/features/content_tools/story_studio_screen.dart` (M28)
   - `lib/features/content_tools/transitions_gallery_v2_card.dart` (M30)
   - `lib/features/content_tools/voice_foley_card.dart` (M30)
   - `lib/features/editor/widgets/m26_pro_cards.dart` (M26)
3. **Stale User-Visible L10n String**: `apps/capstudio_app/lib/core/l10n/capstudio_l10n.dart:239` still displays `'Search 24 creator tools...'` instead of the current tool count (`38 -> 42`).
4. **File-Size Watchlist (`450–459 LOC`)**: `0` files `>= 460 LOC`; `17` files sit in `450–459 LOC` (scheduled for `< 450 LOC` refactor in `M33.5`).

---

## 2. 2026 Pro-NLE / Creator Benchmark & Clean-Room Algorithms

| Track | Feature & Benchmark | Clean-Room Zero-GPL Algorithm | Quantitative QA Invariants | Target Crate |
|---|---|---|---|---|
| **M32.1** | **Split-Screen Before/After Wipe + Dual-Kawase Blur & Exposure Assist** (Resolve 20 Color Wipe, Time in Pixels False Color 3.0) | 5-tap downsample (`4` center + `4×1` corners `/8`) + 8-tap upsample (`4×1` axis `±2o` + `4×2` diag `±o` `/12`) Dual-Kawase pyramid (`N ∈ [1, 5]`); signed-distance angled wipe `d = dot(x - p0, n)` with `smoothstep(-0.5, 0.5, d)` + `1.5 px` AA divider; Rec.709 False Color & Zebra overlay with `preview_only` export guard | `0-LSB` exact identity at bypass / 100% Before; `naga 31` WGSL valid; CPU↔WGSL parity `<= 1 LSB`; export guard forbids overlay burn-in | `capstudio-shaders` |
| **M32.2** | **AI Eye-Contact Gaze Redirection & Elastic Liquify Warp** (CapCut Eye Contact, Descript Eye Contact) | Schaefer (2006) Moving Least Squares (MLS Similarity/Rigid) 2D mesh warp (`f_s(v) = (1/mu_s) sum p_hat_i A_i + p*`); pinned outer eyelid contour (`q_i == p_i`), iris shift clamped `<= 0.20x` inter-canthal width, Jacobian fold-over guard `J >= 0.05` via binary-search damping, blink/yaw bypass | `0-LSB` bit-exact identity outside eye ROI & during blinks/bypass; `det(J) >= 0.05` (zero fold-overs); stateless zero cumulative drift | `capstudio-vfx` |
| **M32.3** | **Pro Dialogue Auto-Leveler (AGC) + Breath/Click Suppressor + Room-Tone Matcher** (Descript Studio Sound, Resolve Fairlight AI Audio Assistant, Premiere Enhance Audio) | Exact 48 kHz ITU-R BS.1770-5 K-weighting biquad AGC (`[-18, +15 dB]`, speech-gate hysteresis `-52/-45 LUFS`, hold `250–500 ms`); `2.5–9 kHz` fast/slow ratio mouth-click suppressor (`< 15 ms`); unvoiced soft breath attenuator (`6–14 dB`); Hann-windowed autocorrelation + Levinson-Durbin AR(`p`) (`p ∈ [12, 24]`, `|k_m| <= 0.995`) room-tone synthesizer with raised-cosine splice | Integrated loudness within `±0.5 LU` of target; silence gain delta `<= +0.5 dB`; `0-LSB` bypass passthrough; AR filter strictly stable (`|k_m| <= 0.995`) | `capstudio-audio` |
| **M32.4** | **Smart Long-to-Short Viral Highlight Scorer & Rough-Cut Auto-Assembler** (OpusClip Virality Score, Submagic Magic Clips, Resolve IntelliScript) | Multi-modal deterministic score `w_j = clamp(0.35 H_j + 0.40 A_j + 0.25 B_j - 0.30 P_j, 0, 1) * phi(L)` (Hook + Acoustic RMS/Pitch + Shot-Boundary + Pause/Filler penalty + cold-start pronoun guard) + exact `O(N log N + N·K)` Weighted Interval Scheduling DP (`OPT(j, k)`) with cooldown gap `g_min` | `100%` bit-deterministic ranking & selection; zero overlapping segments; strict cooldown gap `>= g_min`; all cuts snapped to word/VAD boundaries | `capstudio-autopilot` |
| **M33.1** | **Elastic / Physics-Driven Kinetic Motion Graphics** (CapCut Pro, FCP Motion, Resolve Text+) | Closed-form damped harmonic oscillator `(stiffness, damping, mass)` + shutter-angle velocity motion blur for callouts, counters, progress rings, lower-thirds | Exact energy decay; `0-LSB` settled static frame; `9:16` safe-zone compliant | `capstudio-templates` |

---

## 3. Primary Technical References
- Schaefer, McPhail & Warren (2006), *Image Deformation Using Moving Least Squares*, SIGGRAPH — `https://people.engr.tamu.edu/schaefer/research/mls.pdf`
- ITU-R Recommendation BS.1770-5 (Nov 2023), *Algorithms to measure audio programme loudness and true-peak audio level* — `https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1770-5-202311-I!!PDF-E.pdf`
- Dual-Kawase Blur Pyramid Reference — `https://blog.frost.kiwi/dual-kawase/`
- Weighted Interval Scheduling Dynamic Programming — `https://courses.bowdoin.edu/computer-science-2200/wp-content/uploads/sites/106/2015/08/L-weightedinterval.pdf`
- W3C WebGPU Shading Language (WGSL) Uniformity & Naga 31 — `https://www.w3.org/TR/WGSL/`
