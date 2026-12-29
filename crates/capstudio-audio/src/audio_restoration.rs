// SPDX-License-Identifier: Apache-2.0

//! Broadcast Audio Restoration Suite (M26.3):
//! - 50/60 Hz harmonic RBJ notch de-hum
//! - Dynamic sidechain sub-bass de-plosive (4th-order high-pass)
//! - AR/LPC Burg + MAD + Cholesky LSAR de-clicker
//! - Hard-plateau LSAR de-clipper with C1 Hermite overshoot fallback

use serde::{Deserialize, Serialize};

use crate::audio_restoration_dsp::{
    HighPass4, MAX_CLICK_RUN, NotchBank, burg_ar_coefficients, collect_runs, detect_click_runs,
    repair_gap_lsar,
};
use crate::error::{AudioError, AudioResult};
use crate::m23_dsp::{BiquadTdf2, flush_denormal};

/// Minimum valid AR/LPC model order.
pub const MIN_AR_ORDER: usize = 4;
/// Maximum valid AR/LPC model order.
pub const MAX_AR_ORDER: usize = 32;
/// Maximum permitted harmonic index for the RBJ notch bank.
pub const MAX_DEHUM_HARMONICS: usize = 12;
/// Hard finite output headroom bound (`[-2.0, +2.0]`).
pub const MAX_RESTORED_ABS_SAMPLE: f32 = 2.0;

/// Configuration for the 50/60 Hz harmonic RBJ notch de-hum stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DehumConfig {
    /// Whether de-hum processing is enabled.
    pub enabled: bool,
    /// Powerline fundamental frequency in Hz (typically `50.0` or `60.0`).
    pub fundamental_hz: f64,
    /// Number of harmonics `k = 1..=harmonics` (`1..=12`, skipped above `0.45 * sr`).
    pub harmonics: usize,
    /// Quality factor `Q` of each notch biquad (`0.5..=100.0`).
    pub q: f64,
}

impl Default for DehumConfig {
    fn default() -> Self {
        Self { enabled: true, fundamental_hz: 50.0, harmonics: 6, q: 12.0 }
    }
}

/// Configuration for the sidechain dynamic sub-bass de-plosive stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeplosiveConfig {
    /// Whether de-plosive processing is enabled.
    pub enabled: bool,
    /// Sidechain low-band cutoff frequency in Hz.
    pub low_band_hz: f64,
    /// Sidechain mid-band center frequency in Hz.
    pub mid_band_hz: f64,
    /// 4th-order high-pass frequency engaged on detected plosives (`60..=160 Hz`).
    pub hp_cutoff_hz: f64,
    /// Low-to-mid energy ratio threshold that triggers attenuation.
    pub ratio_threshold: f64,
    /// Envelope attack time in milliseconds.
    pub attack_ms: f64,
    /// Envelope release time in milliseconds.
    pub release_ms: f64,
}

impl Default for DeplosiveConfig {
    fn default() -> Self {
        Self { enabled: true, low_band_hz: 80.0, mid_band_hz: 1_000.0, hp_cutoff_hz: 160.0, ratio_threshold: 1.5, attack_ms: 2.0, release_ms: 60.0 }
    }
}

/// Configuration for the AR/LPC Burg + MAD + LSAR de-clicker stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclickConfig {
    /// Whether de-click processing is enabled.
    pub enabled: bool,
    /// Burg AR/LPC model order (`4..=32`).
    pub ar_order: usize,
    /// MAD residual outlier threshold multiplier (`1.5..=20.0`).
    pub threshold_sigma: f64,
    /// Maximum contiguous run of samples repaired per click (`1..=MAX_CLICK_RUN`).
    pub max_click_run: usize,
}

impl Default for DeclickConfig {
    fn default() -> Self {
        Self { enabled: true, ar_order: 16, threshold_sigma: 5.0, max_click_run: MAX_CLICK_RUN }
    }
}

/// Configuration for the hard-plateau LSAR de-clipper stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclipConfig {
    /// Whether de-clip processing is enabled.
    pub enabled: bool,
    /// Hard-plateau detection threshold (`|x| >= clip_threshold`).
    pub clip_threshold: f32,
    /// Minimum consecutive samples at plateau to qualify as clipped (`>= 2`).
    pub min_plateau_samples: usize,
    /// Burg AR/LPC model order (`4..=32`).
    pub ar_order: usize,
    /// Maximum allowed LSAR overshoot above boundary amplitude in dB (`<= 12.0`).
    pub max_overshoot_db: f64,
}

impl Default for DeclipConfig {
    fn default() -> Self {
        Self { enabled: true, clip_threshold: 0.99, min_plateau_samples: 2, ar_order: 16, max_overshoot_db: 6.0 }
    }
}

/// Combined configuration for all four Broadcast Audio Restoration stages.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AudioRestorationConfig {
    /// 50/60 Hz harmonic notch de-hum config.
    pub dehum: DehumConfig,
    /// Dynamic sub-bass de-plosive config.
    pub deplosive: DeplosiveConfig,
    /// AR/LPC de-clicker config.
    pub declick: DeclickConfig,
    /// Hard-plateau de-clipper config.
    pub declip: DeclipConfig,
}

/// Diagnostics and counters returned by `restore_audio_f32`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AudioRestorationReport {
    /// Sample rate in Hz.
    pub sample_rate_hz: u32,
    /// Channel count.
    pub channels: u32,
    /// Total frames per channel.
    pub frames: usize,
    /// Number of harmonic notch biquad stages constructed per channel.
    pub notches_applied: usize,
    /// Number of channel-frames where de-plosive attenuation exceeded 10%.
    pub deplosive_active_frames: usize,
    /// Number of click runs repaired across all channels.
    pub clicks_detected: usize,
    /// Total samples replaced by the de-clicker across all channels.
    pub clicks_repaired_samples: usize,
    /// Number of clipped plateau regions repaired across all channels.
    pub clipped_regions_detected: usize,
    /// Total samples replaced by the de-clipper across all channels.
    pub clipped_samples_repaired: usize,
    /// Number of outlier or clip runs skipped due to exceeding `MAX_CLICK_RUN`.
    pub long_bursts_skipped: usize,
    /// Number of gap repairs that triggered the C1 Hermite cubic overshoot fallback.
    pub hermite_fallbacks: usize,
    /// Maximum absolute output sample magnitude after finite headroom clamping.
    pub peak_out_abs: f32,
}

/// Output buffer and telemetry report from `restore_audio_f32`.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioRestorationResult {
    /// Restored interleaved `f32` PCM buffer bounded to `[-2.0, +2.0]`.
    pub samples: Vec<f32>,
    /// Stage counters and diagnostics.
    pub report: AudioRestorationReport,
}

fn validate_config(cfg: &AudioRestorationConfig, sr: f64) -> AudioResult<()> {
    if cfg.dehum.enabled {
        if !cfg.dehum.fundamental_hz.is_finite() || cfg.dehum.fundamental_hz < 10.0 || cfg.dehum.fundamental_hz >= 0.45 * sr {
            return Err(AudioError::InvalidArgument(format!("invalid dehum fundamental_hz: {}", cfg.dehum.fundamental_hz)));
        }
        if cfg.dehum.harmonics == 0 || cfg.dehum.harmonics > MAX_DEHUM_HARMONICS {
            return Err(AudioError::InvalidArgument(format!("dehum harmonics must be in 1..={MAX_DEHUM_HARMONICS}")));
        }
        if !cfg.dehum.q.is_finite() || !(0.5..=100.0).contains(&cfg.dehum.q) {
            return Err(AudioError::InvalidArgument(format!("dehum Q must be in 0.5..=100.0, got {}", cfg.dehum.q)));
        }
    }
    if cfg.deplosive.enabled {
        if !cfg.deplosive.hp_cutoff_hz.is_finite() || !(60.0..=160.0).contains(&cfg.deplosive.hp_cutoff_hz) {
            return Err(AudioError::InvalidArgument(format!("deplosive hp_cutoff_hz must be in 60.0..=160.0, got {}", cfg.deplosive.hp_cutoff_hz)));
        }
        let d = &cfg.deplosive;
        if !d.low_band_hz.is_finite() || !d.mid_band_hz.is_finite() || !d.ratio_threshold.is_finite() || d.ratio_threshold <= 0.0 || !d.attack_ms.is_finite() || d.attack_ms <= 0.0 || !d.release_ms.is_finite() || d.release_ms <= 0.0 {
            return Err(AudioError::InvalidArgument("deplosive parameters must be finite and positive".to_string()));
        }
    }
    if cfg.declick.enabled {
        if !(MIN_AR_ORDER..=MAX_AR_ORDER).contains(&cfg.declick.ar_order) {
            return Err(AudioError::InvalidArgument(format!("declick ar_order must be in {MIN_AR_ORDER}..={MAX_AR_ORDER}")));
        }
        if !cfg.declick.threshold_sigma.is_finite() || !(1.5..=20.0).contains(&cfg.declick.threshold_sigma) {
            return Err(AudioError::InvalidArgument("declick threshold_sigma must be in 1.5..=20.0".to_string()));
        }
        if cfg.declick.max_click_run == 0 || cfg.declick.max_click_run > MAX_CLICK_RUN {
            return Err(AudioError::InvalidArgument(format!("declick max_click_run must be in 1..={MAX_CLICK_RUN}")));
        }
    }
    if cfg.declip.enabled {
        if !cfg.declip.clip_threshold.is_finite() || !(0.1..=1.0).contains(&cfg.declip.clip_threshold) {
            return Err(AudioError::InvalidArgument("declip clip_threshold must be in 0.1..=1.0".to_string()));
        }
        if cfg.declip.min_plateau_samples < 2 || cfg.declip.min_plateau_samples > 64 {
            return Err(AudioError::InvalidArgument("declip min_plateau_samples must be in 2..=64".to_string()));
        }
        if !(MIN_AR_ORDER..=MAX_AR_ORDER).contains(&cfg.declip.ar_order) {
            return Err(AudioError::InvalidArgument(format!("declip ar_order must be in {MIN_AR_ORDER}..={MAX_AR_ORDER}")));
        }
        if !cfg.declip.max_overshoot_db.is_finite() || !(0.0..=12.0).contains(&cfg.declip.max_overshoot_db) {
            return Err(AudioError::InvalidArgument("declip max_overshoot_db must be in 0.0..=12.0".to_string()));
        }
    }
    Ok(())
}

/// Applies the dynamic sidechain sub-bass de-plosive stage to one channel in-place.
fn apply_deplosive(channel: &mut [f64], sr: f64, cfg: &DeplosiveConfig) -> usize {
    let mut low_lp = BiquadTdf2::lowpass(sr, cfg.low_band_hz, std::f64::consts::FRAC_1_SQRT_2);
    let mut mid_bp = BiquadTdf2::bandpass(sr, cfg.mid_band_hz, std::f64::consts::FRAC_1_SQRT_2);
    let mut hp4 = HighPass4::new(sr, cfg.hp_cutoff_hz);
    let attack_coeff = (-1.0 / (sr * cfg.attack_ms * 1e-3)).exp();
    let release_coeff = (-1.0 / (sr * cfg.release_ms * 1e-3)).exp();
    let env_coeff = (-1.0 / (sr * 0.015)).exp();

    let mut low_env = 0.0_f64;
    let mut mid_env = 0.0_f64;
    let mut wet = 0.0_f64;
    let mut active_frames = 0usize;

    for sample in channel.iter_mut() {
        let x = *sample;
        let low = low_lp.process(x).abs();
        let mid = mid_bp.process(x).abs();
        low_env = flush_denormal(env_coeff * low_env + (1.0 - env_coeff) * low);
        mid_env = flush_denormal(env_coeff * mid_env + (1.0 - env_coeff) * mid);

        let ratio = low_env / (mid_env + 1e-5);
        let target = if ratio > cfg.ratio_threshold {
            ((ratio - cfg.ratio_threshold) / cfg.ratio_threshold).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let coeff = if target > wet {
            attack_coeff
        } else {
            release_coeff
        };
        wet = flush_denormal(coeff * wet + (1.0 - coeff) * target);
        if wet > 0.1 {
            active_frames += 1;
        }
        let hp_out = hp4.process(x);
        *sample = flush_denormal(x * (1.0 - wet) + hp_out * wet);
    }

    active_frames
}

/// Detects hard-clipped plateau runs with at least `min_plateau` consecutive samples.
fn detect_clip_runs(
    channel: &[f64],
    threshold: f64,
    min_plateau: usize,
) -> (Vec<(usize, usize)>, usize) {
    let mut mask = vec![false; channel.len()];
    let mut i = 0usize;
    while i < channel.len() {
        if channel[i].abs() < threshold {
            i += 1;
            continue;
        }
        let sign = channel[i].signum();
        let start = i;
        while i < channel.len()
            && channel[i].abs() >= threshold
            && channel[i].signum() == sign
        {
            i += 1;
        }
        if i - start >= min_plateau {
            for flag in &mut mask[start..i] {
                *flag = true;
            }
        }
    }
    collect_runs(&mask, MAX_CLICK_RUN)
}

/// Runs the Broadcast Audio Restoration pipeline on interleaved `f32` PCM samples.
///
/// Fails closed on non-finite input samples, invalid sample rate (`8000..=384000 Hz`),
/// invalid channel count (`1..=16`), unaligned buffer lengths, or out-of-range config fields.
pub fn restore_audio_f32(
    interleaved: &[f32],
    channels: u32,
    sample_rate_hz: u32,
    config: &AudioRestorationConfig,
) -> AudioResult<AudioRestorationResult> {
    if !(8_000..=384_000).contains(&sample_rate_hz) {
        return Err(AudioError::InvalidSampleRate(sample_rate_hz));
    }
    if !(1..=16).contains(&channels) {
        return Err(AudioError::InvalidChannelCount(channels));
    }
    let ch = channels as usize;
    if !interleaved.len().is_multiple_of(ch) {
        return Err(AudioError::InvalidBufferLayout(format!(
            "buffer length {} is not divisible by channel count {ch}",
            interleaved.len()
        )));
    }
    if let Some((idx, _)) = interleaved.iter().enumerate().find(|(_, s)| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(format!(
            "non-finite input sample at index {idx}"
        )));
    }

    let sr = sample_rate_hz as f64;
    validate_config(config, sr)?;

    let frames = interleaved.len() / ch;
    let mut out = vec![0.0_f32; interleaved.len()];
    let mut report = AudioRestorationReport {
        sample_rate_hz,
        channels,
        frames,
        ..Default::default()
    };

    if frames == 0 {
        return Ok(AudioRestorationResult {
            samples: out,
            report,
        });
    }

    let mut chan_buf = vec![0.0_f64; frames];
    let declip_overshoot = 10.0_f64.powf(config.declip.max_overshoot_db / 20.0);
    let declick_overshoot = 2.0_f64;

    for c in 0..ch {
        for f in 0..frames {
            chan_buf[f] = f64::from(interleaved[f * ch + c]);
        }

        if config.dehum.enabled {
            let mut bank = NotchBank::new(
                sr,
                config.dehum.fundamental_hz,
                config.dehum.harmonics,
                config.dehum.q,
            );
            if c == 0 {
                report.notches_applied = bank.len();
            }
            for s in &mut chan_buf {
                *s = bank.process(*s);
            }
        }

        if config.deplosive.enabled {
            report.deplosive_active_frames += apply_deplosive(&mut chan_buf, sr, &config.deplosive);
        }

        if config.declip.enabled {
            let ar_a = burg_ar_coefficients(&chan_buf, config.declip.ar_order);
            let (runs, skipped) = detect_clip_runs(
                &chan_buf,
                f64::from(config.declip.clip_threshold),
                config.declip.min_plateau_samples,
            );
            report.long_bursts_skipped += skipped;
            if !runs.is_empty() {
                let snapshot = chan_buf.clone();
                for (start, end) in runs {
                    let (repaired, used_hermite) =
                        repair_gap_lsar(&snapshot, &ar_a, start, end, declip_overshoot)?;
                    if used_hermite {
                        report.hermite_fallbacks += 1;
                    }
                    chan_buf[start..end].copy_from_slice(&repaired);
                    report.clipped_regions_detected += 1;
                    report.clipped_samples_repaired += end - start;
                }
            }
        }

        if config.declick.enabled {
            let ar_a = burg_ar_coefficients(&chan_buf, config.declick.ar_order);
            let (runs, skipped) = detect_click_runs(
                &chan_buf,
                &ar_a,
                config.declick.threshold_sigma,
                config.declick.max_click_run,
            );
            report.long_bursts_skipped += skipped;
            if !runs.is_empty() {
                let snapshot = chan_buf.clone();
                for (start, end) in runs {
                    let (repaired, used_hermite) =
                        repair_gap_lsar(&snapshot, &ar_a, start, end, declick_overshoot)?;
                    if used_hermite {
                        report.hermite_fallbacks += 1;
                    }
                    chan_buf[start..end].copy_from_slice(&repaired);
                    report.clicks_detected += 1;
                    report.clicks_repaired_samples += end - start;
                }
            }
        }

        for f in 0..frames {
            let cleaned = flush_denormal(chan_buf[f]) as f32;
            let bounded = cleaned.clamp(-MAX_RESTORED_ABS_SAMPLE, MAX_RESTORED_ABS_SAMPLE);
            report.peak_out_abs = report.peak_out_abs.max(bounded.abs());
            out[f * ch + c] = bounded;
        }
    }

    Ok(AudioRestorationResult {
        samples: out,
        report,
    })
}
