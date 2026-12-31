// SPDX-License-Identifier: Apache-2.0

//! Milestone 23.4: Dynamic EQ, Split-Band De-Esser & Spectral Dialogue Isolation.
//!
//! 1. Transposed Direct Form II (`f64` state, denormal-flushed) RBJ peaking Dynamic EQ
//!    with per-band bandpass RMS sidechain envelope followers.
//! 2. Split-band sibilance-ratio De-Esser (`4.5–9.0 kHz` vs broadband energy).
//! 3. STFT (`N=1024`, 75% overlap Hann OLA, pure-Rust radix-2 FFT) Berouti
//!    over-subtraction dialogue isolator with spectral floor `beta >= 0.005`.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::json_mini::{fmt_f32, fmt_f64, parse_json};
pub use crate::m23_dsp::DENORMAL_FLUSH_THRESHOLD;
use crate::m23_dsp::{BiquadTdf2, flush_denormal, radix2_fft_inplace};

/// STFT frame size for Berouti dialogue isolation.
pub const ISOLATE_FFT_SIZE: usize = 1_024;
/// STFT hop size (`75%` overlap for `N = 1024`).
pub const ISOLATE_HOP_SIZE: usize = 256;
/// Minimum allowed Berouti spectral floor (`beta`).
pub const MIN_SPECTRAL_FLOOR_BETA: f32 = 0.005;
/// Maximum mono sample count per Dynamic EQ + Dialogue Isolate call (60s @ 48 kHz).
pub const MAX_DYNAMIC_EQ_SAMPLES: usize = 48_000 * 60;
/// Maximum simultaneous Dynamic EQ bands per call.
pub const MAX_DYNAMIC_EQ_BANDS: usize = 64;

#[inline]
fn ms_to_coeff(ms: f64, sr: f64) -> f64 {
    if ms <= 0.0 { 0.0 } else { (-1.0 / (ms * 0.001 * sr)).exp() }
}

/// Configuration for a single dynamic peaking EQ band.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DynamicEqBandConfig {
    /// Center frequency in Hz.
    pub freq_hz: f32,
    /// Filter quality factor (`Q`).
    pub q: f32,
    /// Sidechain RMS activation threshold in dBFS.
    pub threshold_db: f32,
    /// Maximum dynamic attenuation magnitude in dB (`>= 0.0`).
    pub max_cut_db: f32,
    /// Sidechain attack time constant in ms.
    pub attack_ms: f32,
    /// Sidechain release time constant in ms.
    pub release_ms: f32,
    /// Whether this band is enabled.
    pub enabled: bool,
}

impl Default for DynamicEqBandConfig {
    fn default() -> Self {
        Self { freq_hz: 1_000.0, q: 2.0, threshold_db: -24.0, max_cut_db: 12.0, attack_ms: 5.0, release_ms: 80.0, enabled: true }
    }
}

/// Configuration for the split-band sibilance-ratio de-esser (`4.5–9.0 kHz`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SplitDeEsserConfig {
    /// Whether the de-esser stage is enabled.
    pub enabled: bool,
    /// Lower edge of the sibilance detection band in Hz (default `4_500.0`).
    pub low_hz: f32,
    /// Upper edge of the sibilance detection band in Hz (default `9_000.0`).
    pub high_hz: f32,
    /// Sibilance-to-broadband energy ratio threshold (`0.0..=1.0`, default `0.30`).
    pub ratio_threshold: f32,
    /// Maximum sibilance attenuation in dB (default `12.0`).
    pub max_reduction_db: f32,
    /// Attack time constant in ms (default `1.5`).
    pub attack_ms: f32,
    /// Release time constant in ms (default `45.0`).
    pub release_ms: f32,
}

impl Default for SplitDeEsserConfig {
    fn default() -> Self {
        Self { enabled: true, low_hz: 4_500.0, high_hz: 9_000.0, ratio_threshold: 0.30, max_reduction_db: 12.0, attack_ms: 1.5, release_ms: 45.0 }
    }
}

/// Configuration for STFT Berouti over-subtraction dialogue isolation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DialogueIsolateConfig {
    /// Whether STFT dialogue isolation is enabled.
    pub enabled: bool,
    /// Berouti over-subtraction factor `alpha` (`1.0..=6.0`, default `2.5`).
    pub over_subtraction_alpha: f32,
    /// Spectral floor `beta` (enforced `>= 0.005`, default `0.02`).
    pub spectral_floor_beta: f32,
    /// Number of quietest STFT frames used to estimate noise PSD (default `8`).
    pub noise_profile_frames: usize,
}

impl Default for DialogueIsolateConfig {
    fn default() -> Self {
        Self { enabled: true, over_subtraction_alpha: 2.5, spectral_floor_beta: 0.02, noise_profile_frames: 8 }
    }
}

/// Request payload for [`process_dynamic_eq_isolate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicEqIsolateRequest {
    /// Mono input PCM samples (`f32`).
    pub samples: Vec<f32>,
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Parametric dynamic EQ bands.
    pub eq_bands: Vec<DynamicEqBandConfig>,
    /// Split-band de-esser configuration.
    pub deesser: SplitDeEsserConfig,
    /// STFT dialogue isolation configuration.
    pub isolate: DialogueIsolateConfig,
}

/// Output and telemetry report from [`process_dynamic_eq_isolate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicEqIsolateReport {
    /// Processed mono PCM samples (`f32`, finite and denormal-flushed).
    pub output: Vec<f32>,
    /// Maximum gain reduction applied per dynamic EQ band in dB.
    pub eq_max_reduction_db: Vec<f32>,
    /// Maximum gain reduction applied by the split-band de-esser in dB.
    pub deesser_max_reduction_db: f32,
    /// Effective Berouti spectral floor `beta` applied (`>= 0.005`).
    pub effective_spectral_floor_beta: f32,
    /// Number of STFT frames processed during dialogue isolation.
    pub stft_frames_processed: usize,
    /// Peak absolute sample amplitude in the output buffer.
    pub peak_abs: f32,
}

fn apply_dynamic_eq_band(buf: &mut [f64], sr: f64, band: &DynamicEqBandConfig) -> f32 {
    if !band.enabled || band.max_cut_db <= 0.0 {
        return 0.0;
    }
    let att = ms_to_coeff(band.attack_ms as f64, sr);
    let rel = ms_to_coeff(band.release_ms as f64, sr);
    let mut sidechain = BiquadTdf2::bandpass(sr, band.freq_hz as f64, band.q as f64);
    let mut filter = BiquadTdf2::identity();
    let (mut env_sq, mut smoothed_cut, mut max_cut) = (0.0_f64, 0.0_f64, 0.0_f64);
    let thresh = band.threshold_db as f64;
    let max_cut_cap = band.max_cut_db.clamp(0.0, 48.0) as f64;

    for sample in buf.iter_mut() {
        let sc = sidechain.process(*sample);
        let p = sc * sc;
        let coeff = if p > env_sq { att } else { rel };
        env_sq = flush_denormal(coeff * env_sq + (1.0 - coeff) * p);
        let env_db = 20.0 * env_sq.sqrt().max(1e-12).log10();
        let target_cut = if env_db > thresh { (env_db - thresh).min(max_cut_cap) } else { 0.0 };
        let c_gain = if target_cut > smoothed_cut { att } else { rel };
        smoothed_cut = flush_denormal(c_gain * smoothed_cut + (1.0 - c_gain) * target_cut);
        max_cut = max_cut.max(smoothed_cut);
        filter.set_peaking(sr, band.freq_hz as f64, band.q as f64, -smoothed_cut);
        *sample = flush_denormal(filter.process(*sample));
    }
    max_cut as f32
}

fn apply_split_deesser(buf: &mut [f64], sr: f64, cfg: &SplitDeEsserConfig) -> f32 {
    if !cfg.enabled || cfg.max_reduction_db <= 0.0 {
        return 0.0;
    }
    let nyq = sr * 0.45;
    let lo = (cfg.low_hz as f64).clamp(1_000.0, (nyq - 200.0).max(1_200.0));
    let hi = (cfg.high_hz as f64).clamp((lo + 200.0).min(nyq), nyq.max(lo + 50.0));
    let mut hp = BiquadTdf2::highpass(sr, lo, FRAC_1_SQRT_2);
    let mut lp = BiquadTdf2::lowpass(sr, hi, FRAC_1_SQRT_2);
    let att = ms_to_coeff(cfg.attack_ms as f64, sr);
    let rel = ms_to_coeff(cfg.release_ms as f64, sr);
    let ratio_thr = (cfg.ratio_threshold as f64).clamp(0.01, 0.99);
    let max_red = (cfg.max_reduction_db as f64).clamp(0.0, 36.0);
    let (mut sib_sq, mut bb_sq, mut smoothed_red_db, mut max_red_seen) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);

    for sample in buf.iter_mut() {
        let x = *sample;
        let sib = lp.process(hp.process(x));
        let rest = x - sib;
        let (sp, bp) = (sib * sib, x * x);
        let s_coeff = if sp > sib_sq { att } else { rel };
        let b_coeff = if bp > bb_sq { att } else { rel };
        sib_sq = flush_denormal(s_coeff * sib_sq + (1.0 - s_coeff) * sp);
        bb_sq = flush_denormal(b_coeff * bb_sq + (1.0 - b_coeff) * bp);
        let ratio = sib_sq / bb_sq.max(1e-12);
        let target_red_db = if ratio > ratio_thr {
            ((ratio - ratio_thr) / (1.0 - ratio_thr)).clamp(0.0, 1.0) * max_red
        } else {
            0.0
        };
        let r_coeff = if target_red_db > smoothed_red_db { att } else { rel };
        smoothed_red_db = flush_denormal(r_coeff * smoothed_red_db + (1.0 - r_coeff) * target_red_db);
        max_red_seen = max_red_seen.max(smoothed_red_db);
        *sample = flush_denormal(rest + sib * 10.0_f64.powf(-smoothed_red_db / 20.0));
    }
    max_red_seen as f32
}

fn apply_stft_berouti_isolation(buf: &mut [f64], cfg: &DialogueIsolateConfig) -> AudioResult<usize> {
    if !cfg.enabled || buf.len() < ISOLATE_FFT_SIZE {
        return Ok(0);
    }
    let (n, hop) = (ISOLATE_FFT_SIZE, ISOLATE_HOP_SIZE);
    let alpha = (cfg.over_subtraction_alpha as f64).clamp(1.0, 6.0);
    let beta = (cfg.spectral_floor_beta as f64).clamp(MIN_SPECTRAL_FLOOR_BETA as f64, 1.0);
    let hann: Vec<f64> = (0..n).map(|i| 0.5 * (1.0 - (TAU * i as f64 / n as f64).cos())).collect();
    let frame_count = (buf.len() - n) / hop + 1;
    let total_bins = frame_count
        .checked_mul(n)
        .ok_or_else(|| AudioError::InvalidArgument("STFT bin count overflow".into()))?;
    let mut frames_re = vec![0.0_f64; total_bins];
    let mut frames_im = vec![0.0_f64; total_bins];
    let mut frame_energies = Vec::with_capacity(frame_count);

    for fi in 0..frame_count {
        let start = fi * hop;
        let off = fi * n;
        let re = &mut frames_re[off..off + n];
        let im = &mut frames_im[off..off + n];
        for i in 0..n {
            re[i] = buf[start + i] * hann[i];
        }
        radix2_fft_inplace(re, im, false)?;
        let energy: f64 = (0..=n / 2).map(|k| re[k] * re[k] + im[k] * im[k]).sum();
        frame_energies.push((fi, energy));
    }

    frame_energies.sort_by(|a, b| a.1.total_cmp(&b.1));
    let prof_n = cfg.noise_profile_frames.clamp(1, frame_count.max(1));
    let mut noise_psd = vec![0.0_f64; n];
    for &(fi, _) in frame_energies.iter().take(prof_n) {
        let off = fi * n;
        let re = &frames_re[off..off + n];
        let im = &frames_im[off..off + n];
        for k in 0..n {
            noise_psd[k] += re[k] * re[k] + im[k] * im[k];
        }
    }
    for v in &mut noise_psd {
        *v /= prof_n as f64;
    }

    let (mut out_acc, mut win_acc) = (vec![0.0_f64; buf.len()], vec![0.0_f64; buf.len()]);
    for fi in 0..frame_count {
        let off = fi * n;
        let re = &mut frames_re[off..off + n];
        let im = &mut frames_im[off..off + n];
        for k in 0..n {
            let p_noisy = re[k] * re[k] + im[k] * im[k];
            let p_noise = noise_psd[k];
            let p_clean = (p_noisy - alpha * p_noise).max(beta * p_noise);
            let gain = if p_noisy > DENORMAL_FLUSH_THRESHOLD {
                (p_clean / p_noisy).sqrt().clamp(beta, 1.0)
            } else {
                beta
            };
            re[k] = flush_denormal(re[k] * gain);
            im[k] = flush_denormal(im[k] * gain);
        }
        radix2_fft_inplace(re, im, true)?;
        let start = fi * hop;
        for i in 0..n {
            out_acc[start + i] += re[i] * hann[i];
            win_acc[start + i] += hann[i] * hann[i];
        }
    }
    for (dst, (&acc, &wsum)) in buf.iter_mut().zip(out_acc.iter().zip(win_acc.iter())) {
        *dst = if wsum > 1e-8 { flush_denormal(acc / wsum) } else { flush_denormal(*dst) };
    }
    Ok(frame_count)
}

/// Runs Dynamic EQ, Split-Band De-Esser, and STFT Berouti Dialogue Isolation on mono audio.
pub fn process_dynamic_eq_isolate(request: &DynamicEqIsolateRequest) -> AudioResult<DynamicEqIsolateReport> {
    if !(8_000..=384_000).contains(&request.sample_rate) {
        return Err(AudioError::InvalidSampleRate(request.sample_rate));
    }
    if request.samples.len() > MAX_DYNAMIC_EQ_SAMPLES {
        return Err(AudioError::InvalidArgument(format!(
            "samples length {} exceeds {MAX_DYNAMIC_EQ_SAMPLES} cap",
            request.samples.len()
        )));
    }
    if request.eq_bands.len() > MAX_DYNAMIC_EQ_BANDS {
        return Err(AudioError::InvalidArgument(format!(
            "eq_bands length {} exceeds {MAX_DYNAMIC_EQ_BANDS} cap",
            request.eq_bands.len()
        )));
    }
    if !request.isolate.spectral_floor_beta.is_finite()
        || !(0.0..=1.0).contains(&request.isolate.spectral_floor_beta)
    {
        return Err(AudioError::InvalidArgument(
            "spectral_floor_beta must be finite in [0.0, 1.0]".into(),
        ));
    }
    let sr = request.sample_rate as f64;
    let mut work: Vec<f64> = request.samples.iter().map(|&s| flush_denormal(s as f64)).collect();
    let eq_max_reduction_db: Vec<f32> = request.eq_bands.iter().map(|b| apply_dynamic_eq_band(&mut work, sr, b)).collect();
    let deesser_max_reduction_db = apply_split_deesser(&mut work, sr, &request.deesser);
    let effective_beta = request.isolate.spectral_floor_beta.clamp(MIN_SPECTRAL_FLOOR_BETA, 1.0);
    let stft_frames_processed = apply_stft_berouti_isolation(&mut work, &request.isolate)?;

    let mut peak_abs = 0.0_f32;
    let output: Vec<f32> = work
        .into_iter()
        .map(|v| {
            let clean = flush_denormal(v) as f32;
            peak_abs = peak_abs.max(clean.abs());
            clean
        })
        .collect();

    Ok(DynamicEqIsolateReport {
        output,
        eq_max_reduction_db,
        deesser_max_reduction_db,
        effective_spectral_floor_beta: effective_beta,
        stft_frames_processed,
        peak_abs,
    })
}

/// JSON FFI entrypoint (`#85`: `capstudio_dynamic_eq_isolate_json`).
pub fn process_dynamic_eq_isolate_json(input_json: &str) -> Result<String, String> {
    let root = parse_json(input_json)?;
    let _ = root.as_object()?;
    let samples = root.get_f32_vec("samples")?.ok_or_else(|| "missing required field 'samples'".to_string())?;
    let sample_rate = root.get_u32("sample_rate")?.unwrap_or(48_000);

    let mut eq_bands = Vec::new();
    if let Some(arr) = root.get_array("eq_bands")? {
        for item in arr {
            let _ = item.as_object()?;
            let mut b = DynamicEqBandConfig::default();
            if let Some(v) = item.get_f32("freq_hz")? { b.freq_hz = v; }
            if let Some(v) = item.get_f32("q")? { b.q = v; }
            if let Some(v) = item.get_f32("threshold_db")? { b.threshold_db = v; }
            if let Some(v) = item.get_f32("max_cut_db")? { b.max_cut_db = v; }
            if let Some(v) = item.get_f32("attack_ms")? { b.attack_ms = v; }
            if let Some(v) = item.get_f32("release_ms")? { b.release_ms = v; }
            if let Some(v) = item.get_bool("enabled")? { b.enabled = v; }
            eq_bands.push(b);
        }
    }

    let mut deesser = SplitDeEsserConfig::default();
    if let Some(dv) = root.get("deesser") {
        let _ = dv.as_object()?;
        if let Some(v) = dv.get_bool("enabled")? { deesser.enabled = v; }
        if let Some(v) = dv.get_f32("low_hz")? { deesser.low_hz = v; }
        if let Some(v) = dv.get_f32("high_hz")? { deesser.high_hz = v; }
        if let Some(v) = dv.get_f32("ratio_threshold")? { deesser.ratio_threshold = v; }
        if let Some(v) = dv.get_f32("max_reduction_db")? { deesser.max_reduction_db = v; }
        if let Some(v) = dv.get_f32("attack_ms")? { deesser.attack_ms = v; }
        if let Some(v) = dv.get_f32("release_ms")? { deesser.release_ms = v; }
    }

    let mut isolate = DialogueIsolateConfig::default();
    if let Some(iv) = root.get("isolate") {
        let _ = iv.as_object()?;
        if let Some(v) = iv.get_bool("enabled")? { isolate.enabled = v; }
        if let Some(v) = iv.get_f32("over_subtraction_alpha")? { isolate.over_subtraction_alpha = v; }
        if let Some(v) = iv.get_f32("spectral_floor_beta")? { isolate.spectral_floor_beta = v; }
        if let Some(v) = iv.get_usize("noise_profile_frames")? { isolate.noise_profile_frames = v; }
    }

    let report = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples, sample_rate, eq_bands, deesser, isolate,
    }).map_err(|e| e.to_string())?;

    let out_arr: Vec<String> = report.output.iter().map(|&s| fmt_f32(s)).collect();
    let eq_arr: Vec<String> = report.eq_max_reduction_db.iter().map(|&r| fmt_f32(r)).collect();
    Ok(format!(
        "{{\"output\":[{}],\"eq_max_reduction_db\":[{}],\"deesser_max_reduction_db\":{},\"effective_spectral_floor_beta\":{},\"stft_frames_processed\":{},\"peak_abs\":{}}}",
        out_arr.join(","), eq_arr.join(","), fmt_f32(report.deesser_max_reduction_db),
        fmt_f64(report.effective_spectral_floor_beta as f64), report.stft_frames_processed, fmt_f32(report.peak_abs)
    ))
}
