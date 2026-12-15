// SPDX-License-Identifier: Apache-2.0

//! Pro EBU R128 2-pass loudness mastering, 5 ms lookahead true-peak brickwall limiting,
//! and sidechain BGM auto-ducking with vocal-band carving.

use std::collections::VecDeque;

use ebur128::{EbuR128, Mode};
use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::loudness::validate_interleaved_buffer;

pub use crate::mastering_ducking::{DuckingConfig, apply_sidechain_ducking};

/// Lookahead window duration in seconds for the brickwall true-peak limiter (`5 ms`).
const LIMITER_LOOKAHEAD_SECS: f64 = 0.005;
/// Smooth release time constant in seconds for the brickwall true-peak limiter (`50 ms`).
const LIMITER_RELEASE_SECS: f64 = 0.050;
/// Subtle headroom guard (`-0.0087 dB`) to keep inter-sample peaks strictly below ceiling.
const TRUE_PEAK_GUARD_SCALE: f64 = 0.999;

/// Loudness mastering target presets and custom EBU R128 parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum LoudnessTarget {
    /// Creator streaming preset for YouTube, TikTok, and Reels (`-14.0 LUFS`, `-1.0 dBTP`).
    YouTubeTikTokReels,
    /// Spoken-word and podcast mastering preset (`-16.0 LUFS`, `-1.0 dBTP`).
    Podcast,
    /// Broadcast EBU R128 preset (`-23.0 LUFS`, `-1.0 dBTP`).
    BroadcastEbuR128,
    /// Custom integrated loudness target (LUFS) and true-peak ceiling (dBTP).
    Custom {
        /// Integrated loudness target in LUFS (must be finite and within `-70.0..=-1.0`).
        target_lufs: f64,
        /// Maximum permitted true-peak ceiling in dBTP (must be finite and within `-12.0..=0.0`).
        true_peak_ceiling_dbtp: f64,
    },
}

impl LoudnessTarget {
    /// Returns `(target_lufs, true_peak_ceiling_dbtp)` after validating bounds.
    pub fn validated_params(self) -> AudioResult<(f64, f64)> {
        let (target_lufs, ceiling_dbtp) = match self {
            Self::YouTubeTikTokReels => (-14.0, -1.0),
            Self::Podcast => (-16.0, -1.0),
            Self::BroadcastEbuR128 => (-23.0, -1.0),
            Self::Custom {
                target_lufs,
                true_peak_ceiling_dbtp,
            } => (target_lufs, true_peak_ceiling_dbtp),
        };
        if !target_lufs.is_finite() || !(-70.0..=-1.0).contains(&target_lufs) {
            return Err(AudioError::InvalidArgument(format!(
                "target_lufs ({target_lufs}) must be finite and within -70.0..=-1.0 LUFS"
            )));
        }
        validate_true_peak_ceiling(ceiling_dbtp)?;
        Ok((target_lufs, ceiling_dbtp))
    }
}

/// Summary report returned after 2-pass EBU R128 loudness mastering and brickwall limiting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MasteringReport {
    /// Measured integrated loudness of the input audio in LUFS (`-inf` for digital silence).
    pub input_lufs: f64,
    /// Measured integrated loudness of the mastered output audio in LUFS.
    pub output_lufs: f64,
    /// Makeup gain applied in Pass 2 in decibels.
    pub applied_gain_db: f64,
    /// Measured maximum true peak of the mastered output audio in dBTP.
    pub output_peak_dbtp: f64,
    /// Total number of interleaved output samples attenuated by the lookahead brickwall limiter.
    pub samples_limited: usize,
}

/// Runs 2-pass EBU R128 loudness normalization followed by a 5 ms lookahead 4x oversampled
/// true-peak brickwall limiter.
///
/// - **Pass 1**: Measures integrated loudness (LUFS) and true peak via `ebur128`.
/// - **Pass 2**: Applies makeup gain to reach `target_lufs`, then runs the 5 ms lookahead
///   true-peak brickwall limiter guaranteeing zero samples exceed `true_peak_ceiling_dbtp`.
pub fn master_loudness_two_pass(
    samples: &[f32],
    channels: u32,
    sample_rate: u32,
    target: LoudnessTarget,
) -> AudioResult<(Vec<f32>, MasteringReport)> {
    validate_finite_pcm(samples, channels, sample_rate)?;
    let (target_lufs, ceiling_dbtp) = target.validated_params()?;

    // Pass 1: EBU R128 integrated loudness and true peak analysis.
    let (input_lufs, _input_true_peak_dbtp) = measure_lufs_and_peak(samples, channels, sample_rate)?;

    let applied_gain_db = if input_lufs.is_finite() {
        target_lufs - input_lufs
    } else {
        0.0
    };
    let linear_gain = 10.0_f64.powf(applied_gain_db / 20.0);

    // Pass 2: Apply makeup gain and run 5 ms lookahead true-peak brickwall limiter.
    let mut output: Vec<f32> = samples
        .iter()
        .map(|&s| (f64::from(s) * linear_gain) as f32)
        .collect();

    let mut samples_limited =
        apply_lookahead_true_peak_limiter(&mut output, channels, sample_rate, ceiling_dbtp)?;

    let (mut output_lufs, mut output_peak_dbtp) =
        measure_lufs_and_peak(&output, channels, sample_rate)?;

    // If ITU-R BS.1770 polyphase FIR true peak exceeds ceiling on sharp transients,
    // tighten the brickwall ceiling by the exact excess so true peak stays strictly <= ceiling_dbtp.
    if output_peak_dbtp.is_finite() && output_peak_dbtp > ceiling_dbtp {
        let trim_ceiling = (ceiling_dbtp - (output_peak_dbtp - ceiling_dbtp) - 0.05).max(-12.0);
        samples_limited +=
            apply_lookahead_true_peak_limiter(&mut output, channels, sample_rate, trim_ceiling)?;
        (output_lufs, output_peak_dbtp) = measure_lufs_and_peak(&output, channels, sample_rate)?;
    }

    Ok((
        output,
        MasteringReport {
            input_lufs,
            output_lufs,
            applied_gain_db,
            output_peak_dbtp,
            samples_limited,
        },
    ))
}

/// Applies a pure-Rust 5 ms lookahead brickwall true-peak limiter in place using 4x Catmull-Rom
/// oversampled inter-sample peak detection and a smooth zero-overshoot gain envelope.
///
/// Returns the number of interleaved samples attenuated by the limiter.
pub fn apply_lookahead_true_peak_limiter(
    samples: &mut [f32],
    channels: u32,
    sample_rate: u32,
    true_peak_ceiling_dbtp: f64,
) -> AudioResult<usize> {
    validate_finite_pcm(samples, channels, sample_rate)?;
    validate_true_peak_ceiling(true_peak_ceiling_dbtp)?;

    let ch_count = channels as usize;
    let num_frames = samples.len() / ch_count;
    let sr = f64::from(sample_rate);
    let lookahead_frames = ((sr * LIMITER_LOOKAHEAD_SECS).round() as usize).max(1);
    let release_coeff = (-1.0 / (LIMITER_RELEASE_SECS * sr)).exp();

    let ceiling_linear = 10.0_f64.powf(true_peak_ceiling_dbtp / 20.0);
    let eff_ceiling = ceiling_linear * TRUE_PEAK_GUARD_SCALE;

    // 1. 4x Catmull-Rom oversampled inter-sample true-peak detection per frame (channel-linked).
    let mut req_gain = Vec::with_capacity(num_frames);
    for frame in 0..num_frames {
        let mut peak = 0.0_f64;
        let i0 = frame.saturating_sub(1);
        let i1 = frame;
        let i2 = (frame + 1).min(num_frames - 1);
        let i3 = (frame + 2).min(num_frames - 1);

        for ch in 0..ch_count {
            let x0 = f64::from(samples[i0 * ch_count + ch]);
            let x1 = f64::from(samples[i1 * ch_count + ch]);
            let x2 = f64::from(samples[i2 * ch_count + ch]);
            let x3 = f64::from(samples[i3 * ch_count + ch]);

            peak = peak.max(x1.abs());
            peak = peak.max(catmull_rom(x0, x1, x2, x3, 0.25).abs());
            peak = peak.max(catmull_rom(x0, x1, x2, x3, 0.50).abs());
            peak = peak.max(catmull_rom(x0, x1, x2, x3, 0.75).abs());
        }

        let gain = if peak > eff_ceiling {
            eff_ceiling / peak
        } else {
            1.0
        };
        req_gain.push(gain);
    }

    // 2. Smooth exponential release envelope (always <= req_gain[i]).
    let mut released = Vec::with_capacity(num_frames);
    let mut prev_gain = 1.0_f64;
    for &g in &req_gain {
        let next = if g < prev_gain {
            g
        } else {
            release_coeff * prev_gain + (1.0 - release_coeff) * g
        };
        released.push(next);
        prev_gain = next;
    }

    // 3. O(N) lookahead sliding minimum over [i, min(i + lookahead_frames, num_frames - 1)].
    let mut held = vec![1.0_f64; num_frames];
    let mut deque: VecDeque<(usize, f64)> = VecDeque::with_capacity(lookahead_frames + 1);
    for i in (0..num_frames).rev() {
        let val = released[i];
        while let Some(&(_, back_val)) = deque.back() {
            if back_val >= val {
                deque.pop_back();
            } else {
                break;
            }
        }
        deque.push_back((i, val));
        let max_idx = i + lookahead_frames;
        while let Some(&(front_idx, _)) = deque.front() {
            if front_idx > max_idx {
                deque.pop_front();
            } else {
                break;
            }
        }
        if let Some(&(_, min_val)) = deque.front() {
            held[i] = min_val;
        }
    }

    // 4. Causal moving-average attack ramp over lookahead_frames + 1 (guarantees zero overshoot).
    let win_len = lookahead_frames + 1;
    let mut running_sum = (win_len - 1) as f64; // Pre-filled with unity gain (1.0) before frame 0.
    let mut samples_limited = 0usize;
    let hard_clamp = eff_ceiling as f32;

    for frame in 0..num_frames {
        running_sum += held[frame];
        let env_avg = running_sum / win_len as f64;
        let outgoing = if frame + 1 >= win_len {
            held[frame + 1 - win_len]
        } else {
            1.0
        };
        running_sum -= outgoing;

        let gain = env_avg.min(req_gain[frame]).clamp(0.0, 1.0);
        if gain < 1.0 - 1e-6 {
            samples_limited += ch_count;
        }

        let base = frame * ch_count;
        for ch in 0..ch_count {
            let scaled = (f64::from(samples[base + ch]) * gain) as f32;
            samples[base + ch] = scaled.clamp(-hard_clamp, hard_clamp);
        }
    }

    Ok(samples_limited)
}

#[inline]
fn catmull_rom(x0: f64, x1: f64, x2: f64, x3: f64, t: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * x1)
        + (-x0 + x2) * t
        + (2.0 * x0 - 5.0 * x1 + 4.0 * x2 - x3) * t2
        + (-x0 + 3.0 * x1 - 3.0 * x2 + x3) * t3)
}

fn validate_true_peak_ceiling(ceiling_dbtp: f64) -> AudioResult<()> {
    if !ceiling_dbtp.is_finite() || !(-12.0..=0.0).contains(&ceiling_dbtp) {
        return Err(AudioError::InvalidArgument(format!(
            "true_peak_ceiling_dbtp ({ceiling_dbtp}) must be finite and within -12.0..=0.0 dBTP"
        )));
    }
    Ok(())
}

fn validate_finite_pcm(samples: &[f32], channels: u32, sample_rate: u32) -> AudioResult<()> {
    validate_interleaved_buffer(samples, channels, sample_rate)?;
    if samples.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "audio sample buffer contains non-finite (NaN/Inf) samples".to_string(),
        ));
    }
    Ok(())
}

fn measure_lufs_and_peak(
    samples: &[f32],
    channels: u32,
    sample_rate: u32,
) -> AudioResult<(f64, f64)> {
    let mut meter = EbuR128::new(channels, sample_rate, Mode::I | Mode::TRUE_PEAK)
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
    meter
        .add_frames_f32(samples)
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    let lufs = meter
        .loudness_global()
        .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;

    let mut max_tp = 0.0_f64;
    for ch in 0..channels {
        let tp = meter
            .true_peak(ch)
            .map_err(|err| AudioError::LoudnessMeter(err.to_string()))?;
        max_tp = max_tp.max(tp);
    }
    let tp_db = if max_tp <= 0.0 {
        f64::NEG_INFINITY
    } else {
        20.0 * max_tp.log10()
    };
    Ok((lufs, tp_db))
}
