// SPDX-License-Identifier: Apache-2.0

//! Milestone 32.3 — Pro Dialogue Auto-Leveler (ITU-R BS.1770-5 K-Weighted AGC),
//! Mouth-Click Suppressor & Soft Breath Attenuator.

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::room_tone_ar::{RoomToneArModel, fit_room_tone_ar_model, synthesize_room_tone_ar};

/// Maximum samples accepted per single dialogue polish call (10 min @ 48 kHz).
pub const MAX_DIALOGUE_POLISH_SAMPLES: usize = 48_000 * 600;

/// Configuration for one-click Pro Dialogue Polish.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DialoguePolishConfig {
    /// Target integrated speech loudness in LUFS (`-26.0..=-10.0`, default `-16.0`).
    pub target_lufs: f32,
    /// Maximum AGC boost in dB (`0.0..=15.0`, default `12.0`).
    pub max_boost_db: f32,
    /// Maximum AGC cut in dB (`0.0..=18.0`, default `15.0`).
    pub max_cut_db: f32,
    /// Mouth-click transient suppression strength (`0.0..=1.0`, default `0.75`).
    pub click_suppress: f32,
    /// Soft breath attenuation depth in dB (`0.0..=14.0`, default `9.0`).
    pub breath_attenuation_db: f32,
    /// Enable Levinson-Durbin AR(12) room-tone fill for dead-air digital zero spans.
    pub fill_room_tone: bool,
    /// Wet/dry mix in `[0.0, 1.0]` (`0.0` = exact 0-LSB bypass passthrough).
    pub wet_mix: f32,
}

impl Default for DialoguePolishConfig {
    fn default() -> Self {
        Self {
            target_lufs: -16.0,
            max_boost_db: 12.0,
            max_cut_db: 15.0,
            click_suppress: 0.75,
            breath_attenuation_db: 9.0,
            fill_room_tone: true,
            wet_mix: 1.0,
        }
    }
}

impl DialoguePolishConfig {
    /// Validates parameters fail-closed.
    pub fn validate(&self) -> AudioResult<()> {
        if !self.target_lufs.is_finite() || !(-26.0..=-10.0).contains(&self.target_lufs) {
            return Err(AudioError::InvalidArgument(
                "target_lufs must be finite in [-26.0, -10.0]".to_owned(),
            ));
        }
        if !self.max_boost_db.is_finite() || !(0.0..=15.0).contains(&self.max_boost_db) {
            return Err(AudioError::InvalidArgument(
                "max_boost_db must be finite in [0.0, 15.0]".to_owned(),
            ));
        }
        if !self.max_cut_db.is_finite() || !(0.0..=18.0).contains(&self.max_cut_db) {
            return Err(AudioError::InvalidArgument(
                "max_cut_db must be finite in [0.0, 18.0]".to_owned(),
            ));
        }
        if !self.click_suppress.is_finite() || !(0.0..=1.0).contains(&self.click_suppress) {
            return Err(AudioError::InvalidArgument(
                "click_suppress must be finite in [0.0, 1.0]".to_owned(),
            ));
        }
        if !self.breath_attenuation_db.is_finite()
            || !(0.0..=14.0).contains(&self.breath_attenuation_db)
        {
            return Err(AudioError::InvalidArgument(
                "breath_attenuation_db must be finite in [0.0, 14.0]".to_owned(),
            ));
        }
        if !self.wet_mix.is_finite() || !(0.0..=1.0).contains(&self.wet_mix) {
            return Err(AudioError::InvalidArgument(
                "wet_mix must be finite in [0.0, 1.0]".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Telemetry report from [`polish_dialogue_mono`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DialoguePolishReport {
    /// Sample rate in Hz.
    pub sample_rate: u32,
    /// Processed sample count.
    pub sample_count: usize,
    /// True when exact 0-LSB bypass ran.
    pub bit_exact_bypass: bool,
    /// Estimated input K-weighted speech loudness (LUFS).
    pub input_lufs: f32,
    /// Estimated output K-weighted speech loudness (LUFS).
    pub output_lufs: f32,
    /// Number of mouth-click micro-transients suppressed.
    pub clicks_suppressed: usize,
    /// Number of breath spans softly attenuated.
    pub breath_frames_attenuated: usize,
    /// Maximum gain delta applied on silence frames (guaranteed `<= 0.5 dB`).
    pub max_silence_gain_delta_db: f32,
    /// Optional fitted AR(12) room-tone model summary.
    pub room_tone_model: Option<RoomToneArModel>,
}

/// Direct-Form II Transposed biquad filter.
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
    fn new(b0: f64, b1: f64, b2: f64, a1: f64, a2: f64) -> Self {
        Self { b0, b1, b2, a1, a2, z1: 0.0, z2: 0.0 }
    }

    #[inline]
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

/// Exact ITU-R BS.1770-5 48 kHz K-weighting filter cascade (Stage 1 shelf + Stage 2 RLB HPF).
fn k_weight_filter(samples: &[f32]) -> Vec<f64> {
    let mut stage1 = Biquad::new(
        1.535_124_859_586_97,
        -2.691_696_189_406_38,
        1.198_392_810_852_85,
        -1.690_659_293_182_41,
        0.732_480_774_215_85,
    );
    let mut stage2 = Biquad::new(
        1.0,
        -2.0,
        1.0,
        -1.990_047_454_833_98,
        0.990_072_250_366_21,
    );
    samples
        .iter()
        .map(|&s| stage2.process(stage1.process(f64::from(s))))
        .collect()
}

fn measure_k_lufs(k_samples: &[f64]) -> f32 {
    if k_samples.is_empty() {
        return -70.0;
    }
    let ms = k_samples.iter().map(|&v| v * v).sum::<f64>() / k_samples.len() as f64;
    if ms <= 1e-12 {
        -70.0
    } else {
        (-0.691 + 10.0 * ms.log10()) as f32
    }
}

/// Runs the full M32.3 Dialogue Polish chain: mouth-click suppression -> breath attenuation ->
/// ITU-R BS.1770-5 gated AGC -> optional AR(12) room-tone dead-air fill -> wet/dry blend.
pub fn polish_dialogue_mono(
    samples: &[f32],
    sample_rate: u32,
    config: &DialoguePolishConfig,
) -> AudioResult<(Vec<f32>, DialoguePolishReport)> {
    config.validate()?;
    if !(8_000..=192_000).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    if samples.is_empty() || samples.len() > MAX_DIALOGUE_POLISH_SAMPLES {
        return Err(AudioError::InvalidBufferLayout(format!(
            "sample count {} out of 1..={MAX_DIALOGUE_POLISH_SAMPLES}",
            samples.len()
        )));
    }
    if samples.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "input samples contain NaN or infinity".to_owned(),
        ));
    }

    // Exact 0-LSB bypass when wet_mix == 0.0.
    if config.wet_mix <= 0.0 {
        let kw = k_weight_filter(samples);
        let lufs = measure_k_lufs(&kw);
        return Ok((
            samples.to_vec(),
            DialoguePolishReport {
                sample_rate,
                sample_count: samples.len(),
                bit_exact_bypass: true,
                input_lufs: lufs,
                output_lufs: lufs,
                clicks_suppressed: 0,
                breath_frames_attenuated: 0,
                max_silence_gain_delta_db: 0.0,
                room_tone_model: None,
            },
        ));
    }

    let n = samples.len();
    let k_in = k_weight_filter(samples);
    let input_lufs = measure_k_lufs(&k_in);
    let mut work: Vec<f32> = samples.to_vec();

    // 1. Mouth-click transient suppressor (fast 1 ms vs slow 25 ms high-pass diff ratio > 12 dB).
    let mut clicks_suppressed = 0_usize;
    if config.click_suppress > 0.0 && n > 64 {
        let mut fast_env = 1e-6_f64;
        let mut slow_env = 1e-6_f64;
        let a_fast = (-1.0 / (0.001 * f64::from(sample_rate))).exp();
        let a_slow = (-1.0 / (0.025 * f64::from(sample_rate))).exp();
        for i in 2..n {
            let hp = f64::from(samples[i]) - 2.0 * f64::from(samples[i - 1]) + f64::from(samples[i - 2]);
            let mag = hp.abs();
            fast_env = a_fast * fast_env + (1.0 - a_fast) * mag;
            slow_env = a_slow * slow_env + (1.0 - a_slow) * mag;
            // > 4.0x ratio (~12 dB) with micro-transient amplitude guard.
            if fast_env > slow_env * 4.2 && mag > 0.04 {
                let interp = 0.5 * (work[i - 2] + work[(i + 1).min(n - 1)]);
                let s = config.click_suppress;
                work[i] = work[i] * (1.0 - s) + interp * s;
                clicks_suppressed += 1;
            }
        }
    }

    // 2. Soft breath attenuator (low-RMS, high-ZCR unvoiced frames in 20 ms blocks).
    let block = ((sample_rate as usize) / 50).max(64);
    let mut breath_frames_attenuated = 0_usize;
    let breath_gain = 10.0_f32.powf(-config.breath_attenuation_db / 20.0);
    if config.breath_attenuation_db > 0.0 {
        for chunk in work.chunks_mut(block) {
            let rms = (chunk.iter().map(|&s| f64::from(s) * f64::from(s)).sum::<f64>()
                / chunk.len() as f64)
                .sqrt();
            let zc = chunk
                .windows(2)
                .filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0))
                .count();
            let zcr = zc as f64 / chunk.len() as f64;
            // Unvoiced breath signature: moderate-low energy (-42..-22 dBFS) & high ZCR (> 0.14).
            if (0.008..=0.08).contains(&rms) && zcr > 0.14 {
                for s in chunk.iter_mut() {
                    *s *= breath_gain;
                }
                breath_frames_attenuated += 1;
            }
        }
    }

    // 3. ITU-R BS.1770-5 Speech-Gated Auto-Leveler (AGC) with hysteresis (-52/-45 LUFS).
    let k_work = k_weight_filter(&work);
    let mut speech_active = false;
    let mut smooth_gain_db = 0.0_f64;
    let mut max_silence_gain_delta_db = 0.0_f32;
    let atk = (-1.0 / (0.030 * f64::from(sample_rate) / block as f64)).exp();
    let rel = (-1.0 / (0.400 * f64::from(sample_rate) / block as f64)).exp();

    for (blk_idx, chunk) in work.chunks_mut(block).enumerate() {
        let start = blk_idx * block;
        let end = (start + chunk.len()).min(k_work.len());
        let blk_lufs = measure_k_lufs(&k_work[start..end]);
        if blk_lufs > -45.0 {
            speech_active = true;
        } else if blk_lufs < -52.0 {
            speech_active = false;
        }

        let desired_db = if speech_active {
            (f64::from(config.target_lufs) - f64::from(blk_lufs))
                .clamp(-f64::from(config.max_cut_db), f64::from(config.max_boost_db))
        } else {
            0.0 // Freeze/return to unity on silence so noise floor is never boosted.
        };
        let coeff = if desired_db < smooth_gain_db { atk } else { rel };
        smooth_gain_db = if speech_active {
            coeff * smooth_gain_db + (1.0 - coeff) * desired_db
        } else {
            0.0
        };
        if !speech_active {
            max_silence_gain_delta_db =
                max_silence_gain_delta_db.max(smooth_gain_db.abs() as f32);
        }
        let lin = 10.0_f64.powf(smooth_gain_db / 20.0) as f32;
        for s in chunk.iter_mut() {
            *s = (*s * lin).clamp(-0.98, 0.98);
        }
    }

    // 4. Optional AR(12) room-tone fill for dead-air digital-zero gaps.
    let mut room_tone_model = None;
    if config.fill_room_tone && n >= 256 {
        // Pick quietest non-zero block as room-tone seed.
        let mut best_blk: Option<(f64, usize)> = None;
        for (i, ch) in samples.chunks(block).enumerate() {
            if ch.len() < 64 {
                continue;
            }
            let rms = (ch.iter().map(|&s| f64::from(s) * f64::from(s)).sum::<f64>()
                / ch.len() as f64)
                .sqrt();
            if rms > 1e-5 && best_blk.is_none_or(|(b_rms, _)| rms < b_rms) {
                best_blk = Some((rms, i * block));
            }
        }
        if let Some((_, start)) = best_blk {
            let excerpt = &samples[start..(start + block).min(n)];
            if let Ok(model) = fit_room_tone_ar_model(excerpt, 12) {
                for chunk in work.chunks_mut(block) {
                    let max_abs = chunk.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
                    if max_abs < 1e-6
                        && let Ok(fill) = synthesize_room_tone_ar(&model, chunk.len(), 16, 42)
                    {
                        chunk.copy_from_slice(&fill);
                    }
                }
                room_tone_model = Some(model);
            }
        }
    }

    // 5. Wet/dry blend.
    if config.wet_mix < 1.0 {
        let w = config.wet_mix;
        for (out_s, &dry_s) in work.iter_mut().zip(samples.iter()) {
            *out_s = dry_s * (1.0 - w) + *out_s * w;
        }
    }

    let k_out = k_weight_filter(&work);
    let output_lufs = measure_k_lufs(&k_out);
    Ok((
        work,
        DialoguePolishReport {
            sample_rate,
            sample_count: n,
            bit_exact_bypass: false,
            input_lufs,
            output_lufs,
            clicks_suppressed,
            breath_frames_attenuated,
            max_silence_gain_delta_db,
            room_tone_model,
        },
    ))
}
