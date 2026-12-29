<!-- SPDX-License-Identifier: Apache-2.0 -->
# CapStudio Milestone 40 — Next-Generation GPU VFX, Broadcast Audio DSP, Retention AI & Production Hardening Blueprint

> **Date:** 2026-12-29 | **Target Version:** `0.1.0` (frozen) | **License:** Strict Clean-Room `Apache-2.0` / Zero-GPL (`deny.toml`)
> **Non-Duplication Scope:** Strictly extends M1–M39 (zero duplication of ACES 2.0, BT.2446-1, Halation, Deflicker, Chroma Key, Rolling Shutter, EBU R 128, ADM EAR, Spectral STFT De-reverb/De-esser, Music Retargeting, Podcast Auto-Cam, or Cohen-Massaro Viseme).

---

## 1. M40.1 — Motion-Compensated Temporal Denoise & 3D Tetrahedral Film-Print LUT Engine (`#155`)

**Target Crates:** `crates/capstudio-shaders/src/temporal_denoise.rs`, `src/wgsl/temporal_denoise.wgsl`, `src/tetrahedral_lut.rs`, `src/wgsl/tetrahedral_lut.wgsl`

### A. Motion-Compensated Temporal Denoise & Film-Safe Degrain (WGSL)
- **Domain:** Linear RGB with Rec.709 luminance $Y = 0.2126R + 0.7152G + 0.0722B$ for moment tracking.
- **Pipeline:**
  1. **Coarse-to-fine motion estimation (when engine MVs absent):** 2-level pyramid (`1/2`, `1/4`) $8 \times 8$ SAD/Census block matching over radius $R \in [4, 8]$ at `1/4` res ($\pm 32$ full-res px/frame at 4K).
  2. **Scene-cut reset:** $16 \times 16$ proxy $\text{SAD}_{\text{norm}} > \tau_{\text{cut}}$ (`0.18`–`0.25`) or `reset_flag == 1u` forces global $N_t = 0, \alpha = 1.0$.
  3. **Reprojection & Variance Clipping:** Reproject $\mathbf{p}_{\text{prev}} = \mathbf{p} - \mathbf{v}(\mathbf{p})$; out-of-bounds triggers disocclusion. Compute $3 \times 3$ spatial moments $(\mu_1, \mu_2, \sigma = \sqrt{\max(\mu_2 - \mu_1^2, 0)})$ and clip history to $[\mu_1 - \gamma\sigma, \mu_1 + \gamma\sigma]$ ($\gamma = 1.0$, range `[0.75, 1.5]`).
  4. **Variance-guided accumulation + film-safe residual:** $N_t = \min(N_{t-1}+1, N_{\max})$ ($N_{\max} \in [8, 32]$), $\alpha_t = \max(1/N_t, \alpha_{\min})$ ($\alpha_{\min} \in [0.05, 0.10]$). Restore bounded high-pass grain residual $\mathbf{C}_{\text{out}} = \mathbf{C}_{\text{accum}} + k_{\text{grain}} \cdot \text{clamp}(\mathbf{C}_t - \mathbf{C}_{\text{accum}}, -g_{\max}, g_{\max})$. When $N_t < 4$, fall back to edge-stopping bilateral spatial estimate ($\epsilon = 10^{-4}$).
- **WGSL Uniform (`TemporalDenoiseParams`, 64 bytes, 16-byte aligned):** `dims_inv: vec2<f32>`, `alpha_min`, `gamma_vc`, `grain_preserve`, `grain_clamp`, `spatial_sigma_l`, `scene_cut_thresh`, `width`, `height`, `max_history`, `flags` (`bit0=bypass, bit1=reset, bit2=has_mvs`), `luma_weights: vec3<f32>`, `_pad0`.
- **Mobile VRAM Guard ($\le 64\text{ MiB}$):** Cap mobile temporal preview buffers at 1080p (`rgba16float` ping-pong history `33.18 MiB` + `rg16float` moments `16.59 MiB` + half-res MVs `2.07 MiB` = **`51.84 MiB`**); compute variance math strictly in `f32` registers to prevent `fp16` cancellation.
- **Invariants:** `0-LSB` bit-exact bypass when `(flags & 1u) != 0` or `alpha_min >= 1.0 && grain_preserve <= 0.0`; CPU-vs-WGSL tolerance `<= 1e-4` (`f32`) / `<= 2e-3` (`rgba16float`); max frame `8192x8192`; sanitize `NaN`/`Inf` pixels to `0.0` with `N_t = 0`.

### B. 3D Tetrahedral Film Print Emulation (FPE) & `.cube`/`.clf` LUT Engine
- **Domain Normalization:** $\mathbf{u} = \text{clamp}((\mathbf{x} - \mathbf{d}_{\min}) / (\mathbf{d}_{\max} - \mathbf{d}_{\min}), 0, 1)$, grid $\mathbf{s} = \mathbf{u}(N-1)$, R-fastest index `r + N*g + N*N*b`.
- **6-Simplex Tetrahedral Interpolation (4 texel loads via `textureLoad`, never hardware `textureSample` trilinear):** Preserves the neutral gray diagonal $c_{000} \to c_{111}$ with zero cross-channel bleed across all 6 orderings of $(d_r, d_g, d_b)$.
- **Optional 1D Shaper LUT ($N_{1D} \in [2, 65536]$) + Oklab Gamut-Safe Highlight Roll-Off:** Uses Ottosson's 2021 Oklab matrices (`MIT`/public domain) with rational shoulder roll-off above knee $L_0 = 0.85$: $L' = L_0 + \frac{(1-L_0)(L-L_0)}{(1-L_0)+(L-L_0)}$ and monotonic chroma compression as $L' \to 1$.
- **WGSL Uniform (`LutEngineParams`, 64 bytes, 16-byte aligned):** `domain_min: vec3<f32>`, `lut_size: u32`, `domain_max_inv: vec3<f32>`, `shaper_size: u32`, `mix_amount`, `shoulder_knee`, `flags`, `_pad0`, `_reserved: vec4<f32>`.
- **VRAM Budget:** Worst-case $65^3$ `rgba32float` (`4.39 MiB`) + max 1D shaper (`1.00 MiB`) = **`5.40 MiB`**.
- **Fail-Closed Parser Caps:** `.cube` max `32 MiB`, line length `<= 250` bytes, `LUT_3D_SIZE` strictly in `[2, 65]` (prevents `256^3` `268 MiB` DoS), reject `DOMAIN_MIN >= DOMAIN_MAX`, `NaN`/`Inf`, or row count mismatch; `.clf` XML parsed via zero-`unsafe` fail-closed XML bounds (`<= 32 MiB`, depth `<= 16`, `ProcessNode <= 64`, no DTD/XXE).
- **Invariants:** `0-LSB` bypass when `mix_amount <= 0.0` or bypass flag set; CPU-vs-WGSL max delta `<= 1e-5` (`rgba32float`).

---

## 2. M40.2 — Dugan Gain-Sharing Automixer & Multilingual Dubbing Isochrony (`#156`)

**Target Crates:** `crates/capstudio-audio/src/dugan_automixer.rs`, `crates/capstudio-audio/src/dubbing_isochrony.rs`

### A. Dugan-Style Multi-Channel Gain-Sharing Automixer ($N \le 16$)
- **Sidechain Pre-Conditioning:** 2nd-order Butterworth `120 Hz` HPF + `4500 Hz` LPF ($Q = 0.7071$) on sidechain only (main audio path unfiltered). Asymmetric envelope ballistics: $\tau_a = 15\text{ ms}$, $\tau_r = 250\text{ ms}$ at $48\text{ kHz}$.
- **Constant-Total-Gain ($\text{NOM}=1$) Law & Bleed Slope:**
  - Weighted speech-active level $v_i[n] = w_i \cdot e_i[n] \cdot p_i[n]$ ($w_i \in [0.25, 4.0]$, $p_i \in [0, 1]$ speech-band ratio).
  - Target gain with bleed slope $\gamma \in [1.0, 2.0]$: $g_{i,\text{raw}}[n] = v_i[n]^\gamma / \max(\sum_j v_j[n]^\gamma, 10^{-5})$.
  - Idle ambient floor ($\theta_{\text{amb}} = -60\text{ dBFS}$): smooth crossfade to uniform $1/N$ or Last-Mic-Hold clamped to $[g_{\min}, 1.0]$ ($g_{\min} = -18\text{ dB}$ default). Slew-limited gain smoother (`12–15 ms` attack, `200–300 ms` release, `80 ms` hold hysteresis) + optional `NOM` ceiling `[1.0, 10.0]`.
- **Budget & Guards:** $0$ algorithmic lookahead samples, `< 4 KB` fixed stack state (`[f32; 16]`, zero callback heap alloc), denormal flush `< 1e-20`, `NaN`/`Inf` fail-closed to `1/N`, hard cap `N <= 16`, `0-LSB` bit-exact bypass (`copy_from_slice`). Patent status: expired 1974/1975/1989 foundational Dugan math (clean-room).

### B. Multilingual Dubbing Isochrony & Formant-Locked Pitch/Time Alignment
- **Pause-First Isochrony Planner:** Given source window $D_{\text{src}}$ and translated dub $D_{\text{dub}}$, detect internal pauses ($< -45\text{ dBFS}$ for $\ge 120\text{ ms}$, `15 ms` fade guards) and absorb up to `50%` of duration delta via pause elasticity (breaths $\ge 80\text{ ms}$, dead air $\le 450\text{ ms}$).
- **Bounded Speech Scaling & QA Tolerances:** Clamp speech-region tempo to natural intelligibility range $r \in [0.85, 1.15]$ (default `[0.88, 1.12]` for close-up; hard DSP clamp `[0.75, 1.35]`). Emit `NeedsScriptTrim` flag if $r_{\text{raw}}$ exceeds $\pm 15\%$. Timing targets: close-up $\pm 80\text{ ms}$, medium/wide $\pm 150\text{ ms}$, VO $\pm 300\text{ ms}$.
- **Formant-Locked Dual-Path DSP (Zero-GPL — no Rubber Band / SoundTouch):**
  - **Pitch tracker:** Clean-room YIN CMND ($\theta_{\text{YIN}} = 0.12$, $F_0 \in [70, 500]\text{ Hz}$, 5-frame median filter to prevent octave errors).
  - **Voiced frames:** Epoch-synchronous TD-PSOLA with decoupled formant step ($\beta = 1.0$ preserves vocal tract formants under pitch shift).
  - **Unvoiced / fricative frames:** Clean-room WSOLA (`20 ms` frame, `10 ms` hop, $\pm 5\text{ ms}$ NCC search window) + real-cepstrum liftering fallback ($q_c \approx 0.7 T_0$) for shifts $> \pm 2\text{ st}$.
- **Invariants:** `0-LSB` bypass when `|r - 1.0| < 1e-4 && |Δp| < 1e-3 && |Δf| < 1e-3`; zero callback heap alloc; `120 s` max segment cap; deterministic integer lag search.

---

## 3. M40.3 — Retention-Curve Drop-Off Predictor & Automated Pacing Repair Engine (`#157`)

**Target Crates:** `crates/capstudio-autopilot/src/retention_pacing.rs`, `crates/capstudio-timeline/src/pacing_repair_cmd.rs`

- **Feature Grid ($\Delta t = 0.5\text{ s}$, max `86_400` bins = 12 h):**
  1. **Audio RMS & Speech Rate ($a_t$):** Relative RMS (`[-18, +6] dB`) + sweet-spot WPM (`160–190 WPM`; penalizes `< 120` or `> 200 WPM`).
  2. **Shot-Cut Cadence ($c_t$):** $\exp(-\Delta t_{\text{cut}} / \tau_{\text{cut}})$ ($\tau_{\text{cut}} = 8.0\text{ s}$ long-form, `3.0 s` shorts).
  3. **Visual Motion Entropy ($m_t$):** Normalized 32-bin Shannon entropy $H(D_t) / \log_2(32)$ on $64 \times 36$ luma frame-difference thumbnails.
  4. **Locale-Aware Caption Density ($q_t$):** $\text{CPS} = \text{chars} / \max(t_{\text{out}} - t_{\text{in}}, 0.1)$ against Netflix/BBC locale caps (`en: 20`, `hi: 22`, `ko: 14`, template: `17`).
- **Fusion & Hysteresis:** Engagement $E_t = 0.35 a_t + 0.25 c_t + 0.25 m_t + 0.15 q_t$; first-30s hook multiplier $\lambda_{\text{hook}}(t) \in [1.0, 1.8]$; risk $R_t = \text{clamp}(\lambda_{\text{hook}}(t)(1 - E_t), 0, 1)$. Schmitt trigger: flag `DeadSegment` when $R_t > 0.65$ for $\ge 3.0\text{ s}$, release when $R_t < 0.45$ for $\ge 0.5\text{ s}$.
- **Atomic `TimelineCommand` Repairs (anti-over-cutting guards: `MAX_COMMANDS_PER_MIN = 12`, `T_cooldown = 4.0 s`):**
  - `JCutTighten` (`250–500 ms` pre-lap), `BRollPunchIn` (`scale 1.12–1.18`), `PatternInterrupt` (`WhipZoom | AudioStinger | LowerThirdCallout`), and `TrimDeadAir` (`150 ms` pad, suppressed when $m_t > 0.45$ visual montage).
- **Invariants:** Read-only advisory analysis (`enabled == false` returns empty `Vec`); non-finite feature fallback `0.5`; deterministic lexical tie-breaking.

---

## 4. M40.4 — Pure-Rust Perceptual Video Quality & 2-Pass Rate-Control Planner (`#158`)

**Target Crates:** `crates/capstudio-qa/src/perceptual_quality.rs`, `crates/capstudio-container/src/rate_control_planner.rs`

- **Dual Perceptual Metrics (100% Zero-GPL):**
  - **SSIMULACRA2 (Clean-Room / `BSD-2-Clause` compatible):** Explicit `ColorRange` (Limited/Full) + `MatrixCoefficients` (BT.709/BT.601) + `u16` 10-bit normalization $\to$ linear RGB $\to$ `XYB` (`MakePositiveXYB`) $\to$ 6-scale `2x2` pyramid + 3-pole recursive `FastGaussian` ($\sigma = 1.5$) $\to$ weighted `SSIMMap` + `EdgeDiffMap` score in `(-inf, 100.0]` (`60` web, `70` med-high, `80–85` high).
  - **XPSNR (Clean-Room from Helmrich et al. 2020 papers only — never copy Fraunhofer C source):** Spatiotemporal block activity weighting $w_k \propto a_k^{-\alpha}$ + weighted MSE $\to 10\log_{10}((2^B-1)^2 / \max(\text{WMSE}, 10^{-12}))$.
- **2-Pass Perceptual CRF / Bitrate Ladder Planner:**
  1. Scene segmentation + highest-SAD representative frame selection (avoids static-frame probe bias).
  2. Pass-1 bracketed probe (`<= 6` probes/scene) fitting monotonic log-linear $Q(\text{CRF}) = a - b\cdot\text{CRF}$ and $\log(\text{bps}) = c - d\cdot\text{CRF}$.
  3. Secant/binary solve per ABR rung (`720p`/`1080p`/`4K`) bounded by VBV max bitrate and codec CRF caps (`AV1: 0..=63`, `HEVC/H.264: 0..=51`).
- **License Hard Ban:** Strictly forbid `Av1an` (`GPL-3.0`), `zenav1-svt` (`AGPL-3.0`), and `fraunhoferhhi/xpsnr` C code.
- **Invariants:** Byte-exact identity short-circuit (`SSIMULACRA2 = 100.0`, `XPSNR = 100.0 dB` finite sentinel); fixed row-major `f64` reduction (`<= 1e-6` x86_64/ARM64 parity); max `8192x8192` overflow guard.

---

## 5. M40.5 — `158/158` C-ABI FFI, Zero-MEDIUM `// SAFETY:` Hardening, Flutter `74` Tools & 6-Platform Release Gates

- **C-ABI & Zero-MEDIUM Hardening (`crates/capstudio-bridge`):**
  - Export `#155–#158` (`capstudio_temporal_denoise_lut_json`, `capstudio_dugan_dubbing_dsp_json`, `capstudio_retention_pacing_repair_json`, `capstudio_perceptual_rate_control_json`) with `catch_unwind` + `AssertUnwindSafe`, `MAX_FFI_PAYLOAD_BYTES`, and `dhat_m40_heap_zero_leak` (`curr_blocks == 0, curr_bytes == 0`, `--test-threads=1`).
  - Eliminate all `34` advisory `MEDIUM` `RUST_UNSAFE_NO_SAFETY_COMMENT` findings across `crates/capstudio-bridge/src/ffi_*.rs` using standardized `// SAFETY:` contracts (non-null pointer, NUL-terminated UTF-8, `len == 0` slice short-circuit, alignment & single-owner `Box::from_raw`).
- **Flutter `70 -> 74` Creator Tools & 120fps Virtualization (`apps/capstudio_app`):**
  - Bind `#155–#158` via `dart:ffi` using `using((Arena arena) { ... })` and `Finalizable` + native C-ABI `NativeFinalizer` (never `Pointer.fromFunction`).
  - Enforce viewport-culled `CustomPainter` timeline rendering (`<= 8.33 ms` 120Hz frame budget), surgical `RepaintBoundary` isolation (playhead/ruler/waveform only, never per-clip), `50 MiB` `ImageCache` ceiling with pre-downscaled thumbnails, and `120x240dp`–`4K` + `ar` RTL L10n parity.
- **6-Platform 2026 Compliance Gates (`.github/workflows/`):**
  - **Android API 36 / 16 KB ELF:** Enforce `-Wl,-z,max-page-size=16384 -Wl,-z,common-page-size=16384` (prevents `GNU_RELRO` end-address trap), `llvm-readelf` `0x4000` check, and `zipalign -c -P 16`.
  - **Apple `PrivacyInfo.xcprivacy`:** Audit required-reason API categories (`SystemBootTime`, `FileTimestamp`, `DiskSpace`, `UserDefaults`).
  - **Linux AppImage & Web:** Exclude host `libwayland-client.so.0` / `libepoxy.so.0` (prevents Mesa 25+ `EGL_BAD_PARAMETER` crash), keep `COOP: same-origin` + `COEP: require-corp` (`crossOriginIsolated === true`), and feature-detect `navigator.gpu` $\to$ WebGL2 fallback.

---

## 6. Primary Engineering References
- SVGF (Schied et al., HPG 2017): https://cg.ivd.kit.edu/publications/2017/svgf/svgf_preprint.pdf
- Variance Clipping (Salvi, GDC 2016): https://developer.download.nvidia.com/gameworks/events/GDC2016/msalvi_temporal_supersampling.pdf
- Adobe Cube LUT Spec v1.0: https://kono.phpage.fr/images/a/a1/Adobe-cube-lut-specification-1.0.pdf | Academy CLF S-2014-006: https://avpres.net/pub/S-2014-006.pdf
- Oklab Color Space (Ottosson, MIT): https://bottosson.github.io/posts/oklab/
- `rust-av/ssimulacra2` (BSD-2-Clause): https://github.com/rust-av/ssimulacra2 | `libjxl`: https://github.com/libjxl/libjxl/blob/main/tools/ssimulacra2.cc
- Dan Dugan Automixing Tutorial (SMPTE 1991): https://www.dandugan.com/~dandugan/Assets/manuals/SMPTE%20Automixing%20Tutorial%2091.pdf
- WSOLA (Verhelst & Roelands, ICASSP 1993): https://www.isca-archive.org/eurospeech_1993/roelands93_eurospeech.html | YIN (JASA 2002): https://pubs.aip.org/asa/jasa/article/152/5/3091/2840449/Performance-analysis-of-various-fundamental
- Netflix Timed Text Style Guides: https://partnerhelp.netflixstudios.com/hc/en-us/articles/217350977-English-USA-Timed-Text-Style-Guide
- Rustonomicon FFI & `dhat`: https://doc.rust-lang.org/nomicon/ffi.html | https://docs.rs/dhat/latest/dhat/
- Android 16 KB Page Size Docs: https://developer.android.com/guide/practices/page-sizes | Apple Privacy Manifests: https://developer.apple.com/documentation/bundleresources/privacy-manifest-files
