// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust, Zero-GPL spatial/binaural panning and stereo field analyzer.
//!
//! Provides Woodworth spherical-head ITD fractional-delay panning with ILD
//! head-shadow low-pass filtering, inverse-distance attenuation, optional
//! elevation pinna shelf EQ, and full-band / 150 Hz low-passed Pearson L/R
//! correlation with M/S RMS metering.

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

const MIN_SAMPLE_RATE_HZ: u32 = 8_000;
const MAX_SAMPLE_RATE_HZ: u32 = 384_000;
const SPEED_OF_SOUND_M_PER_S: f64 = 343.0;
const SILENCE_FLOOR_DBFS: f64 = -120.0;
const MIN_ENV_EPS: f64 = 1e-12;
const LOW_CORR_CUTOFF_HZ: f64 = 150.0;
const PINNA_SHELF_HZ: f64 = 6_000.0;
const MAX_HIGH_SHELF_DB: f64 = 6.0;
const SHADOW_MIN_CUTOFF_HZ: f64 = 1_500.0;
const SHADOW_MAX_CUTOFF_HZ: f64 = 18_000.0;
const SHADOW_MAX_ATTEN: f64 = 0.35;

/// Configuration for [`apply_binaural_pan_mono_to_stereo`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BinauralPanConfig {
    /// Horizontal source angle in degrees (`-180.0..=180.0`; `0.0` center, `+90.0` hard right).
    pub azimuth_deg: f32,
    /// Vertical source angle in degrees (`-90.0..=90.0`; `0.0` ear level).
    pub elevation_deg: f32,
    /// Source distance from listener head center in meters (`> 0.0`).
    pub distance_m: f32,
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Spherical head radius in meters (`> 0.0`, default `0.0875` m).
    pub head_radius_m: f32,
    /// Whether to apply the elevation-dependent pinna high-shelf filter.
    pub enable_pinna_shelf: bool,
}

impl Default for BinauralPanConfig {
    fn default() -> Self {
        Self {
            azimuth_deg: 0.0,
            elevation_deg: 0.0,
            distance_m: 1.0,
            sample_rate: 48_000,
            head_radius_m: 0.0875,
            enable_pinna_shelf: true,
        }
    }
}

impl BinauralPanConfig {
    /// Validates sample rate and numeric bounds for binaural panning.
    pub fn validate(&self) -> AudioResult<()> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&self.sample_rate) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate));
        }
        if !self.azimuth_deg.is_finite() || !(-180.0..=180.0).contains(&self.azimuth_deg) {
            return Err(AudioError::InvalidArgument(format!(
                "azimuth_deg must be finite and in [-180.0, 180.0], got {}",
                self.azimuth_deg
            )));
        }
        if !self.elevation_deg.is_finite() || !(-90.0..=90.0).contains(&self.elevation_deg) {
            return Err(AudioError::InvalidArgument(format!(
                "elevation_deg must be finite and in [-90.0, 90.0], got {}",
                self.elevation_deg
            )));
        }
        if !self.distance_m.is_finite() || self.distance_m <= 0.0 {
            return Err(AudioError::InvalidArgument(format!(
                "distance_m must be finite and > 0.0, got {}",
                self.distance_m
            )));
        }
        if !self.head_radius_m.is_finite() || self.head_radius_m <= 0.0 || self.head_radius_m > 0.5
        {
            return Err(AudioError::InvalidArgument(format!(
                "head_radius_m must be finite and in (0.0, 0.5], got {}",
                self.head_radius_m
            )));
        }
        Ok(())
    }
}

/// Stereo correlation and Mid/Side metering report emitted by [`analyze_stereo_field`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StereoFieldReport {
    /// Full-band Pearson correlation between Left and Right channels (`-1.0..=1.0`).
    pub correlation_full: f32,
    /// Low-frequency (`<= 150 Hz`) Pearson correlation between Left and Right channels (`-1.0..=1.0`).
    pub correlation_low_150hz: f32,
    /// Mid channel (`(L + R) / 2`) RMS level in dBFS.
    pub mid_rms_db: f32,
    /// Side channel (`(L - R) / 2`) RMS level in dBFS.
    pub side_rms_db: f32,
    /// Ratio of Side RMS amplitude to Mid RMS amplitude (`0.0` for pure mono).
    pub side_to_mid_ratio: f32,
    /// Whether the stereo field sums safely to mono (`correlation_full >= 0.0 && correlation_low_150hz >= 0.0`).
    pub mono_compatible: bool,
}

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
    fn bypass() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 }
    }

    fn butterworth_lowpass(cutoff_hz: f64, sr: f64) -> Self {
        let fc = cutoff_hz.clamp(20.0, sr * 0.45);
        let w0 = TAU * fc / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * FRAC_1_SQRT_2);
        let b1 = 1.0 - cos_w0;
        let b0 = b1 * 0.5;
        let a0 = 1.0 + alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b0 / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn high_shelf(freq_hz: f64, gain_db: f64, sr: f64) -> Self {
        if gain_db.abs() < 1e-6 {
            return Self::bypass();
        }
        let fc = freq_hz.clamp(20.0, sr * 0.45);
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = TAU * fc / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * FRAC_1_SQRT_2.recip();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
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

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

struct FractionalDelayLine {
    buf: Vec<f64>,
    write_pos: usize,
}

impl FractionalDelayLine {
    fn new(max_delay_samples: usize) -> Self {
        Self { buf: vec![0.0; max_delay_samples.saturating_add(4)], write_pos: 0 }
    }

    #[inline]
    fn push_and_read(&mut self, sample: f64, delay_samples: f64) -> f64 {
        let len = self.buf.len();
        self.buf[self.write_pos] = sample;
        let d = delay_samples.max(0.0).min((len.saturating_sub(2)) as f64);
        let d_int = d.floor() as usize;
        let frac = d - d_int as f64;
        let idx0 = (self.write_pos + len - d_int) % len;
        let idx1 = (idx0 + len - 1) % len;
        let out = self.buf[idx0] * (1.0 - frac) + self.buf[idx1] * frac;
        self.write_pos = (self.write_pos + 1) % len;
        out
    }
}

#[derive(Debug, Default)]
struct CorrelationAccum {
    sum_ll: f64,
    sum_rr: f64,
    sum_lr: f64,
}

impl CorrelationAccum {
    #[inline]
    fn push(&mut self, l: f64, r: f64) {
        self.sum_ll += l * l;
        self.sum_rr += r * r;
        self.sum_lr += l * r;
    }

    fn pearson(&self) -> f32 {
        let denom = (self.sum_ll * self.sum_rr).sqrt();
        if denom <= MIN_ENV_EPS { 0.0 } else { (self.sum_lr / denom).clamp(-1.0, 1.0) as f32 }
    }
}

#[inline]
fn rms_to_dbfs(rms: f64) -> f32 {
    if rms > MIN_ENV_EPS { (20.0 * rms.log10()) as f32 } else { SILENCE_FLOOR_DBFS as f32 }
}

/// Applies Woodworth spherical-head binaural panning to a mono PCM buffer and
/// returns an interleaved stereo PCM buffer (`[L0, R0, L1, R1, ...]`).
///
/// Fails closed on empty buffers, non-finite samples, invalid sample rates, or
/// out-of-range spatial parameters.
pub fn apply_binaural_pan_mono_to_stereo(
    mono: &[f32],
    cfg: &BinauralPanConfig,
) -> AudioResult<Vec<f32>> {
    cfg.validate()?;
    if mono.is_empty() {
        return Err(AudioError::InvalidBufferLayout(
            "binaural pan input buffer must not be empty".to_string(),
        ));
    }
    if let Some((idx, s)) = mono.iter().enumerate().find(|(_, s)| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(format!("non-finite sample at index {idx}: {s}")));
    }

    let sr = cfg.sample_rate as f64;
    let az_rad = (cfg.azimuth_deg as f64).to_radians();
    let abs_az = az_rad.abs();
    let eff_az = if abs_az > PI * 0.5 { PI - abs_az } else { abs_az };

    let itd_sec = (cfg.head_radius_m as f64 / SPEED_OF_SOUND_M_PER_S) * (eff_az + eff_az.sin());
    let itd_samples = itd_sec * sr;
    let (delay_l, delay_r) =
        if cfg.azimuth_deg > 0.0 { (itd_samples, 0.0) } else if cfg.azimuth_deg < 0.0 { (0.0, itd_samples) } else { (0.0, 0.0) };

    let sin_eff = eff_az.sin();
    let far_gain = 1.0 - SHADOW_MAX_ATTEN * sin_eff;
    let max_fc = SHADOW_MAX_CUTOFF_HZ.min(sr * 0.45);
    let shadow_fc = max_fc - (max_fc - SHADOW_MIN_CUTOFF_HZ.min(max_fc)) * sin_eff;
    let dist_gain = 1.0 / (cfg.distance_m as f64).max(0.25);

    let (gain_l, gain_r, mut shadow_l, mut shadow_r) = if cfg.azimuth_deg > 0.0 {
        (far_gain * dist_gain, dist_gain, Biquad::butterworth_lowpass(shadow_fc, sr), Biquad::bypass())
    } else if cfg.azimuth_deg < 0.0 {
        (dist_gain, far_gain * dist_gain, Biquad::bypass(), Biquad::butterworth_lowpass(shadow_fc, sr))
    } else {
        (dist_gain, dist_gain, Biquad::bypass(), Biquad::bypass())
    };

    let shelf_db = if cfg.enable_pinna_shelf {
        (cfg.elevation_deg as f64 / 90.0) * MAX_HIGH_SHELF_DB
    } else {
        0.0
    };
    let mut pinna_l = Biquad::high_shelf(PINNA_SHELF_HZ, shelf_db, sr);
    let mut pinna_r = Biquad::high_shelf(PINNA_SHELF_HZ, shelf_db, sr);

    let max_delay = itd_samples.ceil() as usize;
    let mut dl = FractionalDelayLine::new(max_delay);
    let mut dr = FractionalDelayLine::new(max_delay);

    let mut out = Vec::with_capacity(mono.len() * 2);
    for &sample in mono {
        let x = sample as f64;
        let l = pinna_l.process(shadow_l.process(dl.push_and_read(x, delay_l))) * gain_l;
        let r = pinna_r.process(shadow_r.process(dr.push_and_read(x, delay_r))) * gain_r;
        out.push(l as f32);
        out.push(r as f32);
    }
    Ok(out)
}

/// Analyzes an interleaved stereo PCM buffer for full-band and 150 Hz low-passed
/// Pearson L/R correlation, Mid/Side RMS levels, and mono compatibility.
///
/// Fails closed on empty buffers, odd sample counts, non-finite samples, or
/// invalid sample rates.
pub fn analyze_stereo_field(
    stereo_interleaved: &[f32],
    sample_rate: u32,
) -> AudioResult<StereoFieldReport> {
    if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    if stereo_interleaved.is_empty() {
        return Err(AudioError::InvalidBufferLayout(
            "stereo field input buffer must not be empty".to_string(),
        ));
    }
    if !stereo_interleaved.len().is_multiple_of(2) {
        return Err(AudioError::InvalidBufferLayout(format!(
            "stereo interleaved buffer length must be even, got {}",
            stereo_interleaved.len()
        )));
    }
    if let Some((idx, s)) = stereo_interleaved.iter().enumerate().find(|(_, s)| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(format!("non-finite sample at index {idx}: {s}")));
    }

    let sr = sample_rate as f64;
    let mut lp_l = Biquad::butterworth_lowpass(LOW_CORR_CUTOFF_HZ, sr);
    let mut lp_r = Biquad::butterworth_lowpass(LOW_CORR_CUTOFF_HZ, sr);
    let mut full_corr = CorrelationAccum::default();
    let mut low_corr = CorrelationAccum::default();
    let mut mid_sq = 0.0_f64;
    let mut side_sq = 0.0_f64;

    let frames = stereo_interleaved.len() / 2;
    for pair in stereo_interleaved.as_chunks::<2>().0 {
        let l = pair[0] as f64;
        let r = pair[1] as f64;
        full_corr.push(l, r);
        low_corr.push(lp_l.process(l), lp_r.process(r));
        let mid = (l + r) * 0.5;
        let side = (l - r) * 0.5;
        mid_sq += mid * mid;
        side_sq += side * side;
    }

    let mid_rms = (mid_sq / frames as f64).max(0.0).sqrt();
    let side_rms = (side_sq / frames as f64).max(0.0).sqrt();
    let correlation_full = full_corr.pearson();
    let correlation_low_150hz = low_corr.pearson();
    let side_to_mid_ratio = if mid_rms > MIN_ENV_EPS {
        (side_rms / mid_rms) as f32
    } else if side_rms > MIN_ENV_EPS {
        1e6
    } else {
        0.0
    };

    Ok(StereoFieldReport {
        correlation_full,
        correlation_low_150hz,
        mid_rms_db: rms_to_dbfs(mid_rms),
        side_rms_db: rms_to_dbfs(side_rms),
        side_to_mid_ratio,
        mono_compatible: correlation_full >= 0.0 && correlation_low_150hz >= 0.0,
    })
}
