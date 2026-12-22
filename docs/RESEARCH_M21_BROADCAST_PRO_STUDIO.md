<!-- SPDX-License-Identifier: Apache-2.0 -->
# Research Blueprint — Milestone 21: Broadcast Pro Studio & Release Polish

- **Date:** 2026-12-22
- **Baseline:** Milestone 20 Complete (`34/34` crates, `71/71` Rust↔Dart C-ABI FFI parity, version locked at `0.1.0` / `0.1.0+1`)
- **Constraints:** Zero-GPL (`MIT`/`Apache-2.0`/`BSD`/`MPL-2.0`/`ISC`/`Zlib`/`CC0` only), zero new workspace crates, zero new external dependencies, `< 500 LOC` per file, SPDX `Apache-2.0` header, deterministic CPU oracle + `naga`-validated WGSL parity.

## 1. Milestone 21 Scope (`M21.1`–`M21.7`)

| Task | Target Crate(s) & Module(s) | C-ABI Symbol (`#72–#76`) | Primary Standard / Algorithm |
| --- | --- | --- | --- |
| **M21.1** | `capstudio-shaders/src/optical_flow.rs`, `src/wgsl/optical_flow.wgsl` | `#72` `capstudio_optical_flow_warp_json` | Horn–Schunck variational optical flow (2–3 level Gaussian pyramid + Jacobi refinement + bidirectional backward warp) |
| **M21.2** | `capstudio-audio/src/loudness_compliance.rs` | `#73` `capstudio_audio_loudness_compliance_json` | ITU-R BS.1770-5 (11/2023), EBU R 128 v5.0 / Tech 3341–3342, ATSC A/85:2026-07 (incl. Annex L streaming) |
| **M21.3** | `capstudio-audio/src/audio_reactive_fft.rs` | `#74` `capstudio_audio_reactive_fft_json` | Hann-windowed radix-2 FFT (`rustfft`), log-spaced perceptual bands, pink-noise dB tilt & attack/release ballistics |
| **M21.4** | `capstudio-timeline/src/trim_engine.rs` | `#75` `capstudio_timeline_trim_op_json` | NLE Ripple / Roll / Slip / Slide trim invariants over exact `RationalTime` + audio micro-fade hint |
| **M21.5** | `capstudio-container/src/proxy_pipeline.rs` | `#76` `capstudio_proxy_plan_relink_json` | Even-dimension 540p proxy planner (`< 128 MiB` mobile cap) + SHA-256/metadata deterministic relink scorer |
| **M21.6** | `apps/capstudio_app/lib/core/ffi/`, `lib/features/{studio,timeline,exporter,studio_manager}/`, `lib/core/l10n/` | Binds `#72–#76` (`76/76` parity) | Liquid Glass M21 UI cards (`120x240`–`4K`), `Semantics`, 12-locale `CapStudioL10n` + RTL |
| **M21.7** | `capstudio-cli/`, `capstudio-qa/`, remaining `>= 470 LOC` Rust & Dart hotspots | Audit covers `76/76` | CLI M21 parity, perceptual/audio golden + `dhat` zero-leak gate, `< 450 LOC` hotspot splits |

## 2. Core Engineering Contracts & Fail-Closed Invariants

- **M21.1 Optical Flow (`capstudio-shaders`):**
  - Iterative Jacobi update with smoothness $\alpha \in [1.0, 50.0]$ (`alpha^2` denominator guard prevents div-by-zero in flat regions), `iterations` clamped `1..=64`, `t ∈ [0.0, 1.0]`.
  - Bidirectional bilinear backward warp `(1-t)*A(p - t*v) + t*B(p + (1-t)*v)` with clean fallback to linear `FrameBlend` on occlusion or hard scene cuts.
  - `naga` WGSL static validation + `<= 1` LSB parity against CPU oracle; reject `0` dims, `> 256×256` FFI preview cap, or non-finite parameters.
- **M21.2 Broadcast Loudness Compliance (`capstudio-audio`):**
  - **EBU R 128:** `-23.0 LUFS` (`±0.5` / `±1.0 LU`), max True Peak `-1.0 dBTP`, R 128 s1 short-term max `-18.0 LUFS`, LRA (`P95 - P10` with `-70 LUFS` abs / `-20 LU` rel gate, `lra_unstable = true` when `< 60 s`).
  - **ATSC A/85:2026-07:** `-24.0 LKFS` (`±2.0 LU`), max True Peak `-2.0 dBTP`, optional dialogue-gated LKFS over `[start_ms, end_ms]` speech spans.
  - **YouTube/Podcast presets:** `-14.0 LUFS` / `-16.0 LUFS`, `-1.0 dBTP`.
  - Reject `NaN`/`±Inf` samples explicitly; serialize digital silence with JSON-safe `-120.0` sentinel and `is_silent: true`.
- **M21.3 Audio-Reactive FFT (`capstudio-audio`):**
  - Power-of-two `fft_size ∈ {256..=4096}`, `num_bands ∈ 4..=128` log-spaced with fractional bin interpolation so narrow low bands never drop to zero; emits `bass`/`mid`/`high` scalars + per-band `[0.0, 1.0]` envelope.
- **M21.4 Ripple / Roll / Slip / Slide Trim (`capstudio-timeline`):**
  - Exact integer `RationalTime` arithmetic (zero float drift on `24000/1001`, `30000/1001`, `60000/1001`); verifies `no_overlap`, `total_duration_preserved` (for Roll/Slip/Slide), `source_bounds_ok`, and emits `audio_xfade_ms` micro-fade hint.
- **M21.5 Smart Proxy & Relink (`capstudio-container`):**
  - Even `YUV420p` dimensions (`((x + 1) / 2) * 2`), short-edge portrait-aware scaling, `< 128 MiB` mobile RAM check, deterministic SHA-256 (`1.0`) / filename+duration (`>= 0.85`) relink scoring, strict `..` / NUL path-traversal rejection.

## 3. Verified Primary References

- ITU-R BS.1770-5 (11/2023): [ITU Record](https://www.itu.int/rec/R-REC-BS.1770-5-202311-I/en)
- ATSC A/85:2026-07: [ATSC A/85 Document](https://www.atsc.org/atsc-documents/a85-techniques-for-establishing-and-maintaining-audio-loudness-for-digital-television/)
- EBU R 128 / Tech 3341–3342: [Loudness Standards Reference](https://www.cinemath.app/guides/workflows/loudness-standards), [LRA Reference](https://sonalix.co/reference/loudness-dynamics/lra-loudness-range)
- Horn–Schunck Optical Flow: [Horn–Schunck Method](https://en.wikipedia.org/wiki/Horn%E2%80%93Schunck_method)
