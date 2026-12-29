// SPDX-License-Identifier: Apache-2.0

//! CapStudio automated QA gates:
//! - Perceptual visual regression (`ssimulacra2` + `image-compare` `rgba_hybrid_compare`)
//! - Synthetic 5-pulse flash + 1 kHz Hann-windowed beep ITU-R BT.1359 A/V sync (`< ±15 ms`)
//!   and 10-second drift (`<= ±2.0 ms`) verification
//! - Deterministic CPU micro-benchmark suite (`bench_suite`)
//! - Feature-gated `dhat` heap-leak CI assertions (`--features dhat-heap`)

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod av_sync;
pub mod bench_suite;
pub mod delta_e_itp_qc;
pub mod error;
pub mod perceptual_quality;
pub mod pse_qc;
pub mod visual;

#[cfg(feature = "dhat-heap")]
pub use dhat;

pub use av_sync::{
    AvPulseMeasurement, AvSyncReport, AvSyncTestSpec, DEFAULT_BEEP_FREQ_HZ, ITU_BT1359_MAX_SKEW_MS,
    MAX_TEN_SECOND_DRIFT_MS, SyntheticAvSignal, analyze_av_sync, generate_flash_beep_signal,
};
pub use bench_suite::{
    BENCHMARK_SCHEMA_VERSION, BenchMetric, BenchmarkSuiteReport, MAX_BENCH_ITERATIONS,
    MIN_BENCH_ITERATIONS, convert_rgba8_to_bt709_luma, run_benchmark_suite,
};
pub use delta_e_itp_qc::{
    DELTA_E_ITP_SCALE, DeltaEItpQcReport, IctcpColor, MAX_ITP_DIMENSION,
    SKIN_TONE_DELTA_E_ITP_MAX, audit_delta_e_itp_rgba8, compute_delta_e_itp, is_skin_tone_srgb,
    linear_bt2020_to_ictcp,
};
pub use error::{QaError, QaResult};
pub use perceptual_quality::{
    ColorRange, IDENTITY_PERCEPTUAL_SCORE, MAX_PERCEPTUAL_DIM, MatrixCoefficients,
    PerceptualQualityReport, evaluate_perceptual_quality_rgba8,
};
pub use pse_qc::{
    EBU_R103_MAX_BAD_PIXEL_FRACTION, EbuR103GamutReport, MAX_DARKER_STATE_NITS,
    MAX_FLASHES_PER_SECOND, MIN_FLASH_AREA_FRACTION, MIN_FLASH_DELTA_NITS, PseFrameSample,
    PseQcReport, PseViolationKind, PseViolationWindow, analyze_broadcast_pse, audit_ebu_r103_gamut,
    mitigate_pse_luminance_ema,
};
pub use visual::{
    MAX_QA_DIMENSION, MIN_SSIMULACRA2_DIMENSION, VisualRegressionReport,
    VisualRegressionThresholds, compare_rgb_ssimulacra2, compare_rgba_hybrid,
    evaluate_golden_frame, generate_gradient_rgba8, render_cube_lut_golden_rgba8,
    render_transition_golden_rgba8,
};
