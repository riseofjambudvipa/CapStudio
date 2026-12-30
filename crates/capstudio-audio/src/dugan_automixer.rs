// SPDX-License-Identifier: Apache-2.0

//! Dugan-style constant-total-gain (`NOM = 1`) multi-channel automixer (`M40.2`).
//!
//! Zero callback heap allocation (`[f32; 16]` fixed stack state), `0` algorithmic
//! lookahead samples, `120 Hz–4.5 kHz` 2nd-order Butterworth sidechain band-pass,
//! bleed slope `gamma`, `80 ms` hold hysteresis, idle ambient floor (`-60 dBFS`),
//! denormal flush (`< 1e-20`), `NaN`/`Inf` fail-closed to `1/N`, and `0-LSB` bypass.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Hard maximum number of automixer input channels (`N <= 16`).
pub const MAX_DUGAN_CHANNELS: usize = 16;
/// Default ambient noise floor threshold (`-60 dBFS`).
pub const DEFAULT_AMBIENT_FLOOR_DBFS: f32 = -60.0;
/// Default hold hysteresis duration in milliseconds (`80 ms`).
pub const DEFAULT_HOLD_MS: f32 = 80.0;

/// Configuration for [`DuganAutomixer`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuganAutomixerConfig {
    /// Sample rate in Hz (`8_000..=384_000`, typically `48_000`).
    pub sample_rate: u32,
    /// Number of active channels (`1..=16`).
    pub num_channels: usize,
    /// Per-channel priority weights in `[0.25, 4.0]` (defaults to `1.0`).
    pub weights: Vec<f32>,
    /// Bleed suppression slope `gamma` in `[1.0, 2.0]`.
    pub bleed_slope_gamma: f32,
    /// Minimum attenuation floor in dB (e.g., `-18.0`, range `[-60.0, 0.0]`).
    pub min_gain_db: f32,
    /// Ambient idle threshold in dBFS (e.g., `-60.0`, range `[-90.0, -20.0]`).
    pub ambient_floor_dbfs: f32,
    /// Hold hysteresis duration in milliseconds (`[0.0, 500.0]`).
    pub hold_ms: f32,
    /// Optional NOM gain ceiling in `[1.0, 10.0]` (`1.0` = strict constant total gain).
    pub nom_ceiling: f32,
    /// Explicit `0-LSB` bit-exact bypass flag.
    pub bypass: bool,
}

impl Default for DuganAutomixerConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            num_channels: 4,
            weights: vec![1.0; 4],
            bleed_slope_gamma: 1.25,
            min_gain_db: -18.0,
            ambient_floor_dbfs: DEFAULT_AMBIENT_FLOOR_DBFS,
            hold_ms: DEFAULT_HOLD_MS,
            nom_ceiling: 1.0,
            bypass: false,
        }
    }
}

/// Summary telemetry produced by [`process_dugan_automix`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuganAutomixReport {
    /// Whether `0-LSB` bypass was active.
    pub bypassed: bool,
    /// Number of processed channels.
    pub num_channels: usize,
    /// Number of processed frames per channel.
    pub frames_processed: usize,
    /// Final per-channel linear gain values.
    pub final_gains: Vec<f32>,
    /// Maximum observed sum of linear gains (`<= nom_ceiling + 1e-3`).
    pub max_gain_sum: f32,
    /// Index of the dominant active channel at end of buffer.
    pub dominant_channel: usize,
}

impl DuganAutomixerConfig {
    /// Validates sample rate, channel count, weights, and DSP parameters.
    pub fn validate(&self) -> AudioResult<()> {
        if !(8_000..=384_000).contains(&self.sample_rate) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate));
        }
        if self.num_channels == 0 || self.num_channels > MAX_DUGAN_CHANNELS {
            return Err(AudioError::InvalidChannelCount(self.num_channels as u32));
        }
        if self.weights.len() != self.num_channels {
            return Err(AudioError::InvalidArgument(format!(
                "weights len {} != num_channels {}",
                self.weights.len(),
                self.num_channels
            )));
        }
        for (i, &w) in self.weights.iter().enumerate() {
            if !w.is_finite() || !(0.25..=4.0).contains(&w) {
                return Err(AudioError::InvalidArgument(format!(
                    "weight[{i}]={w} outside [0.25, 4.0]"
                )));
            }
        }
        if !self.bleed_slope_gamma.is_finite() || !(1.0..=2.0).contains(&self.bleed_slope_gamma) {
            return Err(AudioError::InvalidArgument(
                "bleed_slope_gamma must be in [1.0, 2.0]".to_owned(),
            ));
        }
        if !self.min_gain_db.is_finite() || !(-60.0..=0.0).contains(&self.min_gain_db) {
            return Err(AudioError::InvalidArgument(
                "min_gain_db must be in [-60.0, 0.0]".to_owned(),
            ));
        }
        if !self.ambient_floor_dbfs.is_finite() || !(-90.0..=-20.0).contains(&self.ambient_floor_dbfs) {
            return Err(AudioError::InvalidArgument(
                "ambient_floor_dbfs must be in [-90.0, -20.0]".to_owned(),
            ));
        }
        if !self.hold_ms.is_finite() || !(0.0..=500.0).contains(&self.hold_ms) {
            return Err(AudioError::InvalidArgument(
                "hold_ms must be in [0.0, 500.0]".to_owned(),
            ));
        }
        if !self.nom_ceiling.is_finite() || !(1.0..=10.0).contains(&self.nom_ceiling) {
            return Err(AudioError::InvalidArgument(
                "nom_ceiling must be in [1.0, 10.0]".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct BiquadState {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl BiquadState {
    fn butterworth_hpf(fs: f32, fc: f32) -> Self {
        let w0 = 2.0 * PI * (fc / fs).clamp(1e-4, 0.45);
        let c = w0.cos();
        let alpha = w0.sin() / std::f32::consts::SQRT_2;
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + c) * 0.5) / a0,
            b1: (-(1.0 + c)) / a0,
            b2: ((1.0 + c) * 0.5) / a0,
            a1: (-2.0 * c) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn butterworth_lpf(fs: f32, fc: f32) -> Self {
        let w0 = 2.0 * PI * (fc / fs).clamp(1e-4, 0.45);
        let c = w0.cos();
        let alpha = w0.sin() / std::f32::consts::SQRT_2;
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - c) * 0.5) / a0,
            b1: (1.0 - c) / a0,
            b2: ((1.0 - c) * 0.5) / a0,
            a1: (-2.0 * c) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        let next_z1 = self.b1 * x - self.a1 * y + self.z2;
        let next_z2 = self.b2 * x - self.a2 * y;
        self.z1 = if next_z1.abs() < 1e-20 { 0.0 } else { next_z1 };
        self.z2 = if next_z2.abs() < 1e-20 { 0.0 } else { next_z2 };
        if y.abs() < 1e-20 { 0.0 } else { y }
    }
}

/// Fixed-stack-state Dugan automixer (`< 4 KB`, zero callback heap allocation).
#[derive(Debug, Clone)]
pub struct DuganAutomixer {
    n: usize,
    weights: [f32; MAX_DUGAN_CHANNELS],
    hpf: [BiquadState; MAX_DUGAN_CHANNELS],
    lpf: [BiquadState; MAX_DUGAN_CHANNELS],
    env: [f32; MAX_DUGAN_CHANNELS],
    gain: [f32; MAX_DUGAN_CHANNELS],
    hold_counters: [u32; MAX_DUGAN_CHANNELS],
    attack_coeff: f32,
    release_coeff: f32,
    gain_attack: f32,
    gain_release: f32,
    hold_samples: u32,
    gamma: f32,
    min_gain: f32,
    ambient_lin: f32,
    nom_ceiling: f32,
    bypass: bool,
}

impl DuganAutomixer {
    /// Creates a new zero-alloc Dugan automixer from validated configuration.
    pub fn new(cfg: &DuganAutomixerConfig) -> AudioResult<Self> {
        cfg.validate()?;
        let fs = cfg.sample_rate as f32;
        let mut weights = [1.0_f32; MAX_DUGAN_CHANNELS];
        for (i, &w) in cfg.weights.iter().enumerate() {
            weights[i] = w;
        }
        let hpf = [BiquadState::butterworth_hpf(fs, 120.0); MAX_DUGAN_CHANNELS];
        let lpf = [BiquadState::butterworth_lpf(fs, 4_500.0); MAX_DUGAN_CHANNELS];
        let init_g = 1.0 / cfg.num_channels as f32;
        Ok(Self {
            n: cfg.num_channels,
            weights,
            hpf,
            lpf,
            env: [0.0; MAX_DUGAN_CHANNELS],
            gain: [init_g; MAX_DUGAN_CHANNELS],
            hold_counters: [0; MAX_DUGAN_CHANNELS],
            attack_coeff: (-1.0 / (0.015 * fs)).exp(),
            release_coeff: (-1.0 / (0.250 * fs)).exp(),
            gain_attack: (-1.0 / (0.012 * fs)).exp(),
            gain_release: (-1.0 / (0.220 * fs)).exp(),
            hold_samples: ((cfg.hold_ms * 0.001) * fs).round() as u32,
            gamma: cfg.bleed_slope_gamma,
            min_gain: 10.0_f32.powf(cfg.min_gain_db / 20.0),
            ambient_lin: 10.0_f32.powf(cfg.ambient_floor_dbfs / 20.0),
            nom_ceiling: cfg.nom_ceiling,
            bypass: cfg.bypass,
        })
    }

    /// Processes a single multi-channel sample frame in place (zero heap allocations).
    #[inline]
    pub fn process_frame(&mut self, frame: &mut [f32]) -> f32 {
        if self.bypass || frame.len() < self.n {
            return 1.0;
        }
        let uniform = 1.0 / self.n as f32;
        let mut powered = [0.0_f32; MAX_DUGAN_CHANNELS];
        let mut sum_pow = 0.0_f32;
        let mut max_env = 0.0_f32;

        for i in 0..self.n {
            let x = if frame[i].is_finite() { frame[i] } else { 0.0 };
            let bp = self.lpf[i].process(self.hpf[i].process(x));
            let mag = bp.abs();
            let coeff = if mag > self.env[i] {
                self.attack_coeff
            } else {
                self.release_coeff
            };
            let mut e = coeff * self.env[i] + (1.0 - coeff) * mag;
            if e < 1e-20 || !e.is_finite() {
                e = 0.0;
            }
            self.env[i] = e;
            if e > max_env {
                max_env = e;
            }
            let v = self.weights[i] * e;
            let vp = if v > 0.0 { v.powf(self.gamma) } else { 0.0 };
            powered[i] = vp;
            sum_pow += vp;
        }

        let idle_blend = (max_env / self.ambient_lin.max(1e-6)).clamp(0.0, 1.0);
        let mut gain_sum = 0.0_f32;

        for i in 0..self.n {
            let raw = if sum_pow > 1e-10 {
                powered[i] / sum_pow
            } else {
                uniform
            };
            let target = (uniform * (1.0 - idle_blend) + raw * idle_blend).clamp(self.min_gain, 1.0);
            let next_g = if target >= self.gain[i] {
                self.hold_counters[i] = self.hold_samples;
                self.gain_attack * self.gain[i] + (1.0 - self.gain_attack) * target
            } else if self.hold_counters[i] > 0 {
                self.hold_counters[i] -= 1;
                self.gain[i]
            } else {
                self.gain_release * self.gain[i] + (1.0 - self.gain_release) * target
            };
            self.gain[i] = if next_g.is_finite() {
                next_g.clamp(self.min_gain, 1.0)
            } else {
                uniform
            };
            gain_sum += self.gain[i];
        }

        if gain_sum > self.nom_ceiling && gain_sum > 1e-6 {
            let scale = self.nom_ceiling / gain_sum;
            for i in 0..self.n {
                self.gain[i] *= scale;
            }
            gain_sum = self.nom_ceiling;
        }

        for i in 0..self.n {
            let x = if frame[i].is_finite() { frame[i] } else { 0.0 };
            frame[i] = x * self.gain[i];
        }
        gain_sum
    }
}

/// Processes multi-channel planar audio buffers through [`DuganAutomixer`].
pub fn process_dugan_automix(
    channels: &[Vec<f32>],
    cfg: &DuganAutomixerConfig,
) -> AudioResult<(Vec<Vec<f32>>, DuganAutomixReport)> {
    cfg.validate()?;
    if channels.len() != cfg.num_channels {
        return Err(AudioError::InvalidBufferLayout(format!(
            "expected {} channels, got {}",
            cfg.num_channels,
            channels.len()
        )));
    }
    let frames = channels[0].len();
    for (idx, ch) in channels.iter().enumerate() {
        if ch.len() != frames {
            return Err(AudioError::InvalidBufferLayout(format!(
                "channel {idx} length {} != {frames}",
                ch.len()
            )));
        }
    }
    if cfg.bypass {
        return Ok((
            channels.to_vec(),
            DuganAutomixReport {
                bypassed: true,
                num_channels: cfg.num_channels,
                frames_processed: frames,
                final_gains: vec![1.0; cfg.num_channels],
                max_gain_sum: cfg.num_channels as f32,
                dominant_channel: 0,
            },
        ));
    }

    let mut mixer = DuganAutomixer::new(cfg)?;
    let mut out = channels.to_vec();
    let mut scratch = [0.0_f32; MAX_DUGAN_CHANNELS];
    let mut max_sum = 0.0_f32;

    for f in 0..frames {
        for c in 0..cfg.num_channels {
            scratch[c] = out[c][f];
        }
        let s = mixer.process_frame(&mut scratch[..cfg.num_channels]);
        if s > max_sum {
            max_sum = s;
        }
        for c in 0..cfg.num_channels {
            out[c][f] = scratch[c];
        }
    }

    let final_gains: Vec<f32> = (0..cfg.num_channels).map(|i| mixer.gain[i]).collect();
    let dominant_channel = final_gains
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(idx, _)| idx);

    Ok((
        out,
        DuganAutomixReport {
            bypassed: false,
            num_channels: cfg.num_channels,
            frames_processed: frames,
            final_gains,
            max_gain_sum: max_sum,
            dominant_channel,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_active_speaker_dominates_and_obeys_nom_ceiling() {
        let fs = 48_000;
        let len = 4_800; // 100 ms
        let mut active = vec![0.0_f32; len];
        for (i, s) in active.iter_mut().enumerate() {
            *s = 0.4 * (2.0 * PI * 440.0 * i as f32 / fs as f32).sin();
        }
        let quiet = vec![0.002_f32; len];
        let cfg = DuganAutomixerConfig {
            num_channels: 4,
            weights: vec![1.0; 4],
            ..DuganAutomixerConfig::default()
        };
        let (_, rep) = process_dugan_automix(&[quiet.clone(), active, quiet.clone(), quiet], &cfg)
            .expect("automix");
        assert_eq!(rep.dominant_channel, 1);
        assert!(rep.max_gain_sum <= 1.001);
        assert!(rep.final_gains[1] > 0.55);
    }

    #[test]
    fn bypass_is_bit_exact_and_rejects_17_channels() {
        let ch = vec![vec![0.125, -0.375, 0.5], vec![-0.25, 0.75, -0.125]];
        let cfg = DuganAutomixerConfig {
            num_channels: 2,
            weights: vec![1.0, 1.0],
            bypass: true,
            ..DuganAutomixerConfig::default()
        };
        let (out, rep) = process_dugan_automix(&ch, &cfg).expect("bypass");
        assert!(rep.bypassed);
        assert_eq!(out, ch);

        let bad = DuganAutomixerConfig {
            num_channels: 17,
            weights: vec![1.0; 17],
            ..DuganAutomixerConfig::default()
        };
        assert!(bad.validate().is_err());
    }
}
