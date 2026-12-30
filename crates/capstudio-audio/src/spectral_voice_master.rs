// SPDX-License-Identifier: Apache-2.0

//! Milestone 39.3 — Pure-Rust STFT spectral voice mastering pipeline.
//!
//! Implements a 48 kHz COLA STFT (`N=1024`, `hop=256`, periodic `sqrt(Hann)` window)
//! with three independent spectral stages:
//! - Stage A: Lebart spectral-decay late-reverb estimator + Ephraim-Malah decision-directed
//!   a priori SNR gain (`alpha_dd = 0.98`, `G_min = -15 dB`), preserving noisy phase.
//! - Stage B: Split-band dynamic de-esser (`5–10 kHz` vs `300–3000 Hz`, clamped to `<= 8 dB`).
//! - Stage C: Sub-`120 Hz` transient flux-gated plosive suppressor (`20–120 Hz` vs `300–3000 Hz`).

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// STFT frame length in samples (power of two).
pub const STFT_FFT_SIZE: usize = 1024;
/// STFT hop length in samples (75% overlap for COLA with periodic `sqrt(Hann)`).
pub const STFT_HOP_SIZE: usize = 256;
/// Number of unique non-negative frequency bins (`N / 2 + 1`).
pub const STFT_NUM_BINS: usize = STFT_FFT_SIZE / 2 + 1;
/// Hard ceiling for Stage B de-esser attenuation in decibels.
pub const DEESSER_HARD_CAP_DB: f32 = 8.0;
/// Stage A Ephraim-Malah spectral gain floor (`-15 dB`).
pub const DEREVERB_GAIN_FLOOR: f32 = 0.17782794;
/// Stage A decision-directed smoothing factor.
pub const DEREVERB_ALPHA_DD: f32 = 0.98;
/// Denormal flush threshold.
const DENORMAL_FLUSH: f32 = 1e-20;
/// Minimum safe power floor to avoid divide-by-zero.
const EPS_PWR: f32 = 1e-12;

/// Configuration for [`process_spectral_voice_master`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpectralVoiceMasterConfig {
    /// Input PCM sample rate in Hz (default `48_000`).
    pub sample_rate_hz: u32,
    /// Stage A dereverb strength in `[0.0, 1.0]` (default `0.6`).
    pub dereverb_strength: f32,
    /// Estimated room RT60 reverberation decay time in seconds (default `0.5`).
    pub rt60_sec: f32,
    /// Maximum Stage B de-esser attenuation in dB, clamped to `8.0` (default `6.0`).
    pub deesser_max_reduction_db: f32,
    /// Lower edge of the de-esser sibilance band in Hz (default `5000.0`).
    pub deesser_lo_hz: f32,
    /// Upper edge of the de-esser sibilance band in Hz (default `10000.0`).
    pub deesser_hi_hz: f32,
    /// Maximum Stage C plosive attenuation in dB (default `18.0`).
    pub plosive_max_reduction_db: f32,
    /// Upper cutoff frequency of the plosive band in Hz (default `120.0`).
    pub plosive_cutoff_hz: f32,
    /// When `true`, returns a bit-exact `0-LSB` copy of the input signal.
    pub bypass: bool,
}

impl Default for SpectralVoiceMasterConfig {
    fn default() -> Self {
        Self {
            sample_rate_hz: 48_000,
            dereverb_strength: 0.6,
            rt60_sec: 0.5,
            deesser_max_reduction_db: 6.0,
            deesser_lo_hz: 5_000.0,
            deesser_hi_hz: 10_000.0,
            plosive_max_reduction_db: 18.0,
            plosive_cutoff_hz: 120.0,
            bypass: false,
        }
    }
}

/// Output PCM and per-stage telemetry returned by [`process_spectral_voice_master`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpectralVoiceMasterReport {
    /// Processed mono PCM samples (same length as input).
    pub processed_samples: Vec<f32>,
    /// Algorithmic STFT latency in samples (`0` when bypassed).
    pub latency_samples: usize,
    /// Mean Stage A dereverb gain in dB (`0.0` when inactive).
    pub dereverb_avg_gain_db: f32,
    /// Peak Stage B de-esser reduction applied in dB (non-negative).
    pub deesser_peak_reduction_db: f32,
    /// Peak Stage C plosive reduction applied in dB (non-negative).
    pub plosive_peak_reduction_db: f32,
    /// `true` when bit-exact `0-LSB` bypass path was taken.
    pub bypassed: bool,
}

/// In-place iterative radix-2 Cooley-Tukey FFT (`inverse = false` forward, `true` inverse).
fn fft_radix2_inplace(re: &mut [f32], im: &mut [f32], inverse: bool) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n);

    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let sign = if inverse { 1.0_f32 } else { -1.0_f32 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let step = sign * TAU / len as f32;
        let (w_step_im, w_step_re) = step.sin_cos();
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0_f32, 0.0_f32);
            for k in 0..half {
                let u = start + k;
                let v = u + half;
                let tr = wr * re[v] - wi * im[v];
                let ti = wr * im[v] + wi * re[v];
                re[v] = re[u] - tr;
                im[v] = im[u] - ti;
                re[u] += tr;
                im[u] += ti;
                let next_wr = wr * w_step_re - wi * w_step_im;
                wi = wr * w_step_im + wi * w_step_re;
                wr = next_wr;
            }
        }
        len <<= 1;
    }

    if inverse {
        let inv_n = 1.0 / n as f32;
        for (r, i) in re.iter_mut().zip(im.iter_mut()) {
            *r *= inv_n;
            *i *= inv_n;
        }
    }
}

fn periodic_sqrt_hann(n: usize) -> Vec<f32> {
    (0..n).map(|i| (0.5 * (1.0 - (TAU * i as f32 / n as f32).cos())).sqrt()).collect()
}

fn sanitize_sample(x: f32) -> f32 {
    if !x.is_finite() || x.abs() < DENORMAL_FLUSH { 0.0 } else { x }
}

fn db_to_lin(db: f32) -> f32 { 10.0_f32.powf(db / 20.0) }
fn lin_to_db(lin: f32) -> f32 { 20.0 * lin.max(1e-6).log10() }

fn hz_to_bin_range(lo_hz: f32, hi_hz: f32, sr: f32) -> (usize, usize) {
    let bin_hz = sr / STFT_FFT_SIZE as f32;
    let lo = (lo_hz / bin_hz).floor().clamp(0.0, (STFT_NUM_BINS - 1) as f32) as usize;
    let hi = (hi_hz / bin_hz).ceil().clamp(lo as f32, (STFT_NUM_BINS - 1) as f32) as usize;
    (lo, hi)
}

fn band_power(power: &[f32], lo: usize, hi: usize) -> f32 {
    if lo > hi || hi >= power.len() { return 0.0; }
    power[lo..=hi].iter().copied().sum::<f32>() / ((hi - lo + 1) as f32)
}

fn validate_config(cfg: &SpectralVoiceMasterConfig) -> AudioResult<()> {
    if !(8_000..=384_000).contains(&cfg.sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(cfg.sample_rate_hz));
    }
    let checks = [
        ("dereverb_strength", cfg.dereverb_strength, 0.0, 1.0),
        ("rt60_sec", cfg.rt60_sec, 0.01, 10.0),
        ("deesser_max_reduction_db", cfg.deesser_max_reduction_db, 0.0, 24.0),
        ("plosive_max_reduction_db", cfg.plosive_max_reduction_db, 0.0, 36.0),
        ("plosive_cutoff_hz", cfg.plosive_cutoff_hz, 20.0, 400.0),
    ];
    for (name, val, lo, hi) in checks {
        if !val.is_finite() || val < lo || val > hi {
            return Err(AudioError::InvalidArgument(format!(
                "{name} must be finite and within [{lo}, {hi}], got {val}"
            )));
        }
    }
    let nyquist = cfg.sample_rate_hz as f32 * 0.5;
    if !cfg.deesser_lo_hz.is_finite()
        || !cfg.deesser_hi_hz.is_finite()
        || cfg.deesser_lo_hz <= 0.0
        || cfg.deesser_hi_hz <= cfg.deesser_lo_hz
        || cfg.deesser_hi_hz > nyquist
    {
        return Err(AudioError::InvalidArgument(format!(
            "invalid deesser band [{}, {}] Hz for Nyquist {nyquist} Hz",
            cfg.deesser_lo_hz, cfg.deesser_hi_hz
        )));
    }
    Ok(())
}

/// Applies STFT-domain dereverb, split-band dynamic de-essing, and transient plosive suppression.
///
/// When `cfg.bypass` is `true` or all three stage parameters are `0.0`, the input samples are
/// returned bit-identically (`0-LSB` bypass).
pub fn process_spectral_voice_master(
    input: &[f32],
    cfg: &SpectralVoiceMasterConfig,
) -> AudioResult<SpectralVoiceMasterReport> {
    validate_config(cfg)?;

    let all_zero = cfg.dereverb_strength == 0.0
        && cfg.deesser_max_reduction_db == 0.0
        && cfg.plosive_max_reduction_db == 0.0;
    if cfg.bypass || all_zero || input.is_empty() {
        return Ok(SpectralVoiceMasterReport {
            processed_samples: input.to_vec(),
            latency_samples: 0,
            dereverb_avg_gain_db: 0.0,
            deesser_peak_reduction_db: 0.0,
            plosive_peak_reduction_db: 0.0,
            bypassed: cfg.bypass || all_zero,
        });
    }

    const MAX_SPECTRAL_SAMPLES: usize = 48_000 * 60 * 15; // 15 min @ 48 kHz
    if input.len() > MAX_SPECTRAL_SAMPLES {
        return Err(AudioError::InvalidArgument(
            "input audio exceeds 15-minute spectral mastering ceiling".into(),
        ));
    }
    let sr = cfg.sample_rate_hz as f32;
    let window = periodic_sqrt_hann(STFT_FFT_SIZE);
    let pad = STFT_FFT_SIZE - STFT_HOP_SIZE;
    let padded_len = pad
        .checked_add(input.len())
        .and_then(|v| v.checked_add(STFT_FFT_SIZE))
        .ok_or_else(|| AudioError::InvalidArgument("padded STFT buffer length overflow".into()))?;
    let mut padded = vec![0.0_f32; padded_len];
    for (dst, &src) in padded[pad..pad + input.len()].iter_mut().zip(input.iter()) {
        *dst = sanitize_sample(src);
    }

    let mut ola = vec![0.0_f32; padded_len];
    let mut win_sq = vec![0.0_f32; padded_len];
    let mut re = vec![0.0_f32; STFT_FFT_SIZE];
    let mut im = vec![0.0_f32; STFT_FFT_SIZE];
    let mut power = vec![0.0_f32; STFT_NUM_BINS];

    // Stage A state (Lebart spectral decay + Ephraim-Malah decision-directed SNR)
    let hop_sec = STFT_HOP_SIZE as f32 / sr;
    let decay = (-6.0_f32 * 10.0_f32.ln() * hop_sec / cfg.rt60_sec).exp();
    let mut late_psd = vec![0.0_f32; STFT_NUM_BINS];
    let mut prev_gain = vec![1.0_f32; STFT_NUM_BINS];
    let mut prev_gamma = vec![1.0_f32; STFT_NUM_BINS];
    let mut dereverb_db_sum = 0.0_f64;
    let mut dereverb_db_count = 0_u64;

    // Stage B & C band ranges
    let (ref_lo, ref_hi) = hz_to_bin_range(300.0, 3_000.0, sr);
    let (sib_lo, sib_hi) = hz_to_bin_range(cfg.deesser_lo_hz, cfg.deesser_hi_hz, sr);
    let (plo_lo, plo_hi) = hz_to_bin_range(20.0, cfg.plosive_cutoff_hz, sr);
    let deesser_cap_db = cfg.deesser_max_reduction_db.min(DEESSER_HARD_CAP_DB);
    let mut deesser_env_db = 0.0_f32;
    let mut deesser_peak_db = 0.0_f32;
    let mut prev_plo_pwr = 0.0_f32;
    let mut plosive_env_db = 0.0_f32;
    let mut plosive_peak_db = 0.0_f32;

    let mut frame_pos = 0usize;
    while frame_pos + STFT_FFT_SIZE <= padded_len {
        for i in 0..STFT_FFT_SIZE {
            re[i] = padded[frame_pos + i] * window[i];
            im[i] = 0.0;
        }
        fft_radix2_inplace(&mut re, &mut im, false);

        for k in 0..STFT_NUM_BINS {
            power[k] = re[k] * re[k] + im[k] * im[k];
        }

        let mut bin_gains = [1.0_f32; STFT_NUM_BINS];

        // Stage A: Lebart late-reverb subtraction + Ephraim-Malah DD a priori SNR.
        if cfg.dereverb_strength > 0.0 {
            let s = cfg.dereverb_strength;
            for k in 0..STFT_NUM_BINS {
                let p = power[k];
                let r_est = decay * late_psd[k] + (1.0 - decay) * (decay * p).min(late_psd[k]);
                let rev = (r_est * s).max(EPS_PWR);
                let gamma = (p / rev).clamp(0.0, 1e6);
                let xi = DEREVERB_ALPHA_DD * (prev_gain[k] * prev_gain[k] * prev_gamma[k])
                    + (1.0 - DEREVERB_ALPHA_DD) * (gamma - 1.0).max(0.0);
                let em_gain = (xi / (1.0 + xi)).sqrt().max(DEREVERB_GAIN_FLOOR);
                let gain = (1.0 - s * (1.0 - em_gain)).clamp(DEREVERB_GAIN_FLOOR, 1.0);
                bin_gains[k] *= gain;
                prev_gain[k] = em_gain;
                prev_gamma[k] = gamma;
                late_psd[k] = (decay * late_psd[k]).max(p * decay * 0.5);
                dereverb_db_sum += f64::from(lin_to_db(gain));
                dereverb_db_count += 1;
            }
        }

        let ref_pwr = band_power(&power, ref_lo, ref_hi);

        // Stage B: Split-band dynamic de-esser (`deesser_lo_hz..=deesser_hi_hz`).
        if deesser_cap_db > 0.0 {
            let sib_pwr = band_power(&power, sib_lo, sib_hi);
            let ratio = sib_pwr / ref_pwr.max(EPS_PWR);
            let threshold = 0.25_f32;
            let target_db = if sib_pwr > 1e-6 && ratio > threshold {
                (10.0 * (ratio / threshold).log10() * 0.85).clamp(0.0, deesser_cap_db)
            } else {
                0.0
            };
            let coeff = if target_db > deesser_env_db { 0.65 } else { 0.20 };
            deesser_env_db += coeff * (target_db - deesser_env_db);
            deesser_peak_db = deesser_peak_db.max(deesser_env_db);
            if deesser_env_db > 1e-4 {
                let g = db_to_lin(-deesser_env_db);
                for bin_g in &mut bin_gains[sib_lo..=sib_hi] {
                    *bin_g *= g;
                }
            }
        }

        // Stage C: Sub-120 Hz transient flux-gated plosive suppressor.
        if cfg.plosive_max_reduction_db > 0.0 {
            let plo_pwr = band_power(&power, plo_lo, plo_hi);
            let pos_flux = (plo_pwr - prev_plo_pwr).max(0.0);
            let flux_ratio = pos_flux / ref_pwr.max(EPS_PWR);
            let energy_ratio = plo_pwr / ref_pwr.max(EPS_PWR);
            prev_plo_pwr = plo_pwr;
            let is_burst = plo_pwr > 1e-6 && (flux_ratio > 0.15 || energy_ratio > 0.8);
            let target_db = if is_burst {
                let drive = (energy_ratio / 0.8).max(flux_ratio / 0.15).max(1.0);
                (10.0 * drive.log10() * 1.5).clamp(0.0, cfg.plosive_max_reduction_db)
            } else {
                0.0
            };
            let coeff = if target_db > plosive_env_db { 0.80 } else { 0.18 };
            plosive_env_db += coeff * (target_db - plosive_env_db);
            plosive_peak_db = plosive_peak_db.max(plosive_env_db);
            if plosive_env_db > 1e-4 {
                let g = db_to_lin(-plosive_env_db);
                for bin_g in &mut bin_gains[plo_lo..=plo_hi] {
                    *bin_g *= g;
                }
            }
        }

        // Zero-phase magnitude gain preserving noisy phase + Hermitian symmetry.
        for (k, &g) in bin_gains.iter().enumerate() {
            re[k] *= g;
            im[k] *= g;
        }
        for k in 1..(STFT_FFT_SIZE / 2) {
            let m = STFT_FFT_SIZE - k;
            re[m] = re[k];
            im[m] = -im[k];
        }

        fft_radix2_inplace(&mut re, &mut im, true);
        for i in 0..STFT_FFT_SIZE {
            let w = window[i];
            ola[frame_pos + i] += re[i] * w;
            win_sq[frame_pos + i] += w * w;
        }
        frame_pos += STFT_HOP_SIZE;
    }

    let mut processed = Vec::with_capacity(input.len());
    for i in 0..input.len() {
        let idx = pad + i;
        let denom = win_sq[idx];
        let val = if denom > 1e-6 { ola[idx] / denom } else { 0.0 };
        processed.push(sanitize_sample(val));
    }

    let avg_dereverb_db = if dereverb_db_count > 0 {
        (dereverb_db_sum / dereverb_db_count as f64) as f32
    } else {
        0.0
    };

    Ok(SpectralVoiceMasterReport {
        processed_samples: processed,
        latency_samples: STFT_FFT_SIZE - STFT_HOP_SIZE,
        dereverb_avg_gain_db: avg_dereverb_db,
        deesser_peak_reduction_db: deesser_peak_db,
        plosive_peak_reduction_db: plosive_peak_db,
        bypassed: false,
    })
}
