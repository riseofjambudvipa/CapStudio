// SPDX-License-Identifier: Apache-2.0

//! CapStudio automated QA gates:
//! - Perceptual visual regression (`ssimulacra2` + `image-compare` `rgba_hybrid_compare`)
//! - Synthetic 5-pulse flash + 1 kHz Hann-windowed beep ITU-R BT.1359 A/V sync (`< ±15 ms`)
//!   and 10-second drift (`<= ±2.0 ms`) verification
//! - Feature-gated `dhat` heap-leak CI assertions (`--features dhat-heap`)

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod av_sync;
pub mod error;
pub mod visual;

#[cfg(feature = "dhat-heap")]
pub use dhat;

pub use av_sync::{
    AvPulseMeasurement, AvSyncReport, AvSyncTestSpec, DEFAULT_BEEP_FREQ_HZ, ITU_BT1359_MAX_SKEW_MS,
    MAX_TEN_SECOND_DRIFT_MS, SyntheticAvSignal, analyze_av_sync, generate_flash_beep_signal,
};
pub use error::{QaError, QaResult};
pub use visual::{
    MAX_QA_DIMENSION, MIN_SSIMULACRA2_DIMENSION, VisualRegressionReport,
    VisualRegressionThresholds, compare_rgb_ssimulacra2, compare_rgba_hybrid,
    evaluate_golden_frame, generate_gradient_rgba8, render_cube_lut_golden_rgba8,
    render_transition_golden_rgba8,
};
