// SPDX-License-Identifier: Apache-2.0

//! Sidechain RMS BGM auto-ducking and Audio EQ Cookbook voice-band peaking biquad carve.

use std::f64::consts::TAU;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::loudness::validate_interleaved_buffer;

/// Center frequency in Hz for the vocal presence carve biquad.
const VOICE_CARVE_FREQ_HZ: f64 = 2_200.0;
/// Peaking EQ cut in dB applied at full ducking depth.
const VOICE_CARVE_GAIN_DB: f64 = -4.0;
/// Quality factor `Q` for the vocal presence carve biquad.
const VOICE_CARVE_Q: f64 = 1.2;
/// RMS sidechain detector window duration in seconds (`10 ms`).
const RMS_WINDOW_SECS: f64 = 0.010;
/// Minimum RMS floor before converting to dBFS.
const RMS_EPSILON: f64 = 1e-12;

/// Configuration for stereo sidechain BGM auto-ducking.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DuckingConfig {
    /// Sidechain voiceover RMS threshold in dBFS above which ducking engages (e.g. `-30.0`).
    pub threshold_dbfs: f64,
    /// Target attenuation applied to BGM in dB when voiceover is active (must be `<= 0.0`, e.g. `-12.0`).
    pub duck_depth_db: f64,
    /// Lookahead duration in milliseconds before voice onset to begin ducking (e.g. `15.0`).
    pub lookahead_ms: f64,
    /// Exponential attack time constant in milliseconds for ducking engagement (e.g. `20.0`).
    pub attack_ms: f64,
    /// Hold duration in milliseconds to maintain ducking after voice drops below threshold (e.g. `150.0`).
    pub hold_ms: f64,
    /// Exponential release time constant in milliseconds for smooth BGM recovery (e.g. `300.0`).
    pub release_ms: f64,
    /// When `true`, proportionally engages a `-4.0 dB` peaking EQ carve at `2200 Hz` (`Q = 1.2`)
    /// while ducking is active to preserve vocal clarity.
    pub enable_voice_band_carve: bool,
}

impl Default for DuckingConfig {
    fn default() -> Self {
        Self {
            threshold_dbfs: -30.0,
            duck_depth_db: -12.0,
            lookahead_ms: 15.0,
            attack_ms: 20.0,
            hold_ms: 150.0,
            release_ms: 300.0,
            enable_voice_band_carve: true,
        }
    }
}

impl DuckingConfig {
    /// Validates all numeric bounds on the ducking configuration.
    pub fn validate(&self) -> AudioResult<()> {
        if !self.threshold_dbfs.is_finite() || !(-90.0..=0.0).contains(&self.threshold_dbfs) {
            return Err(AudioError::InvalidArgument(format!(
                "threshold_dbfs ({}) must be finite and within -90.0..=0.0",
                self.threshold_dbfs
            )));
        }
        if !self.duck_depth_db.is_finite() || !(-48.0..=0.0).contains(&self.duck_depth_db) {
            return Err(AudioError::InvalidArgument(format!(
                "duck_depth_db ({}) must be finite and within -48.0..=0.0",
                self.duck_depth_db
            )));
        }
        if !self.lookahead_ms.is_finite() || !(0.0..=500.0).contains(&self.lookahead_ms) {
            return Err(AudioError::InvalidArgument(format!(
                "lookahead_ms ({}) must be finite and within 0.0..=500.0",
                self.lookahead_ms
            )));
        }
        if !self.attack_ms.is_finite() || !(0.1..=2_000.0).contains(&self.attack_ms) {
            return Err(AudioError::InvalidArgument(format!(
                "attack_ms ({}) must be finite and within 0.1..=2000.0",
                self.attack_ms
            )));
        }
        if !self.hold_ms.is_finite() || !(0.0..=5_000.0).contains(&self.hold_ms) {
            return Err(AudioError::InvalidArgument(format!(
                "hold_ms ({}) must be finite and within 0.0..=5000.0",
                self.hold_ms
            )));
        }
        if !self.release_ms.is_finite() || !(1.0..=10_000.0).contains(&self.release_ms) {
            return Err(AudioError::InvalidArgument(format!(
                "release_ms ({}) must be finite and within 1.0..=10000.0",
                self.release_ms
            )));
        }
        Ok(())
    }
}

/// 2nd-order Audio EQ Cookbook peaking biquad filter (Direct Form II Transposed).
#[derive(Debug, Clone, Copy)]
struct PeakingBiquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl PeakingBiquad {
    /// Builds a peaking EQ biquad using Robert Bristow-Johnson's Audio EQ Cookbook formulas.
    fn new(sample_rate: u32, center_hz: f64, q: f64, gain_db: f64) -> Self {
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = TAU * center_hz / f64::from(sample_rate);
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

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

/// Applies sidechain RMS auto-ducking and optional vocal-band biquad carving to interleaved stereo BGM.
///
/// Both `bgm` and `voiceover` must be interleaved stereo (`channels == 2`) buffers of identical length
/// containing only finite samples.
pub fn apply_sidechain_ducking(
    bgm: &[f32],
    voiceover: &[f32],
    sample_rate: u32,
    config: DuckingConfig,
) -> AudioResult<Vec<f32>> {
    validate_interleaved_buffer(bgm, 2, sample_rate)?;
    validate_interleaved_buffer(voiceover, 2, sample_rate)?;
    if bgm.len() != voiceover.len() {
        return Err(AudioError::InvalidBufferLayout(format!(
            "bgm length ({}) must match voiceover length ({})",
            bgm.len(),
            voiceover.len()
        )));
    }
    if bgm.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "bgm buffer contains non-finite (NaN/Inf) samples".to_string(),
        ));
    }
    if voiceover.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "voiceover buffer contains non-finite (NaN/Inf) samples".to_string(),
        ));
    }
    config.validate()?;

    let num_frames = bgm.len() / 2;
    let sr = f64::from(sample_rate);
    let rms_window = ((sr * RMS_WINDOW_SECS).round() as usize).max(1);
    let lookahead_frames = (sr * config.lookahead_ms * 0.001).round() as usize;
    let hold_frames = (sr * config.hold_ms * 0.001).round() as usize;
    let attack_coeff = (-1.0 / (config.attack_ms * 0.001 * sr)).exp();
    let release_coeff = (-1.0 / (config.release_ms * 0.001 * sr)).exp();

    // 1. Compute 10 ms sliding RMS (dBFS) on stereo voiceover sidechain.
    let mut frame_power = Vec::with_capacity(num_frames);
    let mut rms_dbfs = Vec::with_capacity(num_frames);
    let mut running_power = 0.0_f64;

    for frame in 0..num_frames {
        let l = f64::from(voiceover[frame * 2]);
        let r = f64::from(voiceover[frame * 2 + 1]);
        let p = 0.5 * (l * l + r * r);
        frame_power.push(p);
        running_power += p;
        if frame >= rms_window {
            running_power -= frame_power[frame - rms_window];
        }
        let denom = (frame + 1).min(rms_window) as f64;
        let rms = (running_power.max(0.0) / denom).sqrt();
        let db = if rms <= RMS_EPSILON {
            -240.0
        } else {
            20.0 * rms.log10()
        };
        rms_dbfs.push(db);
    }

    // 2. Smooth attack/hold/release ducking envelope + proportional voice-band biquad carve.
    let mut eq_left = PeakingBiquad::new(
        sample_rate,
        VOICE_CARVE_FREQ_HZ,
        VOICE_CARVE_Q,
        VOICE_CARVE_GAIN_DB,
    );
    let mut eq_right = PeakingBiquad::new(
        sample_rate,
        VOICE_CARVE_FREQ_HZ,
        VOICE_CARVE_Q,
        VOICE_CARVE_GAIN_DB,
    );

    let mut out = Vec::with_capacity(bgm.len());
    let mut hold_remaining = 0usize;
    let mut current_duck_db = 0.0_f64;

    for frame in 0..num_frames {
        let look_idx = (frame + lookahead_frames).min(num_frames - 1);
        let voice_active = rms_dbfs[look_idx] >= config.threshold_dbfs;

        let target_duck_db = if voice_active {
            hold_remaining = hold_frames;
            config.duck_depth_db
        } else if hold_remaining > 0 {
            hold_remaining -= 1;
            config.duck_depth_db
        } else {
            0.0
        };

        if target_duck_db < current_duck_db {
            current_duck_db =
                attack_coeff * current_duck_db + (1.0 - attack_coeff) * target_duck_db;
        } else {
            current_duck_db =
                release_coeff * current_duck_db + (1.0 - release_coeff) * target_duck_db;
        }

        let gain = 10.0_f64.powf(current_duck_db / 20.0);
        let duck_amount = if config.duck_depth_db < 0.0 {
            (current_duck_db / config.duck_depth_db).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let in_l = f64::from(bgm[frame * 2]);
        let in_r = f64::from(bgm[frame * 2 + 1]);

        let (shaped_l, shaped_r) = if config.enable_voice_band_carve {
            let carved_l = eq_left.process(in_l);
            let carved_r = eq_right.process(in_r);
            (
                in_l + duck_amount * (carved_l - in_l),
                in_r + duck_amount * (carved_r - in_r),
            )
        } else {
            (in_l, in_r)
        };

        out.push((shaped_l * gain) as f32);
        out.push((shaped_r * gain) as f32);
    }

    Ok(out)
}
