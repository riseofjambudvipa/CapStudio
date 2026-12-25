// SPDX-License-Identifier: Apache-2.0

//! ITU-R BS.1770-5 4× oversampled polyphase FIR lookahead true-peak brickwall limiter.
//!
//! Features:
//! - Multichannel-linked 4× polyphase Kaiser (`beta = 6.0`, 48-tap) true-peak detector
//! - `O(N)` monotonic `VecDeque` lookahead minimum window
//! - Causal moving-average attack ramp aligned so `g_ma[i] <= g_req[i]` at every peak
//! - Dual-stage program-dependent release (`fast_release_ms` + `slow_release_ms`)
//! - Bit-transparent passthrough (`gain == 1.0`, `samples_attenuated == 0`) when peaks
//!   remain at or below `ceiling_dbtp`
//! - Denormal flush (`|v| < 1e-24 => 0.0`)

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::true_peak_fir::{
    TP_DENORMAL_FLUSH, TP_SILENCE_FLOOR_DBTP, flush_denormal_f64, linked_true_peak_envelope_4x,
    linear_to_dbtp, measure_true_peak_4x_bs1770, validate_tp_buffer,
};

/// Maximum interleaved sample count permitted in a single limiter invocation (`64M`).
pub const MAX_LIMITER_SAMPLES: usize = 64 * 1024 * 1024;
/// Minimum supported limiter sample rate in Hz.
pub const MIN_LIMITER_SAMPLE_RATE: u32 = 8_000;
/// Maximum supported limiter sample rate in Hz.
pub const MAX_LIMITER_SAMPLE_RATE: u32 = 192_000;
/// Minimum configurable true-peak ceiling in dBTP.
pub const MIN_CEILING_DBTP: f64 = -24.0;
/// Maximum configurable true-peak ceiling in dBTP.
pub const MAX_CEILING_DBTP: f64 = 0.0;
/// Minimum configurable lookahead duration in milliseconds.
pub const MIN_LOOKAHEAD_MS: f64 = 0.5;
/// Maximum configurable lookahead duration in milliseconds.
pub const MAX_LOOKAHEAD_MS: f64 = 10.0;
/// Default lookahead duration in milliseconds.
pub const DEFAULT_LOOKAHEAD_MS: f64 = 2.0;
/// Maximum configurable fast release time constant in milliseconds.
const MAX_FAST_RELEASE_MS: f64 = 2_000.0;
/// Maximum configurable slow release time constant in milliseconds.
const MAX_SLOW_RELEASE_MS: f64 = 5_000.0;

/// Configuration parameters for [`apply_bs1770_true_peak_limiter`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TruePeakLimiterConfig {
    /// Brickwall true-peak ceiling in dBTP (`-24.0..=0.0`).
    pub ceiling_dbtp: f64,
    /// Lookahead attack window in milliseconds (`0.5..=10.0`).
    pub lookahead_ms: f64,
    /// Fast transient release time constant in milliseconds (`> 0.0`).
    pub fast_release_ms: f64,
    /// Slow program-dependent release time constant in milliseconds (`>= fast_release_ms`).
    pub slow_release_ms: f64,
}

impl Default for TruePeakLimiterConfig {
    fn default() -> Self {
        Self {
            ceiling_dbtp: -1.0,
            lookahead_ms: DEFAULT_LOOKAHEAD_MS,
            fast_release_ms: 25.0,
            slow_release_ms: 250.0,
        }
    }
}

/// Telemetry report returned by [`apply_bs1770_true_peak_limiter`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TruePeakLimiterReport {
    /// Measured 4× oversampled true peak of the input buffer in dBTP.
    pub input_true_peak_dbtp: f64,
    /// Measured 4× oversampled true peak of the limited output buffer in dBTP.
    pub output_true_peak_dbtp: f64,
    /// Maximum gain reduction applied across all frames in decibels (`>= 0.0`).
    pub max_gain_reduction_db: f64,
    /// Total number of interleaved output samples attenuated (`gain < 1.0`).
    pub samples_attenuated: usize,
    /// Lookahead window length in audio frames.
    pub lookahead_frames: usize,
    /// Total number of audio frames processed.
    pub total_frames: usize,
}

/// Validates sample rate, buffer size/alignment/finiteness, and limiter configuration.
fn validate_inputs(
    samples: &[f32],
    sample_rate: u32,
    channels: usize,
    config: &TruePeakLimiterConfig,
) -> AudioResult<()> {
    if !(MIN_LIMITER_SAMPLE_RATE..=MAX_LIMITER_SAMPLE_RATE).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    if samples.len() > MAX_LIMITER_SAMPLES {
        return Err(AudioError::InvalidArgument(format!(
            "sample count {} exceeds MAX_LIMITER_SAMPLES ({MAX_LIMITER_SAMPLES})",
            samples.len()
        )));
    }
    validate_tp_buffer(samples, channels)?;

    if !config.ceiling_dbtp.is_finite()
        || !(MIN_CEILING_DBTP..=MAX_CEILING_DBTP).contains(&config.ceiling_dbtp)
    {
        return Err(AudioError::InvalidArgument(format!(
            "ceiling_dbtp ({}) must be finite and within {MIN_CEILING_DBTP}..={MAX_CEILING_DBTP}",
            config.ceiling_dbtp
        )));
    }
    if !config.lookahead_ms.is_finite()
        || !(MIN_LOOKAHEAD_MS..=MAX_LOOKAHEAD_MS).contains(&config.lookahead_ms)
    {
        return Err(AudioError::InvalidArgument(format!(
            "lookahead_ms ({}) must be finite and within {MIN_LOOKAHEAD_MS}..={MAX_LOOKAHEAD_MS}",
            config.lookahead_ms
        )));
    }
    if !config.fast_release_ms.is_finite()
        || config.fast_release_ms <= 0.0
        || config.fast_release_ms > MAX_FAST_RELEASE_MS
    {
        return Err(AudioError::InvalidArgument(format!(
            "fast_release_ms ({}) must be finite and within (0.0, {MAX_FAST_RELEASE_MS}]",
            config.fast_release_ms
        )));
    }
    if !config.slow_release_ms.is_finite()
        || config.slow_release_ms < config.fast_release_ms
        || config.slow_release_ms > MAX_SLOW_RELEASE_MS
    {
        return Err(AudioError::InvalidArgument(format!(
            "slow_release_ms ({}) must be finite and within [fast_release_ms, {MAX_SLOW_RELEASE_MS}]",
            config.slow_release_ms
        )));
    }
    Ok(())
}

/// Computes `g_min[i] = min_{k in [i, min(i + lookahead, n - 1)]} g_req[k]` in `O(N)`
/// using a monotonic ascending `VecDeque`.
fn sliding_future_min(g_req: &[f64], lookahead: usize) -> Vec<f64> {
    let n = g_req.len();
    let mut out = vec![1.0_f64; n];
    let mut deque: VecDeque<usize> = VecDeque::with_capacity(lookahead + 2);
    let mut right = 0_usize;

    for (i, slot) in out.iter_mut().enumerate() {
        let win_end = (i + lookahead).min(n - 1);
        while right <= win_end {
            let val = g_req[right];
            while let Some(&back) = deque.back() {
                if g_req[back] >= val {
                    deque.pop_back();
                } else {
                    break;
                }
            }
            deque.push_back(right);
            right += 1;
        }
        while let Some(&front) = deque.front() {
            if front < i {
                deque.pop_front();
            } else {
                break;
            }
        }
        if let Some(&front) = deque.front() {
            *slot = g_req[front];
        }
    }
    out
}

/// Computes causal moving-average attack smoothing over `[max(0, i - L), i]`
/// on the forward-min curve so `g_ma[i] <= g_req[i]` holds at every frame `i`.
///
/// Exact passthrough guarantee: when all `g_min` elements equal `1.0`, `g_ma[i]`
/// returns exact `1.0` with no floating-point drift.
fn causal_moving_average(g_min: &[f64], lookahead: usize) -> Vec<f64> {
    let n = g_min.len();
    let mut out = vec![1.0_f64; n];
    let mut running_sum = 0.0_f64;
    let mut active_below_unity = 0_usize;

    for i in 0..n {
        let add_val = g_min[i];
        running_sum += add_val;
        if add_val < 1.0 {
            active_below_unity += 1;
        }
        if i > lookahead {
            let drop_val = g_min[i - lookahead - 1];
            running_sum -= drop_val;
            if drop_val < 1.0 {
                active_below_unity = active_below_unity.saturating_sub(1);
            }
        }
        let count = (i + 1).min(lookahead + 1);
        if active_below_unity == 0 {
            out[i] = 1.0;
        } else {
            out[i] = (running_sum / count as f64).clamp(0.0, 1.0);
        }
    }
    out
}

/// Applies dual-stage program-dependent release (`fast_release_ms` / `slow_release_ms`)
/// while clamping strictly at or below `g_ma[i]` so the brickwall ceiling is preserved.
fn apply_dual_stage_release(
    g_ma: &[f64],
    sample_rate: u32,
    fast_release_ms: f64,
    slow_release_ms: f64,
) -> Vec<f64> {
    let sr = f64::from(sample_rate);
    let fast_coeff = (-1.0 / (fast_release_ms * 0.001 * sr)).exp();
    let slow_coeff = (-1.0 / (slow_release_ms * 0.001 * sr)).exp();

    let mut fast_env = 1.0_f64;
    let mut slow_env = 1.0_f64;
    let mut out = Vec::with_capacity(g_ma.len());

    for &target in g_ma {
        if target < fast_env {
            fast_env = target;
        } else {
            fast_env = fast_coeff * fast_env + (1.0 - fast_coeff) * target;
        }
        if target < slow_env {
            slow_env = target;
        } else {
            slow_env = slow_coeff * slow_env + (1.0 - slow_coeff) * target;
        }
        let released = fast_env.min(slow_env);
        let gain = if target >= 1.0 && (1.0 - released) < 1e-6 {
            fast_env = 1.0;
            slow_env = 1.0;
            1.0
        } else {
            target.min(released).clamp(0.0, 1.0)
        };
        out.push(gain);
    }
    out
}

/// Applies an ITU-R BS.1770-5 4× oversampled polyphase FIR lookahead true-peak
/// brickwall limiter to interleaved `f32` PCM audio.
///
/// The limiter preserves exact input length and time alignment (zero uncompensated
/// latency shift). When the input true peak never exceeds `config.ceiling_dbtp`,
/// every sample is passed through untouched with `samples_attenuated == 0`.
pub fn apply_bs1770_true_peak_limiter(
    samples: &[f32],
    sample_rate: u32,
    channels: usize,
    config: &TruePeakLimiterConfig,
) -> AudioResult<(Vec<f32>, TruePeakLimiterReport)> {
    validate_inputs(samples, sample_rate, channels, config)?;

    let total_frames = samples.len() / channels;
    let lookahead_frames =
        ((config.lookahead_ms * 0.001 * f64::from(sample_rate)).round() as usize).max(1);

    if total_frames == 0 {
        return Ok((
            Vec::new(),
            TruePeakLimiterReport {
                input_true_peak_dbtp: TP_SILENCE_FLOOR_DBTP,
                output_true_peak_dbtp: TP_SILENCE_FLOOR_DBTP,
                max_gain_reduction_db: 0.0,
                samples_attenuated: 0,
                lookahead_frames,
                total_frames: 0,
            },
        ));
    }

    let peaks = linked_true_peak_envelope_4x(samples, channels);
    let input_max_peak = peaks.iter().copied().fold(0.0_f64, f64::max);
    let input_true_peak_dbtp = linear_to_dbtp(input_max_peak);
    let ceiling_lin = 10.0_f64.powf(config.ceiling_dbtp / 20.0);

    // Fast exact passthrough when no frame exceeds the true-peak ceiling.
    if input_max_peak <= ceiling_lin {
        return Ok((
            samples.to_vec(),
            TruePeakLimiterReport {
                input_true_peak_dbtp,
                output_true_peak_dbtp: input_true_peak_dbtp,
                max_gain_reduction_db: 0.0,
                samples_attenuated: 0,
                lookahead_frames,
                total_frames,
            },
        ));
    }

    let g_req: Vec<f64> = peaks
        .iter()
        .map(|&p| {
            if p > ceiling_lin {
                (ceiling_lin / p).clamp(0.0, 1.0)
            } else {
                1.0
            }
        })
        .collect();

    let g_min = sliding_future_min(&g_req, lookahead_frames);
    let g_ma = causal_moving_average(&g_min, lookahead_frames);
    let gains = apply_dual_stage_release(
        &g_ma,
        sample_rate,
        config.fast_release_ms,
        config.slow_release_ms,
    );

    let mut output = Vec::with_capacity(samples.len());
    let mut samples_attenuated = 0_usize;
    let mut min_gain = 1.0_f64;

    for (frame_idx, &g) in gains.iter().enumerate() {
        if g < min_gain {
            min_gain = g;
        }
        let attenuated = g < 1.0;
        let base = frame_idx * channels;
        for ch in 0..channels {
            let s = f64::from(samples[base + ch]);
            let y = if attenuated {
                samples_attenuated += 1;
                flush_denormal_f64(s * g)
            } else {
                flush_denormal_f64(s)
            };
            output.push(y as f32);
        }
    }

    let output_true_peak_dbtp = measure_true_peak_4x_bs1770(&output, channels)?;
    let max_gain_reduction_db = if min_gain < 1.0 {
        -20.0 * min_gain.max(TP_DENORMAL_FLUSH).log10()
    } else {
        0.0
    };

    Ok((
        output,
        TruePeakLimiterReport {
            input_true_peak_dbtp,
            output_true_peak_dbtp,
            max_gain_reduction_db,
            samples_attenuated,
            lookahead_frames,
            total_frames,
        },
    ))
}
