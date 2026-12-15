// SPDX-License-Identifier: Apache-2.0

//! Error types for the CapStudio Zero-GPL audio DSP pipeline.

use thiserror::Error;

/// Unified result alias for audio DSP operations.
pub type AudioResult<T> = Result<T, AudioError>;

/// Errors returned by media decoding, resampling, waveform extraction, loudness metering,
/// crossfading, onset snapping, and caption SFX scheduling.
#[derive(Debug, Error)]
pub enum AudioError {
    /// Sample rate is zero or outside supported DSP bounds.
    #[error("invalid sample rate: {0} Hz (must be between 8000 and 384000 Hz)")]
    InvalidSampleRate(u32),

    /// Channel count is zero or exceeds supported multichannel limits.
    #[error("invalid channel count: {0} (must be between 1 and 16)")]
    InvalidChannelCount(u32),

    /// Interleaved sample slice length is not divisible by channel count or mismatched.
    #[error("invalid audio buffer layout: {0}")]
    InvalidBufferLayout(String),

    /// Caller supplied an out-of-range or inconsistent DSP parameter.
    #[error("invalid audio argument: {0}")]
    InvalidArgument(String),

    /// Underlying EBU R128 loudness meter error.
    #[error("EBU R128 loudness meter failure: {0}")]
    LoudnessMeter(String),

    /// Underlying filesystem I/O error while reading audio media.
    #[error("audio I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Container probing or codec decoding failure.
    #[error("audio decode error: {0}")]
    Decode(String),
}
