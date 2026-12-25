// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.4 — Pure-Rust Voice FX DSP Engine (6 Creator Presets).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Six pure-Rust creator Voice FX presets introduced in Milestone 30.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceFxPreset {
    /// Broadcast warmth: 80 Hz HPF + 180 Hz low shelf + 3.2 kHz presence + soft warmth.
    PodcastWarm,
    /// Walkie-talkie bandpass (450–3200 Hz) + asymmetric saturation + subtle static hiss.
    RadioWalkie,
    /// Steep 24 dB/oct PSTN telephone band (300–3400 Hz) + midrange presence.
    Telephone,
    /// Dual-carrier ring modulation (85 Hz + 170 Hz) with resonant metallic formant.
    RobotRingMod,
    /// Duration-preserving pitch down (`0.78x`) with sub-warmth shelf.
    DeepPitch,
    /// Duration-preserving pitch up (`1.38x`) with bright clarity shelf.
    Chipmunk,
}

impl VoiceFxPreset {
    /// Returns all 6 built-in Voice FX presets.
    #[must_use]
    pub const fn all() -> [Self; 6] {
        [
            Self::PodcastWarm,
            Self::RadioWalkie,
            Self::Telephone,
            Self::RobotRingMod,
            Self::DeepPitch,
            Self::Chipmunk,
        ]
    }

    /// Parses a snake_case preset name case-insensitively.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "podcast_warm" | "studio_podcast" => Some(Self::PodcastWarm),
            "radio_walkie" => Some(Self::RadioWalkie),
            "telephone" => Some(Self::Telephone),
            "robot_ring_mod" => Some(Self::RobotRingMod),
            "deep_pitch" => Some(Self::DeepPitch),
            "chipmunk" => Some(Self::Chipmunk),
            _ => None,
        }
    }

    /// Returns the canonical snake_case preset identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PodcastWarm => "podcast_warm",
            Self::RadioWalkie => "radio_walkie",
            Self::Telephone => "telephone",
            Self::RobotRingMod => "robot_ring_mod",
            Self::DeepPitch => "deep_pitch",
            Self::Chipmunk => "chipmunk",
        }
    }
}

/// Configuration for mono Voice FX processing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VoiceFxConfig {
    /// Selected Voice FX preset.
    pub preset: VoiceFxPreset,
    /// Audio sample rate in Hz (`8_000..=384_000`).
    pub sample_rate_hz: u32,
    /// Dry/wet blend in `[0.0, 1.0]`.
    pub mix: f32,
    /// Saturation/effect drive in `[0.0, 1.0]`.
    pub drive: f32,
    /// Output ceiling limiter in dBFS (`-12.0..=0.0`).
    pub ceiling_dbfs: f32,
}

impl Default for VoiceFxConfig {
    fn default() -> Self {
        Self {
            preset: VoiceFxPreset::PodcastWarm,
            sample_rate_hz: 48_000,
            mix: 1.0,
            drive: 0.4,
            ceiling_dbfs: -1.0,
        }
    }
}

/// Output telemetry and processed mono PCM buffer from Voice FX processing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceFxReport {
    /// Applied preset.
    pub preset: VoiceFxPreset,
    /// Input peak level in dBFS.
    pub peak_in_dbfs: f32,
    /// Output peak level in dBFS (guaranteed `<= ceiling_dbfs`).
    pub peak_out_dbfs: f32,
    /// Input RMS level in dBFS.
    pub rms_in_dbfs: f32,
    /// Output RMS level in dBFS.
    pub rms_out_dbfs: f32,
    /// Processed mono PCM samples (same length as input).
    pub processed_samples: Vec<f32>,
}

#[derive(Clone, Copy)]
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
    fn normalize(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        let inv = if a0.abs() > 1e-12 { 1.0 / a0 } else { 1.0 };
        Self { b0: b0 * inv, b1: b1 * inv, b2: b2 * inv, a1: a1 * inv, a2: a2 * inv, z1: 0.0, z2: 0.0 }
    }

    fn lowpass(sr: f64, freq: f64, q: f64) -> Self {
        let fc = freq.clamp(20.0, 0.45 * sr);
        let w0 = 2.0 * PI * fc / sr;
        let (s, c) = w0.sin_cos();
        let alpha = s / (2.0 * q.max(0.1));
        Self::normalize((1.0 - c) * 0.5, 1.0 - c, (1.0 - c) * 0.5, 1.0 + alpha, -2.0 * c, 1.0 - alpha)
    }

    fn highpass(sr: f64, freq: f64, q: f64) -> Self {
        let fc = freq.clamp(20.0, 0.45 * sr);
        let w0 = 2.0 * PI * fc / sr;
        let (s, c) = w0.sin_cos();
        let alpha = s / (2.0 * q.max(0.1));
        Self::normalize((1.0 + c) * 0.5, -(1.0 + c), (1.0 + c) * 0.5, 1.0 + alpha, -2.0 * c, 1.0 - alpha)
    }

    fn peaking(sr: f64, freq: f64, q: f64, gain_db: f64) -> Self {
        let fc = freq.clamp(20.0, 0.45 * sr);
        let w0 = 2.0 * PI * fc / sr;
        let (s, c) = w0.sin_cos();
        let a = 10.0_f64.powf(gain_db / 40.0);
        let alpha = s / (2.0 * q.max(0.1));
        Self::normalize(1.0 + alpha * a, -2.0 * c, 1.0 - alpha * a, 1.0 + alpha / a, -2.0 * c, 1.0 - alpha / a)
    }

    fn low_shelf(sr: f64, freq: f64, gain_db: f64) -> Self {
        let fc = freq.clamp(20.0, 0.45 * sr);
        let w0 = 2.0 * PI * fc / sr;
        let (s, c) = w0.sin_cos();
        let a = 10.0_f64.powf(gain_db / 40.0);
        let beta = 2.0 * a.sqrt() * s / std::f64::consts::SQRT_2;
        Self::normalize(
            a * ((a + 1.0) - (a - 1.0) * c + beta),
            2.0 * a * ((a - 1.0) - (a + 1.0) * c),
            a * ((a + 1.0) - (a - 1.0) * c - beta),
            (a + 1.0) + (a - 1.0) * c + beta,
            -2.0 * ((a - 1.0) + (a + 1.0) * c),
            (a + 1.0) + (a - 1.0) * c - beta,
        )
    }

    fn high_shelf(sr: f64, freq: f64, gain_db: f64) -> Self {
        let fc = freq.clamp(20.0, 0.45 * sr);
        let w0 = 2.0 * PI * fc / sr;
        let (s, c) = w0.sin_cos();
        let a = 10.0_f64.powf(gain_db / 40.0);
        let beta = 2.0 * a.sqrt() * s / std::f64::consts::SQRT_2;
        Self::normalize(
            a * ((a + 1.0) + (a - 1.0) * c + beta),
            -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
            a * ((a + 1.0) + (a - 1.0) * c - beta),
            (a + 1.0) - (a - 1.0) * c + beta,
            2.0 * ((a - 1.0) - (a + 1.0) * c),
            (a + 1.0) - (a - 1.0) * c - beta,
        )
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

fn pitch_shift_ola(samples: &[f32], sr: u32, ratio: f64) -> Vec<f64> {
    let n = samples.len();
    let grain = ((sr as f64) * 0.025).round().max(64.0) as usize;
    let mut out = vec![0.0_f64; n];
    for (i, slot) in out.iter_mut().enumerate() {
        let ph0 = (i % grain) as f64 / grain as f64;
        let ph1 = ((i + grain / 2) % grain) as f64 / grain as f64;
        let w0 = 0.5 - 0.5 * (2.0 * PI * ph0).cos();
        let w1 = 0.5 - 0.5 * (2.0 * PI * ph1).cos();
        let d0 = (1.0 - ratio) * ph0 * grain as f64;
        let d1 = (1.0 - ratio) * ph1 * grain as f64;
        let s0 = sample_interp(samples, i as f64 - d0);
        let s1 = sample_interp(samples, i as f64 - d1);
        *slot = (s0 * w0 + s1 * w1) / (w0 + w1).max(1e-6);
    }
    out
}

fn sample_interp(samples: &[f32], idx: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let max_i = (samples.len() - 1) as f64;
    let clamped = idx.clamp(0.0, max_i);
    let i0 = clamped.floor() as usize;
    let i1 = (i0 + 1).min(samples.len() - 1);
    let frac = clamped - i0 as f64;
    f64::from(samples[i0]) * (1.0 - frac) + f64::from(samples[i1]) * frac
}

fn measure_levels(samples: &[f32]) -> (f32, f32) {
    let mut peak = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    for &s in samples {
        let a = f64::from(s).abs();
        if a > peak {
            peak = a;
        }
        sum_sq += a * a;
    }
    let rms = (sum_sq / samples.len().max(1) as f64).sqrt();
    let to_db = |v: f64| if v <= 1e-6 { -120.0 } else { (20.0 * v.log10()) as f32 };
    (to_db(peak), to_db(rms))
}

/// Applies one of the 6 M30.4 pure-Rust Voice FX presets to a mono PCM buffer.
pub fn apply_voice_fx_mono(samples: &[f32], config: VoiceFxConfig) -> AudioResult<VoiceFxReport> {
    if !(8_000..=384_000).contains(&config.sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(config.sample_rate_hz));
    }
    if samples.is_empty() || samples.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "voice_fx input must be non-empty finite PCM".to_string(),
        ));
    }
    if !config.mix.is_finite()
        || !(0.0..=1.0).contains(&config.mix)
        || !config.drive.is_finite()
        || !(0.0..=1.0).contains(&config.drive)
        || !config.ceiling_dbfs.is_finite()
        || !(-12.0..=0.0).contains(&config.ceiling_dbfs)
    {
        return Err(AudioError::InvalidArgument(
            "invalid voice_fx config bounds".to_string(),
        ));
    }

    let (peak_in_dbfs, rms_in_dbfs) = measure_levels(samples);
    let sr = f64::from(config.sample_rate_hz);
    let drive = f64::from(config.drive);
    let mut wet = vec![0.0_f64; samples.len()];

    match config.preset {
        VoiceFxPreset::PodcastWarm => {
            let mut hpf = Biquad::highpass(sr, 80.0, 0.707);
            let mut shelf = Biquad::low_shelf(sr, 180.0, 3.5);
            let mut pres = Biquad::peaking(sr, 3200.0, 1.1, 2.0);
            let mut lpf = Biquad::lowpass(sr, 14_000.0, 0.707);
            let sat = 1.0 + 0.6 * drive;
            for (i, &s) in samples.iter().enumerate() {
                let y = pres.process(shelf.process(hpf.process(f64::from(s))));
                wet[i] = lpf.process((y * sat).tanh() / sat.tanh());
            }
        }
        VoiceFxPreset::RadioWalkie => {
            let mut hpf = Biquad::highpass(sr, 450.0, 0.8);
            let mut lpf = Biquad::lowpass(sr, 3200.0, 0.8);
            let mut peak = Biquad::peaking(sr, 1600.0, 1.4, 5.0);
            let mut rng: u64 = 0x9E37_79B9_7F4A_7C15;
            let sat = 2.5 + 2.0 * drive;
            for (i, &s) in samples.iter().enumerate() {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                let hiss = ((rng as f64 / u64::MAX as f64) * 2.0 - 1.0) * 0.0125;
                let y = peak.process(lpf.process(hpf.process(f64::from(s))));
                wet[i] = ((y * sat + 0.08).tanh() - 0.08_f64.tanh()) * 0.8 + hiss;
            }
        }
        VoiceFxPreset::Telephone => {
            let mut hp1 = Biquad::highpass(sr, 300.0, 0.707);
            let mut hp2 = Biquad::highpass(sr, 300.0, 0.707);
            let mut lp1 = Biquad::lowpass(sr, 3400.0, 0.707);
            let mut lp2 = Biquad::lowpass(sr, 3400.0, 0.707);
            let mut mid = Biquad::peaking(sr, 1200.0, 1.5, 3.0);
            for (i, &s) in samples.iter().enumerate() {
                let y = mid.process(lp2.process(lp1.process(hp2.process(hp1.process(f64::from(s))))));
                wet[i] = (y * (1.2 + 0.8 * drive)).tanh();
            }
        }
        VoiceFxPreset::RobotRingMod => {
            let mut form = Biquad::peaking(sr, 1800.0, 3.0, 4.0);
            for (i, &s) in samples.iter().enumerate() {
                let t = i as f64 / sr;
                let mod_sig = (2.0 * PI * 85.0 * t).sin() + 0.25 * (2.0 * PI * 170.0 * t).sin();
                let y = form.process(f64::from(s) * mod_sig);
                wet[i] = (y * (1.3 + 0.7 * drive)).tanh();
            }
        }
        VoiceFxPreset::DeepPitch => {
            let shifted = pitch_shift_ola(samples, config.sample_rate_hz, 0.78);
            let mut shelf = Biquad::low_shelf(sr, 140.0, 2.5);
            let mut lpf = Biquad::lowpass(sr, 10_000.0, 0.707);
            for (i, y) in shifted.into_iter().enumerate() {
                wet[i] = lpf.process(shelf.process(y));
            }
        }
        VoiceFxPreset::Chipmunk => {
            let shifted = pitch_shift_ola(samples, config.sample_rate_hz, 1.38);
            let mut hpf = Biquad::highpass(sr, 220.0, 0.707);
            let mut shelf = Biquad::high_shelf(sr, 3500.0, 3.0);
            for (i, y) in shifted.into_iter().enumerate() {
                wet[i] = shelf.process(hpf.process(y));
            }
        }
    }

    let mix = f64::from(config.mix);
    let ceiling_lin = 10.0_f64.powf(f64::from(config.ceiling_dbfs) / 20.0);
    let mut processed = Vec::with_capacity(samples.len());
    for (&dry, &w) in samples.iter().zip(wet.iter()) {
        let blended = f64::from(dry) * (1.0 - mix) + w * mix;
        let limited = blended.clamp(-ceiling_lin, ceiling_lin);
        processed.push(limited as f32);
    }
    let (peak_out_dbfs, rms_out_dbfs) = measure_levels(&processed);
    Ok(VoiceFxReport {
        preset: config.preset,
        peak_in_dbfs,
        peak_out_dbfs,
        rms_in_dbfs,
        rms_out_dbfs,
        processed_samples: processed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_vocal_signal(sr: u32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| {
                let t = i as f64 / f64::from(sr);
                let s = 0.35 * (2.0 * PI * 220.0 * t).sin()
                    + 0.2 * (2.0 * PI * 880.0 * t).sin()
                    + 0.1 * (2.0 * PI * 5000.0 * t).sin();
                s as f32
            })
            .collect()
    }

    #[test]
    fn voice_fx_all_presets_finite_and_differentiated() {
        let input = test_vocal_signal(48_000, 4800);
        let mut reports = Vec::new();
        for preset in VoiceFxPreset::all() {
            let cfg = VoiceFxConfig { preset, ..Default::default() };
            let res = apply_voice_fx_mono(&input, cfg);
            assert!(res.is_ok());
            if let Ok(rep) = res {
                assert_eq!(rep.processed_samples.len(), input.len());
                assert!(rep.peak_out_dbfs <= -0.99);
                reports.push(rep);
            }
        }
        assert_eq!(reports.len(), 6);
        assert!((reports[0].rms_out_dbfs - reports[2].rms_out_dbfs).abs() > 0.2);
    }

    #[test]
    fn voice_fx_dry_mix_zero_is_identity_and_invalid_rejected() {
        let input = test_vocal_signal(48_000, 1024);
        let cfg = VoiceFxConfig { mix: 0.0, ..Default::default() };
        if let Ok(rep) = apply_voice_fx_mono(&input, cfg) {
            for (a, b) in input.iter().zip(rep.processed_samples.iter()) {
                assert!((a - b).abs() < 1e-5);
            }
        }
        assert!(apply_voice_fx_mono(&[], VoiceFxConfig::default()).is_err());
        assert!(apply_voice_fx_mono(&input, VoiceFxConfig { sample_rate_hz: 0, ..Default::default() }).is_err());
    }
}
