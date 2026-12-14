// SPDX-License-Identifier: Apache-2.0

//! EBU R128 loudness metering and true-peak-safe gain normalization via `ebur128`.

use ebur128::{EbuR128, Mode};
use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Target loudness & true-peak ceiling preset for export mastering.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum LoudnessTarget {
    /// Creator streaming standard (`-14.0 LUFS`, `-1.0 dBTP` ceiling).
    YouTubeStreaming,
    /// EBU R128 broadcast standard (`-23.0 LUFS`, `-1.0 dBTP` ceiling).
    BroadcastEbu,
    /// Podcast / spoken-word mono-friendly target (`-16.0 LUFS`, `-1.0 dBTP` ceiling).
    PodcastVoice,
    /// Custom target loudness in LUFS and maximum true-peak ceiling in dBTP.
    Custom {
        /// Integrated loudness target in LUFS (typically `-30.0..=-6.0`).
        target_lufs: f64,
        /// Maximum permitted true peak in dBTP (typically `-2.0..=0.0`).
        max_true_peak_dbtp: f64,
    },
}

impl LoudnessTarget {
    /// Returns `(target_lufs, max_true_peak_dbtp)` for this target.
    #[must_use]
    pub fn parameters(self) -> (f64, f64) {
        match self {
            Self::YouTubeStreaming => (-14.0, -1.0),
            Self::BroadcastEbu => (-23.0, -1.0),
            Self::PodcastVoice => (-16.0, -1.0),
            Self::Custom {
                target_lufs,
                max_true_peak_dbtp,
            } => (target_lufs, max_true_peak_dbtp),
        }
    }
}

/// Measured EBU R128 loudness metrics and peak-safe gain recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LoudnessMeasurement {
    /// Integrated loudness in LUFS (`-inf` for digital silence).
    pub integrated_lufs: f64,
    /// Maximum true peak across all channels in dBTP.
    pub true_peak_dbtp: f64,
    /// Maximum sample peak across all channels in dBFS.
    pub sample_peak_dbfs: f64,
    /// Recommended linear gain adjustment in dB, capped to respect the true-peak ceiling.
    pub recommended_gain_db: f64,
}

/// Validates sample rate, channel count, and interleaved sample buffer alignment.
pub(crate) fn validate_interleaved_buffer(
    samples: &[f32],
    channels: u32,
    sample_rate: u32,
) -> AudioResult<()> {
    if !(8_000..=384_000).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    if !(1..=16).contains(&channels) {
        return Err(AudioError::InvalidChannelCount(channels));
    }
    if samples.is_empty() {
        return Err(AudioError::InvalidBufferLayout(
            "audio sample buffer must not be empty".to_string(),
        ));
    }
    if !samples.len().is_multiple_of(channels as usize) {
        return Err(AudioError::InvalidBufferLayout(format!(
            "buffer length {} is not divisible by channel count {channels}",
            samples.len()
        )));
    }
    Ok(())
}

/// Measures integrated loudness (LUFS), true peak (dBTP), and sample peak (dBFS) on interleaved `f32` PCM.
pub fn measure_loudness_f32(
    samples: &[f32],
    channels: u32,
    sample_rate: u32,
    target: LoudnessTarget,
) -> AudioResult<LoudnessMeasurement> {
    validate_interleaved_buffer(samples, channels, sample_rate)?;

    let mode = Mode::I | Mode::TRUE_PEAK | Mode::SAMPLE_PEAK;
    let mut meter = EbuR128::new(channels, sample_rate, mode)
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    meter
        .add_frames_f32(samples)
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    let integrated_lufs = meter
        .loudness_global()
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    let mut max_true_peak_linear = 0.0_f64;
    let mut max_sample_peak_linear = 0.0_f64;
    for ch in 0..channels {
        let tp = meter
            .true_peak(ch)
            .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
        let sp = meter
            .sample_peak(ch)
            .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
        max_true_peak_linear = max_true_peak_linear.max(tp);
        max_sample_peak_linear = max_sample_peak_linear.max(sp);
    }

    let true_peak_dbtp = linear_to_db(max_true_peak_linear);
    let sample_peak_dbfs = linear_to_db(max_sample_peak_linear);

    let (target_lufs, max_true_peak_dbtp) = target.parameters();
    let recommended_gain_db = if integrated_lufs.is_finite() {
        let raw_gain = target_lufs - integrated_lufs;
        if true_peak_dbtp.is_finite() {
            let max_safe_gain = max_true_peak_dbtp - true_peak_dbtp;
            raw_gain.min(max_safe_gain)
        } else {
            raw_gain
        }
    } else {
        0.0
    };

    Ok(LoudnessMeasurement {
        integrated_lufs,
        true_peak_dbtp,
        sample_peak_dbfs,
        recommended_gain_db,
    })
}

/// Applies a gain adjustment in decibels to `samples` in place, clamping to `[-1.0, 1.0]`.
pub fn apply_gain_db_in_place(samples: &mut [f32], gain_db: f64) -> AudioResult<()> {
    if !gain_db.is_finite() {
        return Err(AudioError::InvalidArgument(
            "gain_db must be finite".to_string(),
        ));
    }
    let linear_gain = 10.0_f64.powf(gain_db / 20.0) as f32;
    for sample in samples.iter_mut() {
        *sample = (*sample * linear_gain).clamp(-1.0, 1.0);
    }
    Ok(())
}

fn linear_to_db(linear: f64) -> f64 {
    if linear <= 0.0 {
        f64::NEG_INFINITY
    } else {
        20.0 * linear.log10()
    }
}
