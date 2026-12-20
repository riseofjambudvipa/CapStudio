// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust, Zero-GPL 3-band Linkwitz-Riley 4th-order (LR4) multiband dynamics
//! processor with phase-aligned crossover recombination and per-band soft-knee
//! RMS envelope compression.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

const MIN_SAMPLE_RATE_HZ: u32 = 8_000;
const MAX_SAMPLE_RATE_HZ: u32 = 384_000;
const MIN_CROSSOVER_HZ: f32 = 20.0;
const SILENCE_FLOOR_DBFS: f64 = -120.0;
const RMS_WINDOW_SECS: f64 = 0.010;
const MIN_ENV_EPS: f64 = 1e-12;

/// Compression parameters for a single frequency band.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BandDynamicsConfig {
    /// RMS threshold in dBFS above which compression engages.
    pub threshold_db: f32,
    /// Compression ratio (`>= 1.0`; `1.0` disables gain reduction).
    pub ratio: f32,
    /// Soft-knee width in dB (`>= 0.0`; `0.0` produces a hard knee).
    pub knee_db: f32,
    /// Envelope attack time constant in milliseconds (`> 0.0`).
    pub attack_ms: f32,
    /// Envelope release time constant in milliseconds (`> 0.0`).
    pub release_ms: f32,
    /// Static post-compression makeup gain in dB.
    pub makeup_gain_db: f32,
}

impl Default for BandDynamicsConfig {
    fn default() -> Self {
        Self { threshold_db: -18.0, ratio: 3.0, knee_db: 6.0, attack_ms: 10.0, release_ms: 120.0, makeup_gain_db: 0.0 }
    }
}

impl BandDynamicsConfig {
    /// Returns a transparent bypass band (`1:1` ratio, `0.0` dB makeup gain).
    #[must_use]
    pub fn bypass() -> Self {
        Self { threshold_db: 0.0, ratio: 1.0, knee_db: 0.0, attack_ms: 10.0, release_ms: 100.0, makeup_gain_db: 0.0 }
    }

    /// Validates all numeric parameters for a band.
    pub fn validate(&self, idx: usize) -> AudioResult<()> {
        if !self.threshold_db.is_finite() {
            return Err(AudioError::InvalidArgument(format!("band {idx} threshold_db must be finite, got {}", self.threshold_db)));
        }
        if !self.ratio.is_finite() || self.ratio < 1.0 {
            return Err(AudioError::InvalidArgument(format!("band {idx} ratio must be finite and >= 1.0, got {}", self.ratio)));
        }
        if !self.knee_db.is_finite() || self.knee_db < 0.0 {
            return Err(AudioError::InvalidArgument(format!("band {idx} knee_db must be finite and >= 0.0, got {}", self.knee_db)));
        }
        if !self.attack_ms.is_finite() || self.attack_ms <= 0.0 {
            return Err(AudioError::InvalidArgument(format!("band {idx} attack_ms must be finite and > 0.0, got {}", self.attack_ms)));
        }
        if !self.release_ms.is_finite() || self.release_ms <= 0.0 {
            return Err(AudioError::InvalidArgument(format!("band {idx} release_ms must be finite and > 0.0, got {}", self.release_ms)));
        }
        if !self.makeup_gain_db.is_finite() {
            return Err(AudioError::InvalidArgument(format!("band {idx} makeup_gain_db must be finite, got {}", self.makeup_gain_db)));
        }
        Ok(())
    }
}

/// Configuration for the 3-band LR4 multiband dynamics processor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MultibandDynamicsConfig {
    /// Input/output mono PCM sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Low/Mid crossover frequency in Hz (`20.0 <= low_mid_hz < mid_high_hz`).
    pub low_mid_hz: f32,
    /// Mid/High crossover frequency in Hz (`low_mid_hz < mid_high_hz < sample_rate / 2`).
    pub mid_high_hz: f32,
    /// Per-band dynamics settings ordered `[Low, Mid, High]`.
    pub bands: [BandDynamicsConfig; 3],
}

impl Default for MultibandDynamicsConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            low_mid_hz: 200.0,
            mid_high_hz: 2_500.0,
            bands: [
                BandDynamicsConfig { threshold_db: -20.0, ratio: 3.0, knee_db: 6.0, attack_ms: 15.0, release_ms: 150.0, makeup_gain_db: 0.0 },
                BandDynamicsConfig { threshold_db: -18.0, ratio: 2.5, knee_db: 6.0, attack_ms: 8.0, release_ms: 110.0, makeup_gain_db: 0.0 },
                BandDynamicsConfig { threshold_db: -18.0, ratio: 2.0, knee_db: 4.0, attack_ms: 4.0, release_ms: 80.0, makeup_gain_db: 0.0 },
            ],
        }
    }
}

impl MultibandDynamicsConfig {
    /// Validates sample rate, crossover ordering, Nyquist limits, and all three bands.
    pub fn validate(&self) -> AudioResult<()> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&self.sample_rate) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate));
        }
        let nyquist = self.sample_rate as f32 * 0.5;
        if !self.low_mid_hz.is_finite() || self.low_mid_hz < MIN_CROSSOVER_HZ {
            return Err(AudioError::InvalidArgument(format!("low_mid_hz must be finite and >= {MIN_CROSSOVER_HZ}, got {}", self.low_mid_hz)));
        }
        if !self.mid_high_hz.is_finite() || self.mid_high_hz <= self.low_mid_hz || self.mid_high_hz >= nyquist {
            return Err(AudioError::InvalidArgument(format!(
                "mid_high_hz must be finite and in ({}, {nyquist}), got {}",
                self.low_mid_hz, self.mid_high_hz
            )));
        }
        for (idx, band) in self.bands.iter().enumerate() {
            band.validate(idx)?;
        }
        Ok(())
    }
}

/// Telemetry report emitted by [`process_multiband_dynamics_mono`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MultibandReport {
    /// Processed sample rate in Hz.
    pub sample_rate: u32,
    /// Number of processed mono frames.
    pub frames: usize,
    /// Maximum applied gain reduction magnitude in dB (`>= 0.0`) per band `[Low, Mid, High]`.
    pub max_gain_reduction_db: [f32; 3],
    /// Input band RMS levels in dBFS `[Low, Mid, High]`.
    pub band_rms_in_dbfs: [f32; 3],
    /// Output band RMS levels in dBFS `[Low, Mid, High]`.
    pub band_rms_out_dbfs: [f32; 3],
    /// Output peak amplitude in dBFS.
    pub peak_out_dbfs: f32,
}

#[derive(Debug, Clone, Copy)]
struct Biquad {
    b0: f64, b1: f64, b2: f64, a1: f64, a2: f64, z1: f64, z2: f64,
}

impl Biquad {
    fn butterworth_lowpass(cutoff_hz: f64, sr: f64) -> Self {
        let w0 = TAU * cutoff_hz / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * FRAC_1_SQRT_2);
        let b1 = 1.0 - cos_w0;
        let b0 = b1 * 0.5;
        let a0 = 1.0 + alpha;
        Self { b0: b0 / a0, b1: b1 / a0, b2: b0 / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    fn butterworth_highpass(cutoff_hz: f64, sr: f64) -> Self {
        let w0 = TAU * cutoff_hz / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * FRAC_1_SQRT_2);
        let b0 = (1.0 + cos_w0) * 0.5;
        let b1 = -(1.0 + cos_w0);
        let a0 = 1.0 + alpha;
        Self { b0: b0 / a0, b1: b1 / a0, b2: b0 / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

#[derive(Debug, Clone, Copy)]
struct Lr4Filter {
    s1: Biquad,
    s2: Biquad,
}

impl Lr4Filter {
    fn lowpass(fc: f64, sr: f64) -> Self {
        let s = Biquad::butterworth_lowpass(fc, sr);
        Self { s1: s, s2: s }
    }
    fn highpass(fc: f64, sr: f64) -> Self {
        let s = Biquad::butterworth_highpass(fc, sr);
        Self { s1: s, s2: s }
    }
    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        self.s2.process(self.s1.process(x))
    }
}

#[derive(Debug, Clone, Copy)]
struct BandCompressor {
    threshold_db: f64,
    slope: f64,
    knee_db: f64,
    makeup_lin: f64,
    rms_coeff: f64,
    attack_coeff: f64,
    release_coeff: f64,
    rms_sq: f64,
    gr_db: f64,
    max_gr_db: f64,
}

impl BandCompressor {
    fn new(cfg: &BandDynamicsConfig, sr: f64) -> Self {
        Self {
            threshold_db: cfg.threshold_db as f64,
            slope: 1.0 - (1.0 / cfg.ratio as f64),
            knee_db: cfg.knee_db as f64,
            makeup_lin: 10.0_f64.powf(cfg.makeup_gain_db as f64 / 20.0),
            rms_coeff: (-1.0 / (sr * RMS_WINDOW_SECS)).exp(),
            attack_coeff: (-1.0 / (sr * (cfg.attack_ms as f64 * 0.001))).exp(),
            release_coeff: (-1.0 / (sr * (cfg.release_ms as f64 * 0.001))).exp(),
            rms_sq: 0.0,
            gr_db: 0.0,
            max_gr_db: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        self.rms_sq = self.rms_coeff * self.rms_sq + (1.0 - self.rms_coeff) * (x * x);
        if self.slope <= 0.0 {
            return x * self.makeup_lin;
        }
        let rms = self.rms_sq.max(0.0).sqrt();
        let level_db = if rms > MIN_ENV_EPS { 20.0 * rms.log10() } else { SILENCE_FLOOR_DBFS };
        let diff = level_db - self.threshold_db;
        let target_gr_db = if self.knee_db <= 0.0 {
            if diff > 0.0 { self.slope * diff } else { 0.0 }
        } else if 2.0 * diff < -self.knee_db {
            0.0
        } else if 2.0 * diff > self.knee_db {
            self.slope * diff
        } else {
            let u = diff + 0.5 * self.knee_db;
            self.slope * (u * u) / (2.0 * self.knee_db)
        };
        let coeff = if target_gr_db > self.gr_db { self.attack_coeff } else { self.release_coeff };
        self.gr_db = coeff * self.gr_db + (1.0 - coeff) * target_gr_db;
        self.max_gr_db = self.max_gr_db.max(self.gr_db);
        x * self.makeup_lin * 10.0_f64.powf(-self.gr_db / 20.0)
    }
}

#[inline]
fn energy_to_dbfs(sum_sq: f64, frames: usize) -> f32 {
    let rms = (sum_sq / frames.max(1) as f64).max(0.0).sqrt();
    if rms > MIN_ENV_EPS { (20.0 * rms.log10()) as f32 } else { SILENCE_FLOOR_DBFS as f32 }
}

/// Processes a mono PCM buffer through a phase-aligned 3-band LR4 crossover
/// and per-band soft-knee RMS dynamics compressor.
///
/// Fails closed on empty buffers, non-finite samples, invalid sample rates,
/// out-of-order crossover frequencies, or invalid band dynamics parameters.
pub fn process_multiband_dynamics_mono(
    samples: &[f32],
    cfg: &MultibandDynamicsConfig,
) -> AudioResult<(Vec<f32>, MultibandReport)> {
    cfg.validate()?;
    if samples.is_empty() {
        return Err(AudioError::InvalidBufferLayout("multiband dynamics input buffer must not be empty".to_string()));
    }
    if let Some((idx, s)) = samples.iter().enumerate().find(|(_, s)| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(format!("non-finite sample at index {idx}: {s}")));
    }

    let sr = cfg.sample_rate as f64;
    let (lm, mh) = (cfg.low_mid_hz as f64, cfg.mid_high_hz as f64);
    let (mut lp_lm, mut hp_lm) = (Lr4Filter::lowpass(lm, sr), Lr4Filter::highpass(lm, sr));
    let (mut lp_mh, mut hp_mh) = (Lr4Filter::lowpass(mh, sr), Lr4Filter::highpass(mh, sr));
    // All-pass phase alignment for the Low band at the Mid/High crossover frequency.
    let (mut ap_lp, mut ap_hp) = (Lr4Filter::lowpass(mh, sr), Lr4Filter::highpass(mh, sr));
    let mut comps = [
        BandCompressor::new(&cfg.bands[0], sr),
        BandCompressor::new(&cfg.bands[1], sr),
        BandCompressor::new(&cfg.bands[2], sr),
    ];

    let mut out = Vec::with_capacity(samples.len());
    let (mut in_sq, mut out_sq, mut peak_out) = ([0.0_f64; 3], [0.0_f64; 3], 0.0_f64);
    for &sample in samples {
        let x = sample as f64;
        let low_raw = lp_lm.process(x);
        let mid_high = hp_lm.process(x);
        let bands = [ap_lp.process(low_raw) + ap_hp.process(low_raw), lp_mh.process(mid_high), hp_mh.process(mid_high)];
        let mut mixed = 0.0_f64;
        for b in 0..3 {
            in_sq[b] += bands[b] * bands[b];
            let y = comps[b].process(bands[b]);
            out_sq[b] += y * y;
            mixed += y;
        }
        peak_out = peak_out.max(mixed.abs());
        out.push(mixed as f32);
    }

    let frames = samples.len();
    let report = MultibandReport {
        sample_rate: cfg.sample_rate,
        frames,
        max_gain_reduction_db: [comps[0].max_gr_db as f32, comps[1].max_gr_db as f32, comps[2].max_gr_db as f32],
        band_rms_in_dbfs: [energy_to_dbfs(in_sq[0], frames), energy_to_dbfs(in_sq[1], frames), energy_to_dbfs(in_sq[2], frames)],
        band_rms_out_dbfs: [energy_to_dbfs(out_sq[0], frames), energy_to_dbfs(out_sq[1], frames), energy_to_dbfs(out_sq[2], frames)],
        peak_out_dbfs: if peak_out > MIN_ENV_EPS { (20.0 * peak_out.log10()) as f32 } else { SILENCE_FLOOR_DBFS as f32 },
    };
    Ok((out, report))
}
