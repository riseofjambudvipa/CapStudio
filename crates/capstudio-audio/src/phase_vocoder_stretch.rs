// SPDX-License-Identifier: Apache-2.0

//! M24.3 — Laroche–Dolson Phase-Locked STFT Phase Vocoder Time-Stretch & Pitch-Shift.
//!
//! Pure-Rust, zero-GPL, deterministic phase vocoder with:
//! - Periodic Hann analysis/synthesis windowing with weighted squared-Hann OLA normalization
//! - Laroche–Dolson (1999) peak-based identity phase locking across bin regions of influence
//! - Half-wave rectified spectral-flux transient detection with synthesis phase reset
//! - Pitch-shifting (`-12..=+12` semitones) via stretch + Catmull-Rom cubic or linear resampling
//! - Denormal flushing (`|x| < 1e-24 => 0.0`) and `+3 dB` output peak bounding

use std::f64::consts::{PI, TAU};

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};
use crate::m23_dsp::{DENORMAL_FLUSH_THRESHOLD, flush_denormal, radix2_fft_inplace};

/// Re-exported denormal flush threshold (`1e-24`) for phase-vocoder verification.
pub const DENORMAL_FLUSH_THRESHOLD_CHECK: f64 = DENORMAL_FLUSH_THRESHOLD;

/// Minimum supported phase-vocoder FFT window size.
pub const MIN_PVOC_FFT_SIZE: usize = 512;
/// Maximum supported phase-vocoder FFT window size.
pub const MAX_PVOC_FFT_SIZE: usize = 4_096;
/// Default phase-vocoder FFT window size (`1024` samples, 75% overlap => `256` hop).
pub const DEFAULT_PVOC_FFT_SIZE: usize = 1_024;
/// Minimum supported time-stretch ratio (`0.25x` = 4x faster).
pub const MIN_STRETCH_RATIO: f32 = 0.25;
/// Maximum supported time-stretch ratio (`4.0x` = 4x slower).
pub const MAX_STRETCH_RATIO: f32 = 4.0;
/// Minimum supported pitch shift in semitones (`-1` octave).
pub const MIN_PITCH_SEMITONES: f32 = -12.0;
/// Maximum supported pitch shift in semitones (`+1` octave).
pub const MAX_PITCH_SEMITONES: f32 = 12.0;
/// Maximum input sample count accepted per request (100 s at 48 kHz).
pub const MAX_PVOC_SAMPLES: usize = 4_800_000;
/// Maximum output sample count permitted after stretching.
pub const MAX_PVOC_OUTPUT_SAMPLES: usize = 19_200_000;

/// Maximum peak boost factor (`+3.0 dB = 10^(3/20)`).
const MAX_PEAK_BOOST_LINEAR: f64 = 1.412_537_544_622_754_4;

/// Configuration for the Laroche–Dolson phase-locked STFT phase vocoder.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhaseVocoderConfig {
    /// Power-of-two FFT window size in `512..=4096` (default `1024`).
    pub fft_size: usize,
    /// Analysis overlap factor in `2..=8` (default `4` => 75% overlap).
    pub overlap_factor: usize,
    /// Time-stretch ratio in `0.25..=4.0` (`> 1.0` slows down / lengthens).
    pub stretch_ratio: f32,
    /// Pitch shift in semitones in `-12.0..=12.0` (`0.0` disables pitch shift).
    pub pitch_semitones: f32,
    /// Enables Laroche–Dolson (1999) peak-based identity phase locking.
    pub phase_lock: bool,
    /// Enables spectral-flux transient detection and synthesis phase reset.
    pub transient_reset: bool,
    /// Adaptive spectral-flux ratio threshold for transient reset (e.g. `2.5..=8.0`).
    pub transient_threshold: f32,
    /// Uses 4-tap Catmull-Rom cubic resampling for pitch shift (`false` = linear).
    pub use_cubic_resample: bool,
}

impl Default for PhaseVocoderConfig {
    fn default() -> Self {
        Self {
            fft_size: DEFAULT_PVOC_FFT_SIZE,
            overlap_factor: 4,
            stretch_ratio: 1.0,
            pitch_semitones: 0.0,
            phase_lock: true,
            transient_reset: true,
            transient_threshold: 3.0,
            use_cubic_resample: true,
        }
    }
}

/// Request payload for mono phase-vocoder time-stretch and pitch-shift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhaseVocoderRequest {
    /// Input mono `f32` PCM samples.
    pub samples: Vec<f32>,
    /// Sample rate in Hz (`8_000..=384_000`).
    pub sample_rate: u32,
    /// Phase vocoder processing parameters.
    pub config: PhaseVocoderConfig,
}

/// Output buffer and deterministic diagnostics from phase-vocoder processing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhaseVocoderReport {
    /// Time-stretched and/or pitch-shifted mono `f32` PCM samples.
    pub output: Vec<f32>,
    /// Input sample count.
    pub input_len: usize,
    /// Actual output sample count.
    pub output_len: usize,
    /// Exact target sample count (`round(input_len * stretch_ratio)`).
    pub target_len: usize,
    /// FFT size used for STFT analysis and synthesis.
    pub fft_size: usize,
    /// Analysis hop size `Ha` in samples.
    pub analysis_hop: usize,
    /// Synthesis hop size `Hs` in samples.
    pub synthesis_hop: usize,
    /// Number of STFT frames processed.
    pub stft_frames_processed: usize,
    /// Number of spectral-flux transient phase resets triggered.
    pub transient_resets: usize,
    /// Maximum absolute amplitude observed in input.
    pub input_peak_abs: f32,
    /// Maximum absolute amplitude observed in output.
    pub output_peak_abs: f32,
    /// Whether the `+3 dB` ceiling scaler was engaged.
    pub peak_clamped: bool,
}

#[inline]
fn wrap_phase(delta: f64) -> f64 {
    let mut d = delta - TAU * (delta / TAU).round();
    if d <= -PI {
        d += TAU;
    } else if d > PI {
        d -= TAU;
    }
    d
}

fn validate_request(req: &PhaseVocoderRequest) -> AudioResult<f64> {
    if !(8_000..=384_000).contains(&req.sample_rate) {
        return Err(AudioError::InvalidSampleRate(req.sample_rate));
    }
    if req.samples.is_empty() || req.samples.len() > MAX_PVOC_SAMPLES {
        return Err(AudioError::InvalidArgument(format!(
            "input sample count must be in 1..={MAX_PVOC_SAMPLES}"
        )));
    }
    let cfg = req.config;
    if !(MIN_PVOC_FFT_SIZE..=MAX_PVOC_FFT_SIZE).contains(&cfg.fft_size)
        || !cfg.fft_size.is_power_of_two()
    {
        return Err(AudioError::InvalidArgument(format!(
            "fft_size must be a power of two in {MIN_PVOC_FFT_SIZE}..={MAX_PVOC_FFT_SIZE}"
        )));
    }
    if !(2..=8).contains(&cfg.overlap_factor) || !cfg.fft_size.is_multiple_of(cfg.overlap_factor) {
        return Err(AudioError::InvalidArgument(
            "overlap_factor must be in 2..=8 and evenly divide fft_size".to_string(),
        ));
    }
    if !cfg.stretch_ratio.is_finite()
        || !(MIN_STRETCH_RATIO..=MAX_STRETCH_RATIO).contains(&cfg.stretch_ratio)
    {
        return Err(AudioError::InvalidArgument(format!(
            "stretch_ratio must be finite in {MIN_STRETCH_RATIO}..={MAX_STRETCH_RATIO}"
        )));
    }
    if !cfg.pitch_semitones.is_finite()
        || !(MIN_PITCH_SEMITONES..=MAX_PITCH_SEMITONES).contains(&cfg.pitch_semitones)
    {
        return Err(AudioError::InvalidArgument(format!(
            "pitch_semitones must be finite in {MIN_PITCH_SEMITONES}..={MAX_PITCH_SEMITONES}"
        )));
    }
    if !cfg.transient_threshold.is_finite() || cfg.transient_threshold <= 1.0 {
        return Err(AudioError::InvalidArgument(
            "transient_threshold must be finite and > 1.0".to_string(),
        ));
    }
    let mut input_peak = 0.0_f64;
    for &s in &req.samples {
        if !s.is_finite() {
            return Err(AudioError::InvalidArgument(
                "input PCM contains non-finite sample (NaN or Inf)".to_string(),
            ));
        }
        let a = f64::from(s).abs();
        if a > input_peak {
            input_peak = a;
        }
    }
    Ok(input_peak)
}

fn build_periodic_hann(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.5 * (1.0 - (TAU * i as f64 / n as f64).cos()))
        .collect()
}

fn find_spectral_peaks(mag: &[f64], peaks: &mut Vec<usize>) {
    peaks.clear();
    let half = mag.len().saturating_sub(1);
    if half < 4 {
        return;
    }
    for k in 2..=(half - 2) {
        let m = mag[k];
        if m > 1e-12 && m >= mag[k - 2] && m > mag[k - 1] && m >= mag[k + 1] && m >= mag[k + 2] {
            peaks.push(k);
        }
    }
}

fn resample_signal(input: &[f64], target_len: usize, pitch_factor: f64, cubic: bool) -> Vec<f64> {
    if input.is_empty() || target_len == 0 {
        return vec![0.0; target_len];
    }
    let last = input.len() - 1;
    let mut out = Vec::with_capacity(target_len);
    for i in 0..target_len {
        let pos = (i as f64) * pitch_factor;
        let idx = (pos.floor() as usize).min(last);
        let frac = (pos - idx as f64).clamp(0.0, 1.0);
        let sample = if cubic {
            let x0 = input[idx.saturating_sub(1)];
            let x1 = input[idx];
            let x2 = input[(idx + 1).min(last)];
            let x3 = input[(idx + 2).min(last)];
            let f2 = frac * frac;
            let f3 = f2 * frac;
            0.5 * ((2.0 * x1)
                + (-x0 + x2) * frac
                + (2.0 * x0 - 5.0 * x1 + 4.0 * x2 - x3) * f2
                + (-x0 + 3.0 * x1 - 3.0 * x2 + x3) * f3)
        } else {
            let x1 = input[idx];
            let x2 = input[(idx + 1).min(last)];
            x1 + (x2 - x1) * frac
        };
        out.push(flush_denormal(sample));
    }
    out
}

/// Runs the Laroche–Dolson phase-locked STFT phase vocoder on mono `f32` PCM.
pub fn process_phase_vocoder_stretch(req: &PhaseVocoderRequest) -> AudioResult<PhaseVocoderReport> {
    let input_peak = validate_request(req)?;
    let cfg = req.config;
    let input_len = req.samples.len();
    let n = cfg.fft_size;
    let half = n / 2;
    let ha = n / cfg.overlap_factor;
    let pitch_factor = 2.0_f64.powf(f64::from(cfg.pitch_semitones) / 12.0);
    let target_len = ((input_len as f64) * f64::from(cfg.stretch_ratio))
        .round()
        .max(1.0) as usize;
    if target_len > MAX_PVOC_OUTPUT_SAMPLES {
        return Err(AudioError::InvalidArgument(
            "requested output length exceeds maximum safe buffer limit".to_string(),
        ));
    }
    let effective_stretch = f64::from(cfg.stretch_ratio) * pitch_factor;
    let hs = ((ha as f64) * effective_stretch).round().max(1.0) as usize;
    let stretched_target = ((input_len as f64) * effective_stretch).round().max(1.0) as usize;
    if stretched_target > MAX_PVOC_OUTPUT_SAMPLES {
        return Err(AudioError::InvalidArgument(
            "intermediate stretched length exceeds maximum safe buffer limit".to_string(),
        ));
    }

    // Silence fast path: zero-output preserving exact target_len.
    if input_peak == 0.0 {
        return Ok(PhaseVocoderReport {
            output: vec![0.0_f32; target_len],
            input_len,
            output_len: target_len,
            target_len,
            fft_size: n,
            analysis_hop: ha,
            synthesis_hop: hs,
            stft_frames_processed: 0,
            transient_resets: 0,
            input_peak_abs: 0.0,
            output_peak_abs: 0.0,
            peak_clamped: false,
        });
    }

    let window = build_periodic_hann(n);
    // Pad input by half-window on both sides so OLA covers boundaries cleanly.
    let pad = n / 2;
    let mut padded = vec![0.0_f64; input_len + n];
    for (i, &s) in req.samples.iter().enumerate() {
        padded[pad + i] = flush_denormal(f64::from(s));
    }

    let num_frames = (padded.len().saturating_sub(n)) / ha + 1;
    let ola_len = (num_frames.saturating_sub(1)) * hs + n + 1;
    let mut ola_buf = vec![0.0_f64; ola_len];
    let mut weight_sum = vec![0.0_f64; ola_len];

    let mut re = vec![0.0_f64; n];
    let mut im = vec![0.0_f64; n];
    let mut mag = vec![0.0_f64; half + 1];
    let mut prev_mag = vec![0.0_f64; half + 1];
    let mut ana_phase = vec![0.0_f64; half + 1];
    let mut prev_ana_phase = vec![0.0_f64; half + 1];
    let mut syn_phase = vec![0.0_f64; half + 1];
    let mut next_syn_phase = vec![0.0_f64; half + 1];
    let mut peaks = Vec::with_capacity(half / 2);

    let hop_ratio = (hs as f64) / (ha as f64);
    let mut flux_ema = 0.0_f64;
    let mut cooldown = 0usize;
    let mut transient_resets = 0usize;

    for frame_idx in 0..num_frames {
        let in_start = frame_idx * ha;
        for i in 0..n {
            re[i] = padded[in_start + i] * window[i];
            im[i] = 0.0;
        }
        radix2_fft_inplace(&mut re, &mut im, false)?;

        let mut flux = 0.0_f64;
        for k in 0..=half {
            let m = re[k].hypot(im[k]);
            mag[k] = m;
            ana_phase[k] = im[k].atan2(re[k]);
            if frame_idx > 0 && m > prev_mag[k] {
                flux += m - prev_mag[k];
            }
        }

        let is_transient = if frame_idx == 0 {
            false
        } else {
            let energy_floor = input_peak * (n as f64) * 0.02;
            let triggered = cfg.transient_reset
                && cooldown == 0
                && flux > energy_floor
                && flux > f64::from(cfg.transient_threshold) * flux_ema.max(energy_floor * 0.25);
            flux_ema = if frame_idx == 1 {
                flux
            } else {
                0.85 * flux_ema + 0.15 * flux
            };
            cooldown = cooldown.saturating_sub(1);
            if triggered {
                cooldown = 3;
                transient_resets += 1;
            }
            triggered
        };

        if frame_idx == 0 || is_transient {
            next_syn_phase.copy_from_slice(&ana_phase);
        } else {
            // Compute standard phase vocoder advance for all bins first.
            for k in 0..=half {
                let omega_k = TAU * (k as f64) * (ha as f64) / (n as f64);
                let delta = wrap_phase(ana_phase[k] - prev_ana_phase[k] - omega_k);
                next_syn_phase[k] = wrap_phase(syn_phase[k] + (omega_k + delta) * hop_ratio);
            }
            // Apply Laroche-Dolson peak-based identity phase locking over ROIs.
            if cfg.phase_lock {
                find_spectral_peaks(&mag, &mut peaks);
                if !peaks.is_empty() {
                    for (idx, &p) in peaks.iter().enumerate() {
                        let start_k = if idx == 0 {
                            1
                        } else {
                            (peaks[idx - 1] + p) / 2 + 1
                        };
                        let end_k = if idx + 1 == peaks.len() {
                            half - 1
                        } else {
                            (p + peaks[idx + 1]) / 2
                        };
                        let peak_syn = next_syn_phase[p];
                        let peak_ana = ana_phase[p];
                        for k in start_k..=end_k {
                            next_syn_phase[k] = wrap_phase(peak_syn + (ana_phase[k] - peak_ana));
                        }
                    }
                }
            }
        }

        // Conjugate-symmetric synthesis spectrum.
        re[0] = mag[0] * next_syn_phase[0].cos();
        im[0] = 0.0;
        re[half] = mag[half] * next_syn_phase[half].cos();
        im[half] = 0.0;
        for k in 1..half {
            let (s, c) = next_syn_phase[k].sin_cos();
            let rk = mag[k] * c;
            let ik = mag[k] * s;
            re[k] = rk;
            im[k] = ik;
            re[n - k] = rk;
            im[n - k] = -ik;
        }
        radix2_fft_inplace(&mut re, &mut im, true)?;

        let out_start = frame_idx * hs;
        for i in 0..n {
            let w = window[i];
            ola_buf[out_start + i] += re[i] * w;
            weight_sum[out_start + i] += w * w;
        }

        prev_mag.copy_from_slice(&mag);
        prev_ana_phase.copy_from_slice(&ana_phase);
        syn_phase.copy_from_slice(&next_syn_phase);
    }

    // Extract normalized stretched signal skipping the leading synthesis pad.
    let syn_pad = ((pad as f64) * effective_stretch).round() as usize;
    let mut stretched = vec![0.0_f64; stretched_target];
    for (i, dst) in stretched.iter_mut().enumerate() {
        let src = syn_pad + i;
        if src < ola_len && weight_sum[src] > 1e-8 {
            *dst = flush_denormal(ola_buf[src] / weight_sum[src]);
        }
    }

    let final_f64 = if cfg.pitch_semitones.abs() > 1e-6 {
        resample_signal(&stretched, target_len, pitch_factor, cfg.use_cubic_resample)
    } else {
        stretched.resize(target_len, 0.0);
        stretched
    };

    // Enforce +3 dB peak ceiling relative to input peak.
    let max_allowed = input_peak * MAX_PEAK_BOOST_LINEAR;
    let raw_peak = final_f64
        .iter()
        .copied()
        .map(f64::abs)
        .fold(0.0_f64, f64::max);
    let (scale, peak_clamped) = if raw_peak > max_allowed && max_allowed > 0.0 {
        (max_allowed / raw_peak, true)
    } else {
        (1.0, false)
    };

    let mut output = Vec::with_capacity(final_f64.len());
    let mut output_peak = 0.0_f64;
    for sample in final_f64 {
        let s = flush_denormal(sample * scale);
        let a = s.abs();
        if a > output_peak {
            output_peak = a;
        }
        output.push(s as f32);
    }

    Ok(PhaseVocoderReport {
        output_len: output.len(),
        output,
        input_len,
        target_len,
        fft_size: n,
        analysis_hop: ha,
        synthesis_hop: hs,
        stft_frames_processed: num_frames,
        transient_resets,
        input_peak_abs: input_peak as f32,
        output_peak_abs: output_peak as f32,
        peak_clamped,
    })
}
