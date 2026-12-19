// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust, Zero-GPL 5-band parametric EQ (RBJ Audio EQ Cookbook Direct Form II
//! Transposed biquad cascade), dynamic split-band de-esser, and 20 ms windowed
//! room-tone noise floor matcher.

use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use serde::{Deserialize, Serialize};

use crate::error::AudioError;

const MIN_SAMPLE_RATE_HZ: u32 = 8_000;
const MAX_SAMPLE_RATE_HZ: u32 = 384_000;
const MAX_NYQUIST_RATIO: f32 = 0.49;
const MAX_ABS_GAIN_DB: f32 = 24.0;
const MAX_MATCH_GAIN_DB: f32 = 18.0;
const SILENCE_FLOOR_DB: f32 = -120.0;
const ROOM_TONE_WINDOW_SECS: f64 = 0.020;

/// Filter topology for a single band in [`ParametricEq5Config`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EqBandKind {
    /// 2nd-order Butterworth / RBJ high-pass filter.
    HighPass,
    /// Low-frequency shelving filter.
    LowShelf,
    /// Bell-shaped peaking equalizer band.
    Peaking,
    /// High-frequency shelving filter.
    HighShelf,
    /// 2nd-order Butterworth / RBJ low-pass filter.
    LowPass,
}

/// Configuration for one biquad band of the 5-band parametric equalizer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParametricEqBand {
    /// Whether this band is active in the cascade.
    pub enabled: bool,
    /// Biquad filter topology for this band.
    pub kind: EqBandKind,
    /// Center or corner frequency in Hz (`0.0 < freq_hz < 0.49 * sample_rate_hz`).
    pub freq_hz: f32,
    /// Quality factor controlling bandwidth or slope (`> 0.0`).
    pub q: f32,
    /// Filter gain in dB for peaking and shelving bands (`-24.0..=24.0`).
    pub gain_db: f32,
}

/// Validated configuration for the 5-band parametric equalizer cascade.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParametricEq5Config {
    /// Input/output mono PCM sample rate in Hz (`8_000..=384_000`).
    pub sample_rate_hz: u32,
    /// Five cascaded biquad bands in processing order.
    pub bands: [ParametricEqBand; 5],
}

impl Default for ParametricEq5Config {
    /// Returns a broadcast vocal preset: 80 Hz HPF, 200 Hz mud cut,
    /// 3 kHz presence boost, 7 kHz air shelf, and 16 kHz LPF.
    fn default() -> Self {
        let bq = FRAC_1_SQRT_2 as f32;
        let band = |kind, freq_hz, q, gain_db| ParametricEqBand { enabled: true, kind, freq_hz, q, gain_db };
        Self {
            sample_rate_hz: 48_000,
            bands: [
                band(EqBandKind::HighPass, 80.0, bq, 0.0),
                band(EqBandKind::Peaking, 200.0, 1.2, -2.5),
                band(EqBandKind::Peaking, 3_000.0, 1.0, 2.5),
                band(EqBandKind::HighShelf, 7_000.0, bq, 1.5),
                band(EqBandKind::LowPass, 16_000.0, bq, 0.0),
            ],
        }
    }
}

impl ParametricEq5Config {
    /// Validates sample rate and all five EQ bands against safe DSP bounds.
    pub fn validate(&self) -> Result<(), AudioError> {
        validate_sample_rate(self.sample_rate_hz)?;
        let nyquist_limit = MAX_NYQUIST_RATIO * self.sample_rate_hz as f32;
        for (idx, band) in self.bands.iter().enumerate() {
            if !band.freq_hz.is_finite() || band.freq_hz <= 0.0 || band.freq_hz >= nyquist_limit {
                return Err(AudioError::InvalidArgument(format!(
                    "eq band {idx} freq_hz must be finite and in (0, {nyquist_limit}), got {}",
                    band.freq_hz
                )));
            }
            if !band.q.is_finite() || band.q <= 0.0 || band.q > 100.0 {
                return Err(AudioError::InvalidArgument(format!(
                    "eq band {idx} q must be finite and in (0, 100], got {}",
                    band.q
                )));
            }
            if !band.gain_db.is_finite() || band.gain_db.abs() > MAX_ABS_GAIN_DB {
                return Err(AudioError::InvalidArgument(format!(
                    "eq band {idx} gain_db must be finite and within -{MAX_ABS_GAIN_DB}..={MAX_ABS_GAIN_DB}, got {}",
                    band.gain_db
                )));
            }
        }
        Ok(())
    }
}

/// Configuration for the dynamic split-band de-esser stage.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DeEsserConfig {
    /// Whether the split-band de-esser stage is active.
    pub enabled: bool,
    /// Sibilance detector center frequency in Hz (`20.0..=24_000.0`).
    pub center_hz: f32,
    /// Bandpass detector quality factor (`0.1..=20.0`).
    pub bandwidth_q: f32,
    /// Sibilant envelope threshold in dBFS (`-80.0..=0.0`).
    pub threshold_db: f32,
    /// Maximum sibilant-band attenuation in dB (`0.0..=36.0`).
    pub max_reduction_db: f32,
    /// Envelope attack time constant in milliseconds (`0.1..=200.0`).
    pub attack_ms: f32,
    /// Envelope release time constant in milliseconds (`1.0..=2_000.0`).
    pub release_ms: f32,
}

impl Default for DeEsserConfig {
    /// Returns a broadcast vocal de-esser preset: 6.5 kHz, Q=2.5, -24 dB, max 12 dB.
    fn default() -> Self {
        Self {
            enabled: true,
            center_hz: 6_500.0,
            bandwidth_q: 2.5,
            threshold_db: -24.0,
            max_reduction_db: 12.0,
            attack_ms: 1.5,
            release_ms: 60.0,
        }
    }
}

impl DeEsserConfig {
    /// Validates all de-esser parameters against safe broadcast bounds.
    pub fn validate(&self) -> Result<(), AudioError> {
        check_range(self.center_hz, 20.0, 24_000.0, "deesser.center_hz")?;
        check_range(self.bandwidth_q, 0.1, 20.0, "deesser.bandwidth_q")?;
        check_range(self.threshold_db, -80.0, 0.0, "deesser.threshold_db")?;
        check_range(self.max_reduction_db, 0.0, 36.0, "deesser.max_reduction_db")?;
        check_range(self.attack_ms, 0.1, 200.0, "deesser.attack_ms")?;
        check_range(self.release_ms, 1.0, 2_000.0, "deesser.release_ms")?;
        if self.release_ms < self.attack_ms {
            return Err(AudioError::InvalidArgument(format!(
                "deesser.release_ms ({}) must be >= attack_ms ({})",
                self.release_ms, self.attack_ms
            )));
        }
        Ok(())
    }
}

/// Measured ambient room-tone noise floor across 20 ms analysis windows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RoomToneProfile {
    /// Estimated 10th-percentile quietest RMS floor in dBFS.
    pub noise_floor_dbfs: f32,
    /// Number of quietest 20 ms windows spanning the 10th-percentile slice.
    pub quiet_window_count: usize,
}

/// Output telemetry and processed mono PCM returned by [`process_parametric_eq_and_deesser`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EqDeEsserReport {
    /// Input maximum absolute sample peak in dBFS.
    pub peak_in_dbfs: f32,
    /// Output maximum absolute sample peak in dBFS.
    pub peak_out_dbfs: f32,
    /// Peak dynamic gain reduction applied to the sibilant band in dB.
    pub max_deesser_reduction_db: f32,
    /// Room-tone profile measured after EQ and de-essing.
    pub measured_room_tone: RoomToneProfile,
    /// Clamped room-tone match gain applied in dB (`[-18.0, 18.0]`).
    pub matched_gain_db: f32,
    /// Processed mono PCM sample buffer.
    pub processed_samples: Vec<f32>,
}

/// Scans mono PCM in 20 ms windows and returns the 10th-percentile quietest RMS floor.
pub fn measure_room_tone(samples: &[f32], sample_rate_hz: u32) -> Result<RoomToneProfile, AudioError> {
    validate_sample_rate(sample_rate_hz)?;
    validate_samples(samples)?;

    let window_len = ((f64::from(sample_rate_hz) * ROOM_TONE_WINDOW_SECS).round() as usize).max(1);
    let mut window_dbs = Vec::with_capacity((samples.len() / window_len).max(1));
    if samples.len() < window_len {
        window_dbs.push(measure_rms_dbfs(samples));
    } else {
        for chunk in samples.chunks_exact(window_len) {
            window_dbs.push(measure_rms_dbfs(chunk));
        }
    }

    window_dbs.sort_by(f32::total_cmp);
    let quiet_window_count =
        ((window_dbs.len() as f64 * 0.10).ceil() as usize).clamp(1, window_dbs.len());
    Ok(RoomToneProfile {
        noise_floor_dbfs: window_dbs[quiet_window_count - 1],
        quiet_window_count,
    })
}

/// Computes the gain offset in dB required to match `source` room tone to
/// `target_room_tone_dbfs`, clamped to `[-18.0, 18.0]` dB.
#[must_use]
pub fn compute_room_tone_match_gain_db(
    source: &RoomToneProfile,
    target_room_tone_dbfs: f32,
) -> f32 {
    if !source.noise_floor_dbfs.is_finite() || !target_room_tone_dbfs.is_finite() {
        return 0.0;
    }
    (target_room_tone_dbfs - source.noise_floor_dbfs).clamp(-MAX_MATCH_GAIN_DB, MAX_MATCH_GAIN_DB)
}

/// Applies the 5-band parametric EQ cascade, dynamic split-band de-esser, and
/// optional room-tone noise floor gain matching to a mono `f32` PCM buffer.
pub fn process_parametric_eq_and_deesser(
    samples: &[f32],
    eq: &ParametricEq5Config,
    deesser: &DeEsserConfig,
    target_room_tone_dbfs: Option<f32>,
) -> Result<EqDeEsserReport, AudioError> {
    eq.validate()?;
    deesser.validate()?;
    validate_samples(samples)?;

    let nyquist_limit = MAX_NYQUIST_RATIO * eq.sample_rate_hz as f32;
    if deesser.center_hz >= nyquist_limit {
        return Err(AudioError::InvalidArgument(format!(
            "deesser.center_hz ({}) must be below Nyquist safety limit ({nyquist_limit})",
            deesser.center_hz
        )));
    }
    if let Some(target_db) = target_room_tone_dbfs {
        check_range(target_db, SILENCE_FLOOR_DB, 0.0, "target_room_tone_dbfs")?;
    }

    let peak_in_dbfs = measure_peak_dbfs(samples);
    let mut processed = samples.to_vec();
    let sr = f64::from(eq.sample_rate_hz);

    for band in &eq.bands {
        if band.enabled {
            let mut biquad = Biquad::from_eq_band(sr, band);
            biquad.process_in_place(&mut processed);
        }
    }

    let max_deesser_reduction_db = if deesser.enabled && deesser.max_reduction_db > 0.0 {
        apply_split_band_deesser(&mut processed, eq.sample_rate_hz, deesser)
    } else {
        0.0
    };

    let measured_room_tone = measure_room_tone(&processed, eq.sample_rate_hz)?;
    let matched_gain_db = match target_room_tone_dbfs {
        Some(target_db) => compute_room_tone_match_gain_db(&measured_room_tone, target_db),
        None => 0.0,
    };
    let linear_gain = 10.0_f32.powf(matched_gain_db / 20.0);
    for sample in &mut processed {
        *sample = (*sample * linear_gain).clamp(-1.0, 1.0);
    }

    let peak_out_dbfs = measure_peak_dbfs(&processed);

    Ok(EqDeEsserReport {
        peak_in_dbfs,
        peak_out_dbfs,
        max_deesser_reduction_db,
        measured_room_tone,
        matched_gain_db,
        processed_samples: processed,
    })
}

/// Direct Form II Transposed biquad filter using `f64` state for stability.
#[derive(Debug, Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn from_coeffs(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn from_eq_band(sample_rate_hz: f64, band: &ParametricEqBand) -> Self {
        let freq = f64::from(band.freq_hz);
        let q = f64::from(band.q);
        let gain_db = f64::from(band.gain_db);
        let (sin_w0, cos_w0) = (TAU * freq / sample_rate_hz).sin_cos();
        let alpha = sin_w0 / (2.0 * q);

        match band.kind {
            EqBandKind::HighPass => Self::from_coeffs(
                (1.0 + cos_w0) * 0.5, -(1.0 + cos_w0), (1.0 + cos_w0) * 0.5,
                1.0 + alpha, -2.0 * cos_w0, 1.0 - alpha,
            ),
            EqBandKind::LowPass => Self::from_coeffs(
                (1.0 - cos_w0) * 0.5, 1.0 - cos_w0, (1.0 - cos_w0) * 0.5,
                1.0 + alpha, -2.0 * cos_w0, 1.0 - alpha,
            ),
            EqBandKind::Peaking => {
                let a = 10.0_f64.powf(gain_db / 40.0);
                Self::from_coeffs(
                    1.0 + alpha * a, -2.0 * cos_w0, 1.0 - alpha * a,
                    1.0 + alpha / a, -2.0 * cos_w0, 1.0 - alpha / a,
                )
            }
            EqBandKind::LowShelf => {
                let a = 10.0_f64.powf(gain_db / 40.0);
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                Self::from_coeffs(
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0),
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0),
                    (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
            EqBandKind::HighShelf => {
                let a = 10.0_f64.powf(gain_db / 40.0);
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                Self::from_coeffs(
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0),
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos_w0),
                    (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
        }
    }

    fn bandpass_0db(sample_rate_hz: f64, center_hz: f64, q: f64) -> Self {
        let (sin_w0, cos_w0) = (TAU * center_hz / sample_rate_hz).sin_cos();
        let alpha = sin_w0 / (2.0 * q);
        Self::from_coeffs(alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos_w0, 1.0 - alpha)
    }

    #[inline]
    fn process_sample(&mut self, input: f64) -> f64 {
        let out = self.b0 * input + self.z1;
        self.z1 = self.b1 * input - self.a1 * out + self.z2;
        self.z2 = self.b2 * input - self.a2 * out;
        out
    }

    fn process_in_place(&mut self, samples: &mut [f32]) {
        for sample in samples.iter_mut() {
            *sample = self.process_sample(f64::from(*sample)) as f32;
        }
    }
}

fn apply_split_band_deesser(samples: &mut [f32], sample_rate_hz: u32, cfg: &DeEsserConfig) -> f32 {
    let sr = f64::from(sample_rate_hz);
    let mut detector_bpf = Biquad::bandpass_0db(sr, f64::from(cfg.center_hz), f64::from(cfg.bandwidth_q));
    let attack_coeff = (-1.0 / (f64::from(cfg.attack_ms) * 0.001 * sr)).exp() as f32;
    let release_coeff = (-1.0 / (f64::from(cfg.release_ms) * 0.001 * sr)).exp() as f32;

    let (mut env, mut max_reduction_db) = (0.0_f32, 0.0_f32);
    for sample in samples.iter_mut() {
        let x = *sample;
        let sib = detector_bpf.process_sample(f64::from(x)) as f32;
        let level = sib.abs();
        let coeff = if level > env { attack_coeff } else { release_coeff };
        env = coeff * env + (1.0 - coeff) * level;

        let level_db = linear_to_dbfs(env);
        let reduction_db = if level_db > cfg.threshold_db {
            (level_db - cfg.threshold_db).min(cfg.max_reduction_db)
        } else {
            0.0
        };
        max_reduction_db = max_reduction_db.max(reduction_db);
        if reduction_db > 0.0 {
            let gain = 10.0_f32.powf(-reduction_db / 20.0);
            *sample = (x - sib) + sib * gain;
        }
    }
    max_reduction_db
}

fn validate_sample_rate(sample_rate_hz: u32) -> Result<(), AudioError> {
    if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(sample_rate_hz));
    }
    Ok(())
}

fn validate_samples(samples: &[f32]) -> Result<(), AudioError> {
    if samples.is_empty() {
        return Err(AudioError::InvalidArgument("audio samples must not be empty".into()));
    }
    if !samples.iter().all(|s| s.is_finite()) {
        return Err(AudioError::InvalidArgument("audio samples contain NaN or infinite values".into()));
    }
    Ok(())
}

fn check_range(value: f32, lo: f32, hi: f32, name: &str) -> Result<(), AudioError> {
    if !value.is_finite() || !(lo..=hi).contains(&value) {
        return Err(AudioError::InvalidArgument(format!(
            "{name} must be finite and within {lo}..={hi}, got {value}"
        )));
    }
    Ok(())
}

fn linear_to_dbfs(amplitude: f32) -> f32 {
    if amplitude <= 1e-9 { SILENCE_FLOOR_DB } else { 20.0 * amplitude.log10() }
}

fn measure_rms_dbfs(samples: &[f32]) -> f32 {
    let sq_sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    linear_to_dbfs((sq_sum / samples.len().max(1) as f64).sqrt() as f32)
}

fn measure_peak_dbfs(samples: &[f32]) -> f32 {
    linear_to_dbfs(samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs())))
}
