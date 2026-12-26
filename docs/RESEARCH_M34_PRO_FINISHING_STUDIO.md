# CapStudio Research Dossier — Milestone 34 Broadcast QC, Pro Finishing & Hygiene Audit

**Date:** 2026-12-26  
**Scope:** Strictly Zero-GPL (Apache-2.0 / MIT / BSD / CC0 clean-room), offline CPU/WGSL deterministic finishing, broadcast QC, and repository hygiene synthesis.

---

## 1. Codebase Hygiene & Parity Audit Findings (Actioned in M33.5 & M34)

1. **`>= 450 LOC` Files (`17` files in `450–459 LOC`)**:
   - Rust (`14`): `encoder_router.rs` (459), `adm_axml.rs` (458), `cube_lut.rs` (457), `web_streaming_export.rs` (457), `audio_reactive_fft.rs` (457), `time_remap.rs` (456), `loudness_compliance.rs` (456), `capstudio-timeline/src/lib.rs` (455), `fdn_filters.rs` (455), `story_studio.rs` (453), `trim_engine.rs` (452), `m25_cmd.rs` (452), `m23_cmd.rs` (452), `interchange_e2e.rs` (451).
   - Dart (`3`): `editor_panels_widgets.dart` (453), `chroma_key_card.dart` (452), `capstudio_ffi_bindings.dart` (450).
2. **Production `.expect()` Removal (`5` sites)**:
   - `crates/capstudio-shaders/src/optical_flow_solver.rs:28`
   - `crates/capstudio-collab/src/review_branch.rs:266, 275`
   - `crates/capstudio-collab/src/timeline_doc.rs:322, 331`
3. **CLI `--help` & Unknown-Command Parity**:
   - `crates/capstudio-cli/src/main.rs` dispatches `m27_cmd`..`m33_cmd` but `--help` previously stopped at M26; updated in M33.5 to document M27–M33 probes cleanly.
4. **QA Golden Gates**:
   - Golden gate suites exist for `M20`–`M27`; `M28`–`M34` golden gates queued for M34.5.

---

## 2. Milestone 34 Pro Finishing & Broadcast QC Roadmap (Zero-GPL Clean-Room)

| Task | Module / Crate | Standard / Spec | Quantitative Thresholds & Invariants |
|---|---|---|---|
| **M34.1** | `capstudio-qa` (`pse_qc.rs`) | ITU-R BT.1702-3 / Ofcom Rule 2.12 / ISO 9241-391 / WCAG 2.2 SC 2.3.1 | `> 3 flashes/s` (`>= 7` opposing transitions/s), `>= 20 cd/m²` SDR delta (`darker < 160 cd/m²`), HDR Michelson `> 1/17`, `> 25%` area, saturated red `R/(R+G+B) >= 0.8` & CIE 1976 `Δu'v' > 0.2`, BT.1702 Annex 4 EMA mitigation filter |
| **M34.2** | `capstudio-shaders` (`gamut_legalizer.rs`, `gamut_legalizer.wgsl`) | EBU R 103 v3.0 (May 2020) / EBU QC 0051B | Nominal 10-bit `64–940` (8-bit `16–235`), R 103 tolerance Y `-1%..103%`, RGB `-5%..105%`, `< 1%` bad-pixel area pass threshold, soft-knee post-grade legalizer (prevents codec/resample overshoot), `naga 31` validated, `0-LSB` bypass |
| **M34.3** | `capstudio-interchange` (`dovi_xml.rs`) | Dolby Vision XML v4.0.2 / v5.1.0 Metadata Validator (clean-room read/validate only, zero proprietary SDK) | Validates L0 TID (`1, 27, 48, 49`), L1 `0,0,0` > 1s black guard, L2/L8 positive-lift rejection, L5 single-axis active-area rule, L6 MaxCLL/MaxFALL consistency, XXE/depth fail-closed guards |
| **M34.4** | `capstudio-audio` (`spectral_wiener_ms.rs`) | Deterministic STFT Wiener Denoise + M/S Stereo Phase-Correlation QC | 2048/512 Hann STFT noiseprint capture + Wiener `S/(S+N)` / spectral subtraction `max(mag - α·N, β·mag)`, M/S low-band mono maker (`< 120 Hz` LR4), sustained L/R correlation `< -0.5` broadcast QC flag + auto-fix |
| **M34.5** | `capstudio-bridge`, `capstudio-cli`, `capstudio-qa`, `apps/capstudio_app` | `136/136` C-ABI FFI + M28–M34 Golden Gates + `m34-probe` + `dhat-heap` | Export `#133–#136` (`136/136` parity), bind in Dart (`46` tools), add `m34-probe`, wire M28–M34 golden gates + `dhat_m34_heap_zero_leak` |

---

## 3. Primary References
- ITU-R BT.1702-3 (11/2023): https://www.itu.int/rec/R-REC-BT.1702-3-202311-I/en
- Ofcom Broadcasting Code Guidance Note (Flash & Patterns): https://www.ofcom.org.uk/siteassets/resources/documents/tv-radio-and-on-demand/broadcast-guidance/gn_flash.pdf
- W3C WCAG 2.2 SC 2.3.1: https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold
- W3C TTML / IMSC 1.1: https://www.w3.org/TR/ttml-imsc1.1/
- EBU QC 0051B (EBU R 103 v3.0): https://ebu.io/qc/items/0051B
- AMPAS ACES 2.0 Output Transforms (Apache-2.0): https://github.com/ampas/aces-output
- Dolby Vision Metadata Levels: https://professionalsupport.dolby.com/s/article/Dolby-Vision-Metadata-Levels
