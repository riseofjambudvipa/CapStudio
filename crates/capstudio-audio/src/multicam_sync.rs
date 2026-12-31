// SPDX-License-Identifier: Apache-2.0

//! Milestone 23.1: Multi-Cam Audio Sync via FFT GCC-PHAT & Clock-Drift Estimator.
//!
//! 1. 300–5000 Hz bandpass pre-filter (cascaded 2nd-order RBJ biquads, `f64` TDF-II state).
//! 2. Pure-Rust radix-2 Cooley-Tukey FFT GCC-PHAT cross-correlation.
//! 3. 3-point parabolic subsample peak interpolation.
//! 4. Peak-to-Sidelobe Ratio (PSR) gating (`psr >= min_psr`, default `6.0`); fails closed.
//! 5. Multi-window lag tracking with OLS + MAD-robust outlier rejection for drift in `ppm`.

use std::f64::consts::FRAC_1_SQRT_2;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::json_mini::{fmt_f64, json_string, parse_json};
use crate::m23_dsp::{BiquadTdf2, radix2_fft_inplace};

/// Default minimum Peak-to-Sidelobe Ratio required to accept a sync lock.
pub const DEFAULT_MIN_PSR: f64 = 6.0;
/// Lower edge of the speech-band pre-filter in Hz.
pub const DEFAULT_BANDPASS_LOW_HZ: f64 = 300.0;
/// Upper edge of the speech-band pre-filter in Hz.
pub const DEFAULT_BANDPASS_HIGH_HZ: f64 = 5_000.0;

const PHAT_EPS: f64 = 1e-12;
const SILENCE_RMS_FLOOR: f64 = 1e-6;
const MAINLOBE_HALF_WIDTH: isize = 8;
const MIN_FFT_LEN: usize = 64;

/// Sync acceptance status for multi-cam audio alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MulticamSyncStatus {
    /// Sync lock passed PSR gating.
    Accepted,
    /// Correlation peak failed PSR confidence threshold.
    LowConfidence,
    /// Reference or target audio was silent / zero-energy.
    Silent,
    /// Audio buffer was too short for GCC-PHAT analysis.
    InsufficientAudio,
}

impl MulticamSyncStatus {
    /// Returns the snake_case wire label used in JSON output.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::LowConfidence => "low_confidence",
            Self::Silent => "silent",
            Self::InsufficientAudio => "insufficient_audio",
        }
    }
}

/// Configuration for GCC-PHAT multi-cam audio sync and drift estimation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MulticamSyncConfig {
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Minimum Peak-to-Sidelobe Ratio required to accept a lock (default `6.0`).
    pub min_psr: f64,
    /// Bandpass lower cutoff in Hz (default `300.0`).
    pub bandpass_low_hz: f64,
    /// Bandpass upper cutoff in Hz (default `5_000.0`).
    pub bandpass_high_hz: f64,
    /// Optional analysis window length in samples for drift estimation (`0` = auto).
    pub window_samples: usize,
    /// Optional hop size in samples between drift windows (`0` = auto, `window / 2`).
    pub hop_samples: usize,
    /// Optional maximum lag search magnitude in samples (`0` = auto).
    pub max_lag_samples: usize,
}

impl Default for MulticamSyncConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            min_psr: DEFAULT_MIN_PSR,
            bandpass_low_hz: DEFAULT_BANDPASS_LOW_HZ,
            bandpass_high_hz: DEFAULT_BANDPASS_HIGH_HZ,
            window_samples: 0,
            hop_samples: 0,
            max_lag_samples: 0,
        }
    }
}

/// Request payload for multi-cam audio synchronization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MulticamSyncRequest {
    /// Mono reference camera audio samples (`f32`).
    pub reference: Vec<f32>,
    /// Mono target camera audio samples (`f32`).
    pub target: Vec<f32>,
    /// Synchronization configuration.
    pub config: MulticamSyncConfig,
}

/// Per-window GCC-PHAT lag measurement used by OLS + MAD clock-drift estimation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowLagEstimate {
    /// Zero-based window index.
    pub window_index: usize,
    /// Window center position in samples relative to start of overlap.
    pub center_sample: f64,
    /// Subsample lag in samples (positive = target delayed relative to reference).
    pub lag_samples: f64,
    /// Peak-to-Sidelobe Ratio for this window.
    pub psr: f64,
    /// Whether this window passed the PSR threshold.
    pub accepted: bool,
    /// Whether this window survived MAD-robust outlier rejection.
    pub inlier: bool,
}

/// Report produced by [`sync_multicam_audio`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MulticamSyncReport {
    /// Whether the sync estimate passed confidence gating.
    pub accepted: bool,
    /// Categorical status (`accepted`, `low_confidence`, `silent`, `insufficient_audio`).
    pub status: MulticamSyncStatus,
    /// Estimated offset in samples at `t = 0` (positive = target delayed vs reference).
    pub offset_samples: f64,
    /// Estimated offset in milliseconds at `t = 0`.
    pub offset_ms: f64,
    /// Estimated clock drift in parts per million (`ppm`).
    pub drift_ppm: f64,
    /// Best Peak-to-Sidelobe Ratio (global or median accepted window).
    pub psr: f64,
    /// Number of drift windows evaluated.
    pub window_count: usize,
    /// Number of windows retained as OLS inliers after MAD rejection.
    pub inlier_count: usize,
    /// Per-window lag estimates.
    pub windows: Vec<WindowLagEstimate>,
}

fn bandpass_filter(samples: &[f32], sr: f64, low_hz: f64, high_hz: f64) -> Vec<f64> {
    let nyquist = sr * 0.45;
    let lo = low_hz.clamp(20.0, (nyquist - 50.0).max(25.0));
    let hi = high_hz.clamp((lo + 50.0).min(nyquist), nyquist.max(lo + 10.0));
    let mut hp = BiquadTdf2::highpass(sr, lo, FRAC_1_SQRT_2);
    let mut lp = BiquadTdf2::lowpass(sr, hi, FRAC_1_SQRT_2);
    samples
        .iter()
        .map(|&s| lp.process(hp.process(if s.is_finite() { s as f64 } else { 0.0 })))
        .collect()
}

fn rms(samples: &[f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|&x| x * x).sum::<f64>() / samples.len() as f64).sqrt()
}

fn gcc_phat_lag(
    ref_win: &[f64],
    tgt_win: &[f64],
    max_lag: usize,
    sr: f64,
    low_hz: f64,
    high_hz: f64,
) -> AudioResult<(f64, f64)> {
    const MAX_FFT_LEN: usize = 1 << 22;
    let win_len = ref_win.len().min(tgt_win.len());
    let n = win_len
        .checked_mul(2)
        .and_then(usize::checked_next_power_of_two)
        .filter(|&len| len <= MAX_FFT_LEN)
        .ok_or_else(|| AudioError::InvalidArgument(format!("multicam sync FFT window ({win_len}) exceeds cap")))?
        .max(MIN_FFT_LEN);
    let (mut x_re, mut x_im) = (vec![0.0_f64; n], vec![0.0_f64; n]);
    let (mut y_re, mut y_im) = (vec![0.0_f64; n], vec![0.0_f64; n]);
    let denom_w = (win_len.saturating_sub(1)).max(1) as f64;
    for i in 0..win_len {
        let w = 0.5 * (1.0 - (std::f64::consts::TAU * i as f64 / denom_w).cos());
        x_re[i] = tgt_win[i] * w;
        y_re[i] = ref_win[i] * w;
    }

    radix2_fft_inplace(&mut x_re, &mut x_im, false)?;
    radix2_fft_inplace(&mut y_re, &mut y_im, false)?;
    let bin_hz = sr / n as f64;
    let k_lo = (low_hz / bin_hz).floor().max(1.0) as usize;
    let k_hi = (high_hz / bin_hz).ceil().min((n / 2) as f64) as usize;
    for k in 0..n {
        let sym_k = if k <= n / 2 { k } else { n - k };
        if sym_k < k_lo || sym_k > k_hi {
            x_re[k] = 0.0;
            x_im[k] = 0.0;
            continue;
        }
        let cr = x_re[k] * y_re[k] + x_im[k] * y_im[k];
        let ci = x_im[k] * y_re[k] - x_re[k] * y_im[k];
        let mag = (cr * cr + ci * ci).sqrt().max(PHAT_EPS);
        x_re[k] = cr / mag;
        x_im[k] = ci / mag;
    }
    radix2_fft_inplace(&mut x_re, &mut x_im, true)?;

    let search = max_lag.min((n / 2).saturating_sub(2)) as isize;
    let lag_idx = |lag: isize| if lag >= 0 { lag as usize } else { (n as isize + lag) as usize };

    let mut best_lag = 0isize;
    let mut peak = f64::NEG_INFINITY;
    for lag in -search..=search {
        let val = x_re[lag_idx(lag)];
        if val > peak {
            peak = val;
            best_lag = lag;
        }
    }

    let (y_m, y_0, y_p) = (x_re[lag_idx(best_lag - 1)], x_re[lag_idx(best_lag)], x_re[lag_idx(best_lag + 1)]);
    let denom = y_m - 2.0 * y_0 + y_p;
    let delta = if denom.abs() > 1e-15 { (0.5 * (y_m - y_p) / denom).clamp(-0.5, 0.5) } else { 0.0 };

    let (mut sum, mut sum_sq, mut count) = (0.0_f64, 0.0_f64, 0usize);
    for lag in -search..=search {
        if (lag - best_lag).abs() <= MAINLOBE_HALF_WIDTH {
            continue;
        }
        let val = x_re[lag_idx(lag)];
        sum += val;
        sum_sq += val * val;
        count += 1;
    }
    let psr = if count > 1 {
        let mean = sum / count as f64;
        let var = (sum_sq / count as f64 - mean * mean).max(0.0);
        (peak - mean) / var.sqrt().max(PHAT_EPS)
    } else {
        0.0
    };
    Ok((best_lag as f64 + delta, psr))
}

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let mid = values.len() / 2;
    if values.len() % 2 == 1 { values[mid] } else { 0.5 * (values[mid - 1] + values[mid]) }
}

fn ols_fit(points: &[(f64, f64)]) -> (f64, f64) {
    if points.len() < 2 {
        return (points.first().map_or(0.0, |p| p.1), 0.0);
    }
    let n = points.len() as f64;
    let mx = points.iter().map(|p| p.0).sum::<f64>() / n;
    let my = points.iter().map(|p| p.1).sum::<f64>() / n;
    let (mut num, mut den) = (0.0_f64, 0.0_f64);
    for &(x, y) in points {
        let dx = x - mx;
        num += dx * (y - my);
        den += dx * dx;
    }
    let slope = if den.abs() > 1e-12 { num / den } else { 0.0 };
    (my - slope * mx, slope)
}

fn fail_report(status: MulticamSyncStatus, psr: f64) -> MulticamSyncReport {
    MulticamSyncReport {
        accepted: false,
        status,
        offset_samples: 0.0,
        offset_ms: 0.0,
        drift_ppm: 0.0,
        psr,
        window_count: 0,
        inlier_count: 0,
        windows: Vec::new(),
    }
}

/// Estimates subsample lag and clock drift (ppm) between reference and target mono audio.
pub fn sync_multicam_audio(request: &MulticamSyncRequest) -> AudioResult<MulticamSyncReport> {
    let cfg = &request.config;
    if !(8_000..=384_000).contains(&cfg.sample_rate) {
        return Err(AudioError::InvalidSampleRate(cfg.sample_rate));
    }
    if !cfg.min_psr.is_finite() || cfg.min_psr <= 0.0 {
        return Err(AudioError::InvalidArgument("min_psr must be finite and > 0.0".to_string()));
    }
    const MAX_MULTICAM_SYNC_SAMPLES: usize = 48_000 * 60;
    if request.reference.len() > MAX_MULTICAM_SYNC_SAMPLES || request.target.len() > MAX_MULTICAM_SYNC_SAMPLES {
        return Err(AudioError::InvalidArgument(format!("multicam sync input exceeds {MAX_MULTICAM_SYNC_SAMPLES} samples")));
    }
    let overlap = request.reference.len().min(request.target.len());
    if overlap < MIN_FFT_LEN {
        return Ok(fail_report(MulticamSyncStatus::InsufficientAudio, 0.0));
    }
    let sr = cfg.sample_rate as f64;
    let ref_f = bandpass_filter(&request.reference[..overlap], sr, cfg.bandpass_low_hz, cfg.bandpass_high_hz);
    let tgt_f = bandpass_filter(&request.target[..overlap], sr, cfg.bandpass_low_hz, cfg.bandpass_high_hz);
    if rms(&ref_f) < SILENCE_RMS_FLOOR || rms(&tgt_f) < SILENCE_RMS_FLOOR {
        return Ok(fail_report(MulticamSyncStatus::Silent, 0.0));
    }

    let max_lag = if cfg.max_lag_samples > 0 { cfg.max_lag_samples.min(overlap / 2) } else { (overlap / 4).max(32) };
    let (global_lag, global_psr) = gcc_phat_lag(&ref_f, &tgt_f, max_lag, sr, cfg.bandpass_low_hz, cfg.bandpass_high_hz)?;

    let win_len = if cfg.window_samples > 0 {
        cfg.window_samples.min(overlap).max(MIN_FFT_LEN)
    } else if overlap >= 16_384 {
        4_096
    } else {
        (overlap / 2).max(MIN_FFT_LEN)
    };
    let hop = if cfg.hop_samples > 0 { cfg.hop_samples.max(MIN_FFT_LEN / 2) } else { (win_len / 2).max(MIN_FFT_LEN / 2) };
    let win_max_lag = max_lag.min(win_len / 2);

    let (mut windows, mut start, mut idx) = (Vec::new(), 0usize, 0usize);
    while start + win_len <= overlap {
        let (r_slice, t_slice) = (&ref_f[start..start + win_len], &tgt_f[start..start + win_len]);
        let (lag, psr) = if rms(r_slice) >= SILENCE_RMS_FLOOR && rms(t_slice) >= SILENCE_RMS_FLOOR {
            gcc_phat_lag(r_slice, t_slice, win_max_lag, sr, cfg.bandpass_low_hz, cfg.bandpass_high_hz)?
        } else {
            (0.0, 0.0)
        };
        let accepted = psr >= cfg.min_psr;
        windows.push(WindowLagEstimate {
            window_index: idx,
            center_sample: start as f64 + win_len as f64 * 0.5,
            lag_samples: lag,
            psr,
            accepted,
            inlier: accepted,
        });
        idx += 1;
        start += hop;
    }

    let accepted_pts: Vec<(usize, f64, f64)> = windows
        .iter()
        .enumerate()
        .filter(|(_, w)| w.accepted)
        .map(|(i, w)| (i, w.center_sample, w.lag_samples))
        .collect();

    if accepted_pts.len() < 2 {
        let ok = global_psr >= cfg.min_psr;
        return Ok(MulticamSyncReport {
            accepted: ok,
            status: if ok { MulticamSyncStatus::Accepted } else { MulticamSyncStatus::LowConfidence },
            offset_samples: global_lag,
            offset_ms: global_lag * 1_000.0 / sr,
            drift_ppm: 0.0,
            psr: global_psr,
            window_count: windows.len(),
            inlier_count: if ok { accepted_pts.len() } else { 0 },
            windows,
        });
    }

    let raw_xy: Vec<(f64, f64)> = accepted_pts.iter().map(|&(_, x, y)| (x, y)).collect();
    let (init_int, init_slope) = ols_fit(&raw_xy);
    let inlier_xy: Vec<(f64, f64)> = if accepted_pts.len() >= 3 {
        let residuals: Vec<f64> = accepted_pts.iter().map(|&(_, x, y)| y - (init_int + init_slope * x)).collect();
        let med = median(&mut residuals.clone());
        let mut abs_dev: Vec<f64> = residuals.iter().map(|&r| (r - med).abs()).collect();
        let thresh = (2.5 * 1.4826 * median(&mut abs_dev)).max(0.25);
        let mut kept = Vec::new();
        for (&(wi, x, y), &res) in accepted_pts.iter().zip(residuals.iter()) {
            let is_inlier = (res - med).abs() <= thresh;
            windows[wi].inlier = is_inlier;
            if is_inlier {
                kept.push((x, y));
            }
        }
        if kept.len() >= 2 { kept } else {
            for &(wi, _, _) in &accepted_pts { windows[wi].inlier = true; }
            raw_xy
        }
    } else {
        raw_xy
    };

    let (offset_samples, slope) = ols_fit(&inlier_xy);
    let mut psrs: Vec<f64> = windows.iter().filter(|w| w.inlier).map(|w| w.psr).collect();
    Ok(MulticamSyncReport {
        accepted: true,
        status: MulticamSyncStatus::Accepted,
        offset_samples,
        offset_ms: offset_samples * 1_000.0 / sr,
        drift_ppm: slope * 1_000_000.0,
        psr: median(&mut psrs).max(global_psr),
        window_count: windows.len(),
        inlier_count: inlier_xy.len(),
        windows,
    })
}

/// JSON FFI entrypoint (`#82`: `capstudio_multicam_sync_json`).
pub fn sync_multicam_audio_json(input_json: &str) -> Result<String, String> {
    let root = parse_json(input_json)?;
    let _ = root.as_object()?;
    let reference = root.get_f32_vec("reference")?.ok_or_else(|| "missing required field 'reference'".to_string())?;
    let target = root.get_f32_vec("target")?.ok_or_else(|| "missing required field 'target'".to_string())?;
    let mut config = MulticamSyncConfig::default();
    if let Some(cv) = root.get("config") {
        let _ = cv.as_object()?;
        if let Some(v) = cv.get_u32("sample_rate")? { config.sample_rate = v; }
        if let Some(v) = cv.get_f64("min_psr")? { config.min_psr = v; }
        if let Some(v) = cv.get_f64("bandpass_low_hz")? { config.bandpass_low_hz = v; }
        if let Some(v) = cv.get_f64("bandpass_high_hz")? { config.bandpass_high_hz = v; }
        if let Some(v) = cv.get_usize("window_samples")? { config.window_samples = v; }
        if let Some(v) = cv.get_usize("hop_samples")? { config.hop_samples = v; }
        if let Some(v) = cv.get_usize("max_lag_samples")? { config.max_lag_samples = v; }
    } else if let Some(v) = root.get_u32("sample_rate")? {
        config.sample_rate = v;
    }

    let report = sync_multicam_audio(&MulticamSyncRequest { reference, target, config }).map_err(|e| e.to_string())?;
    let mut win_json = String::from("[");
    for (i, w) in report.windows.iter().enumerate() {
        if i > 0 { win_json.push(','); }
        win_json.push_str(&format!(
            "{{\"window_index\":{},\"center_sample\":{},\"lag_samples\":{},\"psr\":{},\"accepted\":{},\"inlier\":{}}}",
            w.window_index, fmt_f64(w.center_sample), fmt_f64(w.lag_samples), fmt_f64(w.psr), w.accepted, w.inlier
        ));
    }
    win_json.push(']');
    Ok(format!(
        "{{\"accepted\":{},\"status\":{},\"offset_samples\":{},\"offset_ms\":{},\"drift_ppm\":{},\"psr\":{},\"window_count\":{},\"inlier_count\":{},\"windows\":{}}}",
        report.accepted, json_string(report.status.as_str()), fmt_f64(report.offset_samples), fmt_f64(report.offset_ms),
        fmt_f64(report.drift_ppm), fmt_f64(report.psr), report.window_count, report.inlier_count, win_json
    ))
}
