# Research Blueprint: CapStudio Milestone 39 — Pro Camera/Optics VFX, Podcast Auto-Cam & Lip-Sync Viseme, Spectral Voice Mastering, C2PA 2.5 Lineage, WASM WIT ABI & 2026 ABR Delivery

- **Date**: 2026-12-28
- **Status**: Active Implementation Blueprint (`M39.1`–`M39.5`)
- **License Guard**: 100% Clean-Room `Apache-2.0` / Zero-GPL (`deny.toml`), zero new external crates required, `< 450 LOC`/file, zero `.unwrap()`/`.expect()` in production Rust, `0-LSB` bypass invariants.

## 1. M39.1 — Rolling-Shutter Scanline-Mixture Rectifier + Adaptive Crop Margin Solver (`capstudio-vfx`) & Linear-Light Film Halation + Lens-Breathing Optics WGSL (`capstudio-shaders`)

- **Rolling-Shutter Scanline Mixture**: Models per-row camera projection across $m = 10$ horizontal scanline blocks using Gaussian row weights $H_x = \sum_{k=1}^{m} H_k w_k(x)$ with Tikhonov inter-block smoothness regularization $\lambda \|H_k - H_{k-1}\|_F^2$ (Grundmann et al., ICCP 2012; Grundmann et al., CVPR 2011; Bradley et al., WACV 2021).
- **Adaptive Crop Margin Solver**: Enforces corner inclusion of the stabilized crop rectangle inside $[0, w] \times [0, h]$ with rigid-like affine bounds ($0.9 \le a_t, d_t \le 1.1$, $|b_t|, |c_t| \le 0.1$) and `max_zoom` clamping that fails closed to a border-inpaint mask instead of unbounded zoom or `NaN`.
- **Linear-Light Dual-PSF Red-Channel Halation + Lens Breathing & Film Grain**:
  - Operates strictly in scene-referred linear light (ACEScg / linear Rec.709).
  - Highlight excess $E(\mathbf{x}) = \max(0, L(\mathbf{x}) - \tau_{\text{hal}})$ soft-capped against HDR explosions, convolved with dual-scale PSF $K_{\text{hal}}(r) = (1-\alpha)g_{\sigma_1}(r) + \alpha g_{\sigma_2}(r)$ and blended additively with red-dominant emulsion weights $c_{\text{hal}} = (1.0, 0.18, 0.02)$.
  - Brown-Conrady radial/tangential distortion with monotonicity derivative guard $f'(r) > 0$, focus-distance lens breathing $s_{\text{breath}}(d_f) = 1 + \beta(1 - \text{clamp}(d_f, 0, 1))$, lateral CA dispersion, and PCG integer-hashed exposure-weighted organic film grain (Newson et al., CGF/IPOL 2017).
  - `0-LSB` bypass invariant when `bypass == 1u` or all amplitudes are zero.
- **Sources**:
  - [Grundmann et al., CVPR 2011](https://research.google.com/pubs/archive/37041.pdf)
  - [Grundmann et al., ICCP 2012](https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/37744.pdf)
  - [Bradley et al., WACV 2021](https://openaccess.thecvf.com/content/WACV2021/papers/Bradley_Cinematic-L1_Video_Stabilization_With_a_Log-Homography_Model_WACV_2021_paper.pdf)
  - [ACEScg Specification](https://docs.acescentral.com/encodings/acescg/)
  - [Newson et al. Stochastic Film Grain (CGF/IPOL 2017)](https://sites.google.com/site/alasdairnewson/research/film_grain_rendering)
  - [W3C WGSL Specification](https://www.w3.org/TR/WGSL/)

## 2. M39.2 — Multi-Speaker Podcast Auto-Cam Switcher (`capstudio-autopilot`) & Phoneme-to-Viseme Lip-Sync Timeline Engine (`capstudio-code2video`)

- **Multi-Speaker Podcast Auto-Cam Switcher**:
  - Dual-threshold Schmitt hysteresis VAD ($\tau_{\text{on}} = -38\text{ dBFS}$, $\Delta_{\text{hyst}} = 6\text{ dB}$, $T_{\text{attack}} = 120\text{ ms}$, $T_{\text{hang}} = 250\text{ ms}$).
  - Dominance margin $\Delta_{\text{dom}} = 9\text{ dB}$ rejects mic bleed; crosstalk $|A(t)| \ge 2$ for $T_{\text{overlap}} = 400\text{ ms}$ triggers `Wide` fallback, exiting only after $T_{\text{single}} = 800\text{ ms}$.
  - Hard editorial dwell $T_{\text{min\_shot}} = 2500\text{ ms}$, backchannel ignore $T_{\text{backchannel}} = 700\text{ ms}$, bounded reaction-shot hold, and J/L-cut lookahead ($\delta_J \in [150, 400]\text{ ms}$, $\delta_L \in [200, 500]\text{ ms}$) with fail-closed boundary clamping.
- **Phoneme-to-Viseme Lip-Sync Timeline Engine**:
  - Canonical Oculus/MPEG-4 15-viseme enum (`sil`, `PP`, `FF`, `TH`, `DD`, `kk`, `CH`, `SS`, `nn`, `RR`, `aa`, `E`, `ih`, `oh`, `ou`) plus Preston Blair / Rhubarb 9-shape down-projection (`X, A, B, C, D, E, F, G, H`) for 2D/stickman rigs.
  - ARPAbet phone-group mapping (stress digits stripped) + deterministic digraph grapheme fallback (`SourceKind::GraphemeFallback`).
  - Cohen–Massaro (1993) asymmetric exponential coarticulation dominance ($o_s = -40\text{ ms}$ anticipation, $c = 1.5$, convex weight normalization), jaw-energy modulation with `PP` lip-closure override, and stateless $O(\log N)$ `sample_at(time_ns)` determinism.
- **Sources**:
  - [ITU-R BS.1770-5](https://www.itu.int/rec/R-REC-BS.1770)
  - [OpenTimelineIO (Apache-2.0)](https://github.com/AcademySoftwareFoundation/OpenTimelineIO)
  - [Cohen & Massaro (1993) Coarticulation](https://www.researchgate.net/publication/2259314_Modeling_Coarticulation_in_Synthetic_Visual_Speech)
  - [MFA ARPAbet Phone Groups](https://montreal-forced-aligner.readthedocs.io/en/stable/user_guide/implementations/phone_groups.html)

## 3. M39.3 — Zero-Phase STFT COLA Spectral Voice Mastering Chain (`capstudio-audio`)

- **COLA STFT Frame Geometry**: $48\text{ kHz}$, periodic $\sqrt{\text{Hann}}$ window ($N = 1024$, hop $R = 256$, $75\%$ overlap, exact COLA round-trip $< 10^{-5}$).
- **Stage A — Lebart Spectral Decay De-Reverb + Ephraim–Malah DD Gain**: Late reverberant variance $\sigma^2_{\text{late}}(m, k)$ with forgetting factor $\tau = 0.1$ and early-reflection cutoff $40\text{–}60\text{ ms}$; decision-directed a priori SNR ($\alpha_{\text{DD}} = 0.98$, $\xi_{\min} = -15\text{ dB}$, $G_{\min} = -15\text{ dB}$) eliminates musical noise (Lebart et al., 2001; Ephraim & Malah, 1984; Cappé, 1994).
- **Stage B — Split-Band Dynamic De-Esser (`5–10 kHz`)**: Relative sibilance ratio against `300–3000 Hz` formant band, smooth cosine crossover, hard max reduction cap $R_{\max} \in [4, 8]\text{ dB}$ preventing lisp artifacts.
- **Stage C — Sub-`120 Hz` Plosive Transient Suppressor**: Flux-gated `20–120 Hz` vs `300–3000 Hz` transient burst suppression (`30–80 ms` window, up to `-18..-24 dB`), preserving vocal fundamentals between pops.
- **`0-LSB` Bypass**: Direct sample-for-sample bit-exact pass-through when bypassed or all stage ranges are zero.
- **Sources**:
  - [Lebart, Boucher & Denbigh (2001)](https://www.ee.columbia.edu/~dpwe/papers/LebBD01-ssdereverv.pdf)
  - [Ephraim & Malah (1984)](https://malah.net.technion.ac.il/files/2017/08/Ephraim_Speech_Enhancement_ASSP84.pdf)
  - [Cappé (1994) Elimination of Musical Noise](https://www.di.ens.fr/olivier.cappe/Publications/Self-archive/ephma94.pdf)

## 4. M39.4 — C2PA 2.5 Lineage Verifier (`capstudio-c2pa`), WASM WIT ABI (`capstudio-plugin-wasm`) & 2026 Multi-Platform ABR Delivery Validator (`capstudio-publish`)

- **C2PA 2.2/2.5 Provenance & Edit-Chain Lineage**: Validates JUMBF superbox UUID `63327061-0011-0010-8000-00AA00389B71` (label `"c2pa"`), `c2pa.actions.v2` (`c2pa.opened`/`c2pa.created` first-action invariant, `parameters.ingredientIds` referential integrity), `c2pa.ingredient.v3` recursive `parentOf` DAG verification, hard-binding tamper detection (`c2pa.hash.bmff.v3` / `c2pa.hash.data`), and fail-closed rejection of removed/deprecated v1 assertions (`c2pa.hash.bmff`, `c2pa.ai_training`).
- **WASM Component-Model (WIT) Plugin ABI**: Semver ABI compatibility negotiation (`major` exact, `guest.minor <= host.minor`), zero-ambient-authority capability gate (rejecting `wasi:filesystem`, `wasi:sockets`, `wasi:http` in pure compute effects), checked `width * height * bpp` / `channels * frames * 4` RGBA/PCM buffer marshaling, and deterministic fuel + linear-memory (`64 MiB`) budget validation.
- **2026 Multi-Platform Adaptive Delivery & ABR Ladder Validator**: Enforces YouTube 4K HDR/Live (MP4 Fast Start `moov`-before-`mdat`, no `elst` edit lists, no AV1 HDR Live), ITU-T H.273 CICP triplets (`1/1/1` BT.709 SDR, `9/16/9` BT.2020 PQ 10-bit, `9/18/9` BT.2020 HLG 10-bit), TikTok (`1080×1920`, `287 MB`/`500 MB`), Instagram Reels (`min 720 px`, `300 MB` API), LinkedIn (`192 kbps–30 Mbps`, `5 GB`), Broadcast EBU R 128 (`-23.0 ± 0.2 LUFS` QC, `-1.0 dBTP`) & ATSC A/85 (`-24.0 ± 2.0 LKFS`, `-2.0 dBTP`), and Apple HLS/CMAF ABR ladder rules (`2 s` IDR, `6 s` segments, `±10%` VOD bandwidth tolerance, peak `≤ 200%` avg).
- **Sources**:
  - [C2PA 2.5 Specification](https://spec.c2pa.org/specifications/specifications/2.5/specs/C2PA_Specification.html)
  - [Bytecode Alliance WIT Reference](https://component-model.bytecodealliance.org/design/wit.html)
  - [YouTube Upload Encoding Settings](https://support.google.com/youtube/answer/1722171?hl=en)
  - [Apple HLS Authoring Specification](https://developer.apple.com/streaming/hls-authoring-specification-for-apple-devices.html)
  - [ITU-T H Suppl. 19 CICP](https://www.itu.int/epublications/publication/itu-t-h-suppl-19-2021-04-usage-of-video-signal-type-code-points)
