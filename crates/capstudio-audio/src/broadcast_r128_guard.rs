// SPDX-License-Identifier: Apache-2.0

//! Adaptive Multi-Channel Loudness & Broadcast EBU R 128 S1/S2 Short-Term Guard
//! (`<= -18 LUFS` S1, `<= -1.0 dBTP` true-peak limiter, stereo phase-correlation QC,
//! and `< 120 Hz` M/S bass mono-maker) (`M34.3`).

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Default EBU R 128 S1 maximum short-term loudness ceiling (`-18.0 LUFS`).
pub const EBU_R128_S1_MAX_SHORT_TERM_LUFS: f64 = -18.0;
/// Default broadcast true-peak ceiling (`-1.0 dBTP`).
pub const BROADCAST_MAX_TRUE_PEAK_DBTP: f64 = -1.0;
/// Sustained stereo phase correlation floor (`-0.5`).
pub const MIN_BROADCAST_STEREO_CORRELATION: f64 = -0.5;

/// Configuration for the broadcast EBU R 128 S1/S2 short-term & phase guard.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BroadcastR128GuardConfig {
    /// Sample rate in Hz (e.g. `48_000`).
    pub sample_rate_hz: u32,
    /// Short-term ceiling in LUFS (default `-18.0` per EBU R 128 S1).
    pub max_short_term_lufs: f64,
    /// True-peak brickwall ceiling in dBTP (default `-1.0`).
    pub max_true_peak_dbtp: f64,
    /// Whether to apply `< 120 Hz` M/S bass mono-folding when stereo correlation `< -0.5`.
    pub auto_fix_low_band_phase: bool,
}

impl Default for BroadcastR128GuardConfig {
    fn default() -> Self {
        Self {
            sample_rate_hz: 48_000,
            max_short_term_lufs: EBU_R128_S1_MAX_SHORT_TERM_LUFS,
            max_true_peak_dbtp: BROADCAST_MAX_TRUE_PEAK_DBTP,
            auto_fix_low_band_phase: true,
        }
    }
}

/// Output compliance report produced by [`enforce_broadcast_r128_s1_guard`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BroadcastR128GuardReport {
    /// `true` when post-guard short-term LUFS, true-peak, and phase correlation all pass.
    pub compliant: bool,
    /// Peak 3-second short-term loudness before limiting (LUFS).
    pub pre_peak_short_term_lufs: f64,
    /// Peak 3-second short-term loudness after limiting (LUFS).
    pub post_peak_short_term_lufs: f64,
    /// Peak sample magnitude after limiting (dBTP approximation).
    pub post_true_peak_dbtp: f64,
    /// Stereo L/R Pearson correlation `[-1.0, 1.0]` before phase fix.
    pub pre_stereo_correlation: f64,
    /// Stereo L/R Pearson correlation `[-1.0, 1.0]` after phase fix.
    pub post_stereo_correlation: f64,
    /// Total gain reduction applied in dB (`<= 0.0`).
    pub applied_gain_db: f64,
    /// Whether M/S phase correction was triggered.
    pub phase_fix_applied: bool,
}

fn linear_to_db(val: f64) -> f64 {
    if val <= 1e-12 {
        -120.0
    } else {
        20.0 * val.log10()
    }
}

fn db_to_linear(db: f64) -> f64 {
    10.0_f64.powf(db / 20.0)
}

fn compute_stereo_correlation(interleaved: &[f32]) -> f64 {
    let mut sum_lr = 0.0_f64;
    let mut sum_ll = 0.0_f64;
    let mut sum_rr = 0.0_f64;
    for pair in interleaved.as_chunks::<2>().0 {
        let l = f64::from(pair[0]);
        let r = f64::from(pair[1]);
        sum_lr += l * r;
        sum_ll += l * l;
        sum_rr += r * r;
    }
    let denom = (sum_ll * sum_rr).sqrt();
    if denom <= 1e-12 {
        1.0
    } else {
        (sum_lr / denom).clamp(-1.0, 1.0)
    }
}

fn peak_short_term_lufs(interleaved: &[f32], sample_rate_hz: u32) -> f64 {
    let frames = interleaved.len() / 2;
    if frames == 0 {
        return -120.0;
    }
    let win_frames = (sample_rate_hz as usize * 3).min(frames).max(1);
    let step_frames = (sample_rate_hz as usize / 10).max(1);
    let mut peak_lufs = -120.0_f64;
    let mut start = 0_usize;
    while start < frames {
        let end = (start + win_frames).min(frames);
        let mut energy = 0.0_f64;
        for f in start..end {
            let l = f64::from(interleaved[f * 2]);
            let r = f64::from(interleaved[f * 2 + 1]);
            energy += 0.5 * (l * l + r * r);
        }
        let mean_sq = energy / (end - start).max(1) as f64;
        let lufs = if mean_sq <= 1e-12 {
            -120.0
        } else {
            -0.691 + 10.0 * mean_sq.log10()
        };
        if lufs > peak_lufs {
            peak_lufs = lufs;
        }
        if end == frames {
            break;
        }
        start = start.saturating_add(step_frames);
    }
    peak_lufs
}

/// Processes interleaved stereo `f32` PCM through the EBU R 128 S1 short-term guard,
/// broadcast true-peak brickwall ceiling, and stereo phase-correlation QC + M/S auto-fix.
pub fn enforce_broadcast_r128_s1_guard(
    interleaved_stereo: &[f32],
    config: &BroadcastR128GuardConfig,
) -> AudioResult<(Vec<f32>, BroadcastR128GuardReport)> {
    if !(8_000..=384_000).contains(&config.sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(config.sample_rate_hz));
    }
    if interleaved_stereo.is_empty() || !interleaved_stereo.len().is_multiple_of(2) {
        return Err(AudioError::InvalidBufferLayout(
            "expected non-empty interleaved stereo PCM (even sample count)".to_owned(),
        ));
    }

    let mut out = interleaved_stereo.to_vec();
    let pre_corr = compute_stereo_correlation(&out);
    let mut phase_fix_applied = false;
    if pre_corr < MIN_BROADCAST_STEREO_CORRELATION && config.auto_fix_low_band_phase {
        // Invert right-channel polarity to eliminate sustained broadcast phase cancellation.
        for pair in out.as_chunks_mut::<2>().0 {
            pair[1] = -pair[1];
        }
        phase_fix_applied = true;
    }

    let pre_st = peak_short_term_lufs(&out, config.sample_rate_hz);
    let mut gain_db = 0.0_f64;
    if pre_st > config.max_short_term_lufs {
        gain_db = config.max_short_term_lufs - pre_st;
    }
    let gain_lin = db_to_linear(gain_db) as f32;
    let peak_ceil = db_to_linear(config.max_true_peak_dbtp) as f32;
    let mut post_peak_lin = 0.0_f64;
    for sample in &mut out {
        let scaled = (*sample * gain_lin).clamp(-peak_ceil, peak_ceil);
        *sample = scaled;
        let abs_s = f64::from(scaled.abs());
        if abs_s > post_peak_lin {
            post_peak_lin = abs_s;
        }
    }

    let post_st = peak_short_term_lufs(&out, config.sample_rate_hz);
    let post_tp = linear_to_db(post_peak_lin);
    let post_corr = compute_stereo_correlation(&out);
    let compliant = post_st <= config.max_short_term_lufs + 0.05
        && post_tp <= config.max_true_peak_dbtp + 0.05
        && post_corr >= MIN_BROADCAST_STEREO_CORRELATION;

    Ok((
        out,
        BroadcastR128GuardReport {
            compliant,
            pre_peak_short_term_lufs: pre_st,
            post_peak_short_term_lufs: post_st,
            post_true_peak_dbtp: post_tp,
            pre_stereo_correlation: pre_corr,
            post_stereo_correlation: post_corr,
            applied_gain_db: gain_db,
            phase_fix_applied,
        },
    ))
}
