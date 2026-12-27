// SPDX-License-Identifier: Apache-2.0

//! Dialogue-adaptive `1–4 kHz` spectral-carved spatial ambience processor
//! (`M38.3`, `#149`).
//!
//! Tracks smoothed dialogue activity and dynamically carves a resonant RBJ
//! peaking notch inside `1–4 kHz` from the stereo ambience bed while applying
//! M/S width expansion so speech intelligibility stays crisp without pumping.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Lower frequency bound of the vocal-presence carve band (Hz).
pub const AMBIENCE_CARVE_LOW_HZ: f64 = 1000.0;
/// Upper frequency bound of the vocal-presence carve band (Hz).
pub const AMBIENCE_CARVE_HIGH_HZ: f64 = 4000.0;
/// Maximum permitted dynamic notch depth (dB).
pub const MAX_CARVE_DEPTH_DB: f64 = 18.0;
/// Block size in frames for smooth biquad coefficient updates.
const CONTROL_BLOCK_FRAMES: usize = 64;

/// Configuration for [`process_dialogue_adaptive_ambience`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveAmbienceConfig {
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Center frequency of the dynamic vocal-presence carve (`1000..=4000 Hz`).
    pub carve_center_hz: f64,
    /// Quality factor `Q` of the peaking notch (`0.4..=4.0`).
    pub carve_q: f64,
    /// Maximum notch depth in dB when dialogue is active (`0.0..=18.0`).
    pub max_carve_db: f64,
    /// Dialogue activation threshold in dBFS (`-60.0..=-6.0`).
    pub dialogue_threshold_dbfs: f64,
    /// Envelope attack time constant in milliseconds (`1.0..=200.0`).
    pub attack_ms: f64,
    /// Envelope release time constant in milliseconds (`10.0..=1000.0`).
    pub release_ms: f64,
    /// Mid/Side spatial width multiplier (`0.0..=2.0`, `1.0` = unity).
    pub stereo_width: f32,
}

impl Default for AdaptiveAmbienceConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            carve_center_hz: 2200.0,
            carve_q: 0.9,
            max_carve_db: 9.0,
            dialogue_threshold_dbfs: -36.0,
            attack_ms: 12.0,
            release_ms: 160.0,
            stereo_width: 1.15,
        }
    }
}

impl AdaptiveAmbienceConfig {
    /// Validates all adaptive ambience parameters fail-closed.
    pub fn validate(&self) -> AudioResult<()> {
        if !(8_000..=384_000).contains(&self.sample_rate) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate));
        }
        if !self.carve_center_hz.is_finite()
            || !(AMBIENCE_CARVE_LOW_HZ..=AMBIENCE_CARVE_HIGH_HZ).contains(&self.carve_center_hz)
        {
            return Err(AudioError::InvalidArgument(
                "carve_center_hz must be finite within 1000..=4000 Hz".into(),
            ));
        }
        if !self.carve_q.is_finite() || !(0.4..=4.0).contains(&self.carve_q) {
            return Err(AudioError::InvalidArgument(
                "carve_q must be finite within 0.4..=4.0".into(),
            ));
        }
        if !self.max_carve_db.is_finite() || !(0.0..=MAX_CARVE_DEPTH_DB).contains(&self.max_carve_db)
        {
            return Err(AudioError::InvalidArgument(
                "max_carve_db must be finite within 0.0..=18.0".into(),
            ));
        }
        if !self.dialogue_threshold_dbfs.is_finite()
            || !(-60.0..=-6.0).contains(&self.dialogue_threshold_dbfs)
        {
            return Err(AudioError::InvalidArgument(
                "dialogue_threshold_dbfs must be finite within -60.0..=-6.0".into(),
            ));
        }
        if !self.attack_ms.is_finite() || !(1.0..=200.0).contains(&self.attack_ms) {
            return Err(AudioError::InvalidArgument(
                "attack_ms must be finite within 1.0..=200.0".into(),
            ));
        }
        if !self.release_ms.is_finite() || !(10.0..=1000.0).contains(&self.release_ms) {
            return Err(AudioError::InvalidArgument(
                "release_ms must be finite within 10.0..=1000.0".into(),
            ));
        }
        if !self.stereo_width.is_finite() || !(0.0..=2.0).contains(&self.stereo_width) {
            return Err(AudioError::InvalidArgument(
                "stereo_width must be finite within 0.0..=2.0".into(),
            ));
        }
        Ok(())
    }
}

/// Telemetry returned by [`process_dialogue_adaptive_ambience`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveAmbienceReport {
    /// Total stereo frames processed.
    pub frame_count: usize,
    /// Fraction `[0.0, 1.0]` of frames where dialogue triggered carving.
    pub dialogue_active_ratio: f32,
    /// Maximum `1–4 kHz` spectral notch depth applied in dB.
    pub peak_carve_db: f32,
    /// Mean `1–4 kHz` spectral notch depth applied in dB.
    pub mean_carve_db: f32,
    /// Output stereo RMS level in dBFS.
    pub output_rms_dbfs: f32,
}

/// Processed stereo ambience bed and spectral-carve telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveAmbienceOutput {
    /// Interleaved stereo PCM (`[L0, R0, L1, R1, ...]`).
    pub stereo_interleaved: Vec<f32>,
    /// Processing summary metrics.
    pub report: AdaptiveAmbienceReport,
}

#[derive(Debug, Clone, Copy, Default)]
struct BiquadState {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl BiquadState {
    fn set_peaking(&mut self, sample_rate: f64, freq_hz: f64, q: f64, gain_db: f64) {
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq_hz / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();
        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        if self.z1.abs() < 1e-24 {
            self.z1 = 0.0;
        }
        if self.z2.abs() < 1e-24 {
            self.z2 = 0.0;
        }
        y
    }
}

/// Applies dialogue-driven `1–4 kHz` dynamic spectral carving and M/S spatial
/// width shaping to an interleaved stereo ambience bed.
pub fn process_dialogue_adaptive_ambience(
    ambience_stereo: &[f32],
    dialogue_mono: &[f32],
    config: &AdaptiveAmbienceConfig,
) -> AudioResult<AdaptiveAmbienceOutput> {
    config.validate()?;
    if !ambience_stereo.len().is_multiple_of(2) {
        return Err(AudioError::InvalidBufferLayout(
            "ambience_stereo must have even interleaved length".into(),
        ));
    }
    let frames = ambience_stereo.len() / 2;
    if dialogue_mono.len() != frames {
        return Err(AudioError::InvalidBufferLayout(format!(
            "dialogue_mono length ({}) must match ambience frame count ({frames})",
            dialogue_mono.len()
        )));
    }

    let sr = f64::from(config.sample_rate);
    let atk = (-1.0 / (config.attack_ms * 0.001 * sr)).exp();
    let rel = (-1.0 / (config.release_ms * 0.001 * sr)).exp();
    let thresh_lin = 10.0_f64.powf(config.dialogue_threshold_dbfs / 20.0);

    let mut bq_l = BiquadState::default();
    let mut bq_r = BiquadState::default();
    bq_l.set_peaking(sr, config.carve_center_hz, config.carve_q, 0.0);
    bq_r.set_peaking(sr, config.carve_center_hz, config.carve_q, 0.0);

    let mut out = Vec::with_capacity(ambience_stereo.len());
    let mut env = 0.0_f64;
    let mut active_frames = 0usize;
    let mut peak_carve = 0.0_f64;
    let mut sum_carve = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    let width = f64::from(config.stereo_width);

    for i in 0..frames {
        let d_abs = f64::from(dialogue_mono[i]).abs();
        let coeff = if d_abs > env { atk } else { rel };
        env = coeff * env + (1.0 - coeff) * d_abs;

        let ratio = if env > thresh_lin {
            active_frames += 1;
            let db_above = 20.0 * (env / thresh_lin).log10();
            (db_above / 24.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let carve_db = ratio * config.max_carve_db;
        peak_carve = peak_carve.max(carve_db);
        sum_carve += carve_db;

        if i % CONTROL_BLOCK_FRAMES == 0 {
            bq_l.set_peaking(sr, config.carve_center_hz, config.carve_q, -carve_db);
            bq_r.set_peaking(sr, config.carve_center_hz, config.carve_q, -carve_db);
        }

        let fl = bq_l.process(f64::from(ambience_stereo[i * 2]));
        let fr = bq_r.process(f64::from(ambience_stereo[i * 2 + 1]));
        let mid = 0.5 * (fl + fr);
        let side = 0.5 * (fl - fr) * width;
        let ol = (mid + side).clamp(-1.0, 1.0) as f32;
        let or = (mid - side).clamp(-1.0, 1.0) as f32;
        sum_sq += f64::from(ol) * f64::from(ol) + f64::from(or) * f64::from(or);
        out.push(ol);
        out.push(or);
    }

    let denom = (frames.max(1) * 2) as f64;
    let rms = (sum_sq / denom).sqrt().max(1e-9);
    let report = AdaptiveAmbienceReport {
        frame_count: frames,
        dialogue_active_ratio: if frames == 0 {
            0.0
        } else {
            active_frames as f32 / frames as f32
        },
        peak_carve_db: peak_carve as f32,
        mean_carve_db: if frames == 0 {
            0.0
        } else {
            (sum_carve / frames as f64) as f32
        },
        output_rms_dbfs: (20.0 * rms.log10()) as f32,
    };

    Ok(AdaptiveAmbienceOutput {
        stereo_interleaved: out,
        report,
    })
}
