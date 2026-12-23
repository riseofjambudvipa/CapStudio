// SPDX-License-Identifier: Apache-2.0

//! M25.3 — True-Stereo 8-Line Householder FDN Reverb & Early Reflections (`#94` target).
//!
//! Clean-room Apache-2.0 stereo reverberator based on Jot (1991):
//! - 8 mutually prime delay lines scaled by `room_size` and `sample_rate` (`8_000..=192_000 Hz`)
//! - Orthogonal `8×8` Householder feedback matrix (`H = I - (2/8) 11^T`, `O(N)` per sample)
//! - Per-line 1-pole absorption damping filters for independent low/high `RT60` (`0.1..=12.0 s`)
//! - Stereo tapped early reflections + configurable pre-delay (`0..=250 ms`)
//! - Gentle spread-phase LFO delay-tap modulation, equal-power dry/wet mix, bit-exact dry
//!   passthrough at `wet_mix == 0.0`, and strict denormal flush (`|x| < 1e-24 => 0.0`).

use std::f64::consts::FRAC_PI_2;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::fdn_filters::{
    DelayLine, FDN_LINE_COUNT, FDN_OUT_SIGNS_L, FDN_OUT_SIGNS_R, FdnLfoBank, ImpulseReverbMetrics,
    OnePoleAbsorption, StereoEarlyReflections, analyze_reverb_impulse_response, apply_householder_8,
    compute_prime_delay_lengths, flush_denormal,
};

/// Minimum supported FDN reverb sample rate (Hz).
pub const MIN_FDN_SAMPLE_RATE: u32 = 8_000;
/// Maximum supported FDN reverb sample rate (Hz).
pub const MAX_FDN_SAMPLE_RATE: u32 = 192_000;
/// Minimum supported `RT60` decay time (seconds).
pub const MIN_FDN_RT60_S: f64 = 0.1;
/// Maximum supported `RT60` decay time (seconds).
pub const MAX_FDN_RT60_S: f64 = 12.0;
/// Maximum supported pre-delay (milliseconds).
pub const MAX_FDN_PRE_DELAY_MS: f64 = 250.0;
/// Minimum supported room size scale factor.
pub const MIN_FDN_ROOM_SIZE: f64 = 0.25;
/// Maximum supported room size scale factor.
pub const MAX_FDN_ROOM_SIZE: f64 = 2.0;
/// Maximum LFO modulation rate (Hz).
pub const MAX_FDN_MOD_RATE_HZ: f64 = 5.0;
/// Maximum LFO modulation depth (milliseconds).
pub const MAX_FDN_MOD_DEPTH_MS: f64 = 2.0;
/// Maximum interleaved stereo frames accepted in a single batch call (100 s @ 48 kHz).
pub const MAX_FDN_FRAMES: usize = 4_800_000;

/// Built-in acoustic space presets for the M25.3 FDN reverberator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FdnReverbPreset {
    /// Tight dialogue / booth room (`RT60 ≈ 0.5 s`).
    TightRoom,
    /// Studio vocal plate (`RT60 ≈ 1.5 s`).
    StudioPlate,
    /// Cinematic concert hall (`RT60 ≈ 3.0 s`).
    ConcertHall,
    /// Lush cathedral space (`RT60 ≈ 6.0 s`).
    Cathedral,
}

/// Configuration for the True-Stereo 8-Line Householder FDN Reverb.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FdnReverbConfig {
    /// Sample rate in Hz (`8_000..=192_000`).
    pub sample_rate: u32,
    /// Low-frequency (DC) reverberation time `RT60` in seconds (`0.1..=12.0`).
    pub rt60_low_s: f64,
    /// High-frequency (Nyquist) reverberation time `RT60` in seconds (`0.1..=rt60_low_s`).
    pub rt60_high_s: f64,
    /// Pre-delay before wet onset in milliseconds (`0.0..=250.0`).
    pub pre_delay_ms: f64,
    /// Room size multiplier scaling early reflections and prime FDN delays (`0.25..=2.0`).
    pub room_size: f64,
    /// Early-reflection blend gain (`0.0..=1.0`).
    pub early_level: f64,
    /// Stereo output width (`0.0` mono to `1.0` full true-stereo decorrelated).
    pub stereo_width: f64,
    /// Equal-power wet mix (`0.0` bit-exact dry passthrough to `1.0` 100% wet).
    pub wet_mix: f64,
    /// LFO modulation rate in Hz (`0.0..=5.0`).
    pub mod_rate_hz: f64,
    /// LFO delay-tap modulation depth in milliseconds (`0.0..=2.0`).
    pub mod_depth_ms: f64,
}

impl Default for FdnReverbConfig {
    fn default() -> Self {
        Self::from_preset(FdnReverbPreset::StudioPlate, 48_000)
    }
}

impl FdnReverbConfig {
    /// Constructs a tuned acoustic preset for the given `sample_rate`.
    pub fn from_preset(preset: FdnReverbPreset, sample_rate: u32) -> Self {
        let (rt_lo, rt_hi, pd, size, er, wet, rate, depth) = match preset {
            FdnReverbPreset::TightRoom => (0.52, 0.47, 8.0, 0.65, 0.25, 0.30, 0.60, 0.20),
            FdnReverbPreset::StudioPlate => (1.56, 1.44, 18.0, 1.00, 0.25, 0.35, 0.80, 0.30),
            FdnReverbPreset::ConcertHall => (3.12, 2.88, 30.0, 1.40, 0.25, 0.40, 0.70, 0.35),
            FdnReverbPreset::Cathedral => (6.00, 4.80, 45.0, 1.80, 0.22, 0.45, 0.55, 0.40),
        };
        Self {
            sample_rate,
            rt60_low_s: rt_lo,
            rt60_high_s: rt_hi,
            pre_delay_ms: pd,
            room_size: size,
            early_level: er,
            stereo_width: 1.0,
            wet_mix: wet,
            mod_rate_hz: rate,
            mod_depth_ms: depth,
        }
    }

    /// Validates all parameters fail-closed against NaN/±Inf and physical stability bounds.
    pub fn validate(&self) -> AudioResult<()> {
        if !(MIN_FDN_SAMPLE_RATE..=MAX_FDN_SAMPLE_RATE).contains(&self.sample_rate) {
            return Err(AudioError::InvalidSampleRate(self.sample_rate));
        }
        for (val, lo, hi, name) in [
            (self.rt60_low_s, MIN_FDN_RT60_S, MAX_FDN_RT60_S, "rt60_low_s"),
            (self.rt60_high_s, MIN_FDN_RT60_S, MAX_FDN_RT60_S, "rt60_high_s"),
            (self.pre_delay_ms, 0.0, MAX_FDN_PRE_DELAY_MS, "pre_delay_ms"),
            (self.room_size, MIN_FDN_ROOM_SIZE, MAX_FDN_ROOM_SIZE, "room_size"),
            (self.early_level, 0.0, 1.0, "early_level"),
            (self.stereo_width, 0.0, 1.0, "stereo_width"),
            (self.wet_mix, 0.0, 1.0, "wet_mix"),
            (self.mod_rate_hz, 0.0, MAX_FDN_MOD_RATE_HZ, "mod_rate_hz"),
            (self.mod_depth_ms, 0.0, MAX_FDN_MOD_DEPTH_MS, "mod_depth_ms"),
        ] {
            check_finite_range(val, lo, hi, name)?;
        }
        if self.rt60_high_s > self.rt60_low_s + 1e-9 {
            return Err(AudioError::InvalidArgument(format!(
                "rt60_high_s ({}) must be <= rt60_low_s ({}) for passive damping",
                self.rt60_high_s, self.rt60_low_s
            )));
        }
        Ok(())
    }
}

fn check_finite_range(value: f64, min: f64, max: f64, name: &str) -> AudioResult<()> {
    if !value.is_finite() || value < min || value > max {
        return Err(AudioError::InvalidArgument(format!(
            "{name} must be finite and in [{min}, {max}], got {value}"
        )));
    }
    Ok(())
}

/// Summary report returned by batch FDN reverb processing and FFI probes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FdnReverbReport {
    /// Number of stereo frames processed.
    pub frames_processed: usize,
    /// Sample rate in Hz.
    pub sample_rate: u32,
    /// Mutually prime delay-line lengths in samples for all 8 FDN lines.
    pub prime_delay_lengths: [usize; FDN_LINE_COUNT],
    /// Pre-delay length in samples.
    pub pre_delay_samples: usize,
    /// Output peak level in dBFS (`-120.0` for silence).
    pub output_peak_dbfs: f64,
    /// Output RMS level in dBFS (`-120.0` for silence).
    pub output_rms_dbfs: f64,
    /// Whether bit-exact dry passthrough was active (`wet_mix == 0.0`).
    pub dry_passthrough: bool,
    /// Measured Schroeder `T30` `RT60` (seconds) when impulse analysis was requested.
    pub measured_rt60_s: Option<f64>,
    /// Measured late-tail L/R Pearson correlation `|r(L, R)|` when impulse analysis was requested.
    pub late_tail_lr_correlation: Option<f64>,
    /// Interleaved stereo processed PCM output.
    pub output_pcm: Vec<f32>,
}

/// Streaming True-Stereo 8-Line Householder FDN Reverb processor.
#[derive(Debug, Clone)]
pub struct FdnReverbProcessor {
    config: FdnReverbConfig,
    delay_lengths: [usize; FDN_LINE_COUNT],
    pre_delay_samples: usize,
    pre_delay_l: DelayLine,
    pre_delay_r: DelayLine,
    early_reflections: StereoEarlyReflections,
    fdn_lines: Vec<DelayLine>,
    absorption: [OnePoleAbsorption; FDN_LINE_COUNT],
    lfo_bank: FdnLfoBank,
    dry_gain: f64,
    wet_gain: f64,
}

impl FdnReverbProcessor {
    /// Creates a new validated FDN reverb processor.
    pub fn new(config: FdnReverbConfig) -> AudioResult<Self> {
        config.validate()?;
        let delay_lengths = compute_prime_delay_lengths(config.sample_rate, config.room_size);
        let pre_delay_samples =
            ((config.pre_delay_ms * f64::from(config.sample_rate)) / 1_000.0).round() as usize;
        let mod_margin = ((config.mod_depth_ms * f64::from(config.sample_rate)) / 1_000.0).ceil()
            as usize
            + 4;

        let mut fdn_lines = Vec::with_capacity(FDN_LINE_COUNT);
        let mut absorption = [OnePoleAbsorption::design(17, config.sample_rate, 1.0, 1.0); FDN_LINE_COUNT];
        for i in 0..FDN_LINE_COUNT {
            fdn_lines.push(DelayLine::new(delay_lengths[i] + mod_margin));
            absorption[i] = OnePoleAbsorption::design(
                delay_lengths[i],
                config.sample_rate,
                config.rt60_low_s,
                config.rt60_high_s,
            );
        }

        let (dry_gain, wet_gain) = if config.wet_mix == 0.0 {
            (1.0, 0.0)
        } else if config.wet_mix == 1.0 {
            (0.0, 1.0)
        } else {
            let theta = config.wet_mix * FRAC_PI_2;
            (theta.cos(), theta.sin())
        };

        Ok(Self {
            pre_delay_l: DelayLine::new(pre_delay_samples.max(1) + 4),
            pre_delay_r: DelayLine::new(pre_delay_samples.max(1) + 4),
            early_reflections: StereoEarlyReflections::new(config.sample_rate, config.room_size),
            lfo_bank: FdnLfoBank::new(
                config.sample_rate,
                config.mod_rate_hz,
                config.mod_depth_ms,
            ),
            config,
            delay_lengths,
            pre_delay_samples,
            fdn_lines,
            absorption,
            dry_gain,
            wet_gain,
        })
    }

    /// Returns the 8 mutually prime delay-line lengths in samples.
    pub fn prime_delay_lengths(&self) -> [usize; FDN_LINE_COUNT] {
        self.delay_lengths
    }

    /// Returns the pre-delay length in samples.
    pub fn pre_delay_samples(&self) -> usize {
        self.pre_delay_samples
    }

    /// Resets all delay lines, absorption filters, and LFO phases to deterministic initial state.
    pub fn reset(&mut self) {
        self.pre_delay_l.reset();
        self.pre_delay_r.reset();
        self.early_reflections.reset();
        for line in &mut self.fdn_lines {
            line.reset();
        }
        for filt in &mut self.absorption {
            filt.reset();
        }
        self.lfo_bank.reset();
    }

    /// Processes a single stereo sample pair `(in_l, in_r)`.
    #[inline]
    pub fn process_sample_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        if self.config.wet_mix == 0.0 {
            return (in_l, in_r);
        }
        let dry_l = f64::from(in_l);
        let dry_r = f64::from(in_r);

        // 1. Pre-delay
        let (pd_l, pd_r) = if self.pre_delay_samples > 0 {
            self.pre_delay_l.push(dry_l);
            self.pre_delay_r.push(dry_r);
            (
                self.pre_delay_l.read_int(self.pre_delay_samples),
                self.pre_delay_r.read_int(self.pre_delay_samples),
            )
        } else {
            (dry_l, dry_r)
        };

        // 2. Stereo tapped early reflections
        let (er_l, er_r) = self.early_reflections.process(pd_l, pd_r);

        // 3. Read 8 prime delay lines (with optional gentle LFO modulation) + 1-pole damping
        let mut damped = [0.0f64; FDN_LINE_COUNT];
        let use_mod = self.config.mod_depth_ms > 1e-9;
        for i in 0..FDN_LINE_COUNT {
            let delayed = if use_mod {
                let offset = self.lfo_bank.next_offset(i);
                self.fdn_lines[i].read_frac(self.delay_lengths[i] as f64 + offset)
            } else {
                self.fdn_lines[i].read_int(self.delay_lengths[i])
            };
            damped[i] = self.absorption[i].process(delayed);
        }

        // 4. Orthogonal L/R late-tail readout + stereo width control
        let mut late_l = 0.0f64;
        let mut late_r = 0.0f64;
        for i in 0..FDN_LINE_COUNT {
            late_l += damped[i] * FDN_OUT_SIGNS_L[i];
            late_r += damped[i] * FDN_OUT_SIGNS_R[i];
        }
        let out_norm = 1.0 / (FDN_LINE_COUNT as f64).sqrt();
        late_l *= out_norm;
        late_r *= out_norm;
        let mid = 0.5 * (late_l + late_r);
        let side = 0.5 * (late_l - late_r) * self.config.stereo_width;
        let wide_l = mid + side;
        let wide_r = mid - side;

        // 5. Orthogonal 8x8 Householder mixing + true-stereo input injection
        let fb = apply_householder_8(&damped);
        let in_norm = 0.5 / (1.0_f64 + 0.25 * 0.25).sqrt();
        let src_l = pd_l + 0.12 * er_l;
        let src_r = pd_r + 0.12 * er_r;
        const IN_SIGNS: [f64; 4] = [1.0, -1.0, 1.0, -1.0];
        for i in 0..FDN_LINE_COUNT {
            let sign = IN_SIGNS[i / 2];
            let inject = if i.is_multiple_of(2) {
                sign * (src_l + 0.25 * src_r) * in_norm
            } else {
                sign * (src_r + 0.25 * src_l) * in_norm
            };
            self.fdn_lines[i].push(fb[i] + inject);
        }

        // 6. Blend early reflections + late tail + equal-power dry/wet mix
        let wet_l = er_l * self.config.early_level + wide_l;
        let wet_r = er_r * self.config.early_level + wide_r;
        let out_l = flush_denormal(dry_l * self.dry_gain + wet_l * self.wet_gain) as f32;
        let out_r = flush_denormal(dry_r * self.dry_gain + wet_r * self.wet_gain) as f32;
        (out_l, out_r)
    }
}

/// Processes an interleaved stereo `f32` buffer through the 8-line Householder FDN reverb.
pub fn process_fdn_reverb_stereo(
    interleaved_stereo: &[f32],
    config: &FdnReverbConfig,
) -> AudioResult<FdnReverbReport> {
    if interleaved_stereo.is_empty() || !interleaved_stereo.len().is_multiple_of(2) {
        return Err(AudioError::InvalidBufferLayout(
            "FDN reverb requires non-empty interleaved stereo (even length) buffer".into(),
        ));
    }
    let frames = interleaved_stereo.len() / 2;
    if frames > MAX_FDN_FRAMES {
        return Err(AudioError::InvalidArgument(format!(
            "frame count {frames} exceeds MAX_FDN_FRAMES ({MAX_FDN_FRAMES})"
        )));
    }
    if interleaved_stereo.iter().any(|s| !s.is_finite()) {
        return Err(AudioError::InvalidArgument(
            "input stereo PCM contains NaN or infinite samples".into(),
        ));
    }

    let mut proc = FdnReverbProcessor::new(config.clone())?;
    let mut output_pcm = Vec::with_capacity(interleaved_stereo.len());
    let mut peak = 0.0f64;
    let mut sum_sq = 0.0f64;

    for chunk in interleaved_stereo.as_chunks::<2>().0 {
        let (ol, or) = proc.process_sample_stereo(chunk[0], chunk[1]);
        output_pcm.push(ol);
        output_pcm.push(or);
        let lf = f64::from(ol);
        let rf = f64::from(or);
        peak = peak.max(lf.abs()).max(rf.abs());
        sum_sq += lf * lf + rf * rf;
    }

    let rms = (sum_sq / (output_pcm.len() as f64)).sqrt();
    let output_peak_dbfs = if peak > 1e-6 {
        20.0 * peak.log10()
    } else {
        -120.0
    };
    let output_rms_dbfs = if rms > 1e-6 {
        20.0 * rms.log10()
    } else {
        -120.0
    };

    Ok(FdnReverbReport {
        frames_processed: frames,
        sample_rate: config.sample_rate,
        prime_delay_lengths: proc.prime_delay_lengths(),
        pre_delay_samples: proc.pre_delay_samples(),
        output_peak_dbfs,
        output_rms_dbfs,
        dry_passthrough: config.wet_mix == 0.0,
        measured_rt60_s: None,
        late_tail_lr_correlation: None,
        output_pcm,
    })
}

/// Renders a 100% wet stereo Dirac impulse response and measures ISO 3382 Schroeder `T30` `RT60`
/// and late-tail L/R stereo decorrelation.
pub fn probe_fdn_reverb_impulse(
    config: &FdnReverbConfig,
    ir_duration_s: f64,
) -> AudioResult<(FdnReverbReport, ImpulseReverbMetrics)> {
    config.validate()?;
    if !ir_duration_s.is_finite() || !(0.2..=20.0).contains(&ir_duration_s) {
        return Err(AudioError::InvalidArgument(format!(
            "ir_duration_s must be in [0.2, 20.0], got {ir_duration_s}"
        )));
    }
    let frames = (ir_duration_s * f64::from(config.sample_rate)).round() as usize;
    if frames > MAX_FDN_FRAMES {
        return Err(AudioError::InvalidArgument(format!(
            "IR frame count {frames} exceeds MAX_FDN_FRAMES ({MAX_FDN_FRAMES})"
        )));
    }
    let mut ir_config = config.clone();
    ir_config.wet_mix = 1.0;

    let mut impulse = vec![0.0f32; frames * 2];
    impulse[0] = 1.0;
    impulse[1] = 1.0;

    let mut report = process_fdn_reverb_stereo(&impulse, &ir_config)?;
    let tail_start_ms = ir_config.pre_delay_ms + 60.0 * ir_config.room_size;
    let metrics =
        analyze_reverb_impulse_response(&report.output_pcm, ir_config.sample_rate, tail_start_ms)?;
    report.measured_rt60_s = Some(metrics.measured_rt60_s);
    report.late_tail_lr_correlation = Some(metrics.late_tail_lr_correlation);
    Ok((report, metrics))
}
