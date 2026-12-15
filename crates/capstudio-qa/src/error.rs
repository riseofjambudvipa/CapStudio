// SPDX-License-Identifier: Apache-2.0

//! Error types for CapStudio automated perceptual visual regression and A/V sync QA gates.

use thiserror::Error;

/// Result alias for `capstudio-qa`.
pub type QaResult<T> = Result<T, QaError>;

/// Errors returned by visual regression, A/V sync, or heap-leak QA gates.
#[derive(Debug, Error)]
pub enum QaError {
    /// Image or frame dimensions were zero or exceeded safe bounds.
    #[error("invalid dimensions {width}x{height}: {reason}")]
    InvalidDimensions {
        /// Frame width in pixels.
        width: usize,
        /// Frame height in pixels.
        height: usize,
        /// Reason the dimensions were rejected.
        reason: String,
    },

    /// RGBA buffer byte length did not match `width * height * 4`.
    #[error("buffer length mismatch: expected {expected} bytes, got {actual}")]
    BufferLengthMismatch {
        /// Expected RGBA8 byte length.
        expected: usize,
        /// Actual RGBA8 byte length.
        actual: usize,
    },

    /// Threshold or numeric parameter was NaN, infinite, or out of range.
    #[error("invalid QA threshold `{field}`: {reason}")]
    InvalidThreshold {
        /// Field name.
        field: &'static str,
        /// Validation failure reason.
        reason: String,
    },

    /// Perceptual metric computation failed in `ssimulacra2` or `image-compare`.
    #[error("perceptual metric failure: {0}")]
    PerceptualMetric(String),

    /// A/V sync test specification was invalid.
    #[error("invalid A/V sync specification: {0}")]
    InvalidSyncSpec(String),

    /// Detected video flash count did not match expected pulse count.
    #[error("video/audio pulse count mismatch: expected {expected}, video={video_found}, audio={audio_found}")]
    PulseCountMismatch {
        /// Expected synthetic pulse count.
        expected: usize,
        /// Flashes detected in video luminance stream.
        video_found: usize,
        /// 1 kHz beeps detected in audio PCM stream.
        audio_found: usize,
    },

    /// Underlying shader or render evaluation failed.
    #[error("render/shader evaluation failed: {0}")]
    RenderEvaluation(String),
}
