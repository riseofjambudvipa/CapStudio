// SPDX-License-Identifier: Apache-2.0

//! Synthetic 5-pulse Flash + 1 kHz Hann-windowed Beep ITU-R BT.1359 A/V sync generator
//! and matched-filter cross-correlation demux analyzer (`max(|t_audio - t_video|) < 15.0 ms`
//! and 10 s drift `<= ±2.0 ms`).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{QaError, QaResult};

/// ITU-R BT.1359 maximum acceptable A/V skew (`15.0 ms`).
pub const ITU_BT1359_MAX_SKEW_MS: f64 = 15.0;

/// Maximum acceptable cumulative A/V drift across 10 seconds (`±2.0 ms`).
pub const MAX_TEN_SECOND_DRIFT_MS: f64 = 2.0;

/// Default synthetic audio beep carrier frequency (`1000.0 Hz`).
pub const DEFAULT_BEEP_FREQ_HZ: f64 = 1000.0;

/// Specification for a synthetic flash + 1 kHz beep A/V sync measurement run.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AvSyncTestSpec {
    /// Audio sample rate in Hz (e.g. `48_000`).
    pub sample_rate_hz: u32,
    /// Video frame rate numerator (e.g. `30_000` for 29.97 NTSC).
    pub fps_num: u32,
    /// Video frame rate denominator (e.g. `1_001` for 29.97 NTSC).
    pub fps_den: u32,
    /// Total signal duration in seconds (default `10.0`).
    pub duration_secs: f64,
    /// Number of evenly spaced flash+beep pulses (default `5`).
    pub pulse_count: usize,
    /// Carrier frequency of the Hann-windowed audio beep in Hz (`1000.0`).
    pub beep_freq_hz: f64,
    /// Duration of each Hann-windowed beep burst in milliseconds (`40.0`).
    pub beep_duration_ms: f64,
    /// Maximum allowed `|t_audio - t_video|` in milliseconds (`15.0`).
    pub max_skew_ms: f64,
    /// Maximum allowed 10-second drift magnitude in milliseconds (`2.0`).
    pub max_drift_ms: f64,
}

impl Default for AvSyncTestSpec {
    fn default() -> Self {
        Self {
            sample_rate_hz: 48_000,
            fps_num: 30_000,
            fps_den: 1_001,
            duration_secs: 10.0,
            pulse_count: 5,
            beep_freq_hz: DEFAULT_BEEP_FREQ_HZ,
            beep_duration_ms: 40.0,
            max_skew_ms: ITU_BT1359_MAX_SKEW_MS,
            max_drift_ms: MAX_TEN_SECOND_DRIFT_MS,
        }
    }
}

impl AvSyncTestSpec {
    /// Returns exact floating-point video frames per second.
    pub fn fps(&self) -> f64 {
        f64::from(self.fps_num) / f64::from(self.fps_den)
    }

    /// Validates all numeric bounds before synthesis or analysis.
    pub fn validate(&self) -> QaResult<()> {
        if self.sample_rate_hz < 8_000 || self.sample_rate_hz > 192_000 {
            return Err(QaError::InvalidSyncSpec(
                "sample_rate_hz must be in 8_000..=192_000".into(),
            ));
        }
        if self.fps_num == 0 || self.fps_den == 0 {
            return Err(QaError::InvalidSyncSpec(
                "fps_num and fps_den must be > 0".into(),
            ));
        }
        let fps = self.fps();
        if !fps.is_finite() || !(1.0..=240.0).contains(&fps) {
            return Err(QaError::InvalidSyncSpec(
                "fps must be finite and in 1.0..=240.0".into(),
            ));
        }
        if !self.duration_secs.is_finite() || !(2.0..=600.0).contains(&self.duration_secs) {
            return Err(QaError::InvalidSyncSpec(
                "duration_secs must be finite and in 2.0..=600.0".into(),
            ));
        }
        if self.pulse_count < 2 || self.pulse_count > 64 {
            return Err(QaError::InvalidSyncSpec(
                "pulse_count must be in 2..=64".into(),
            ));
        }
        if !self.beep_freq_hz.is_finite()
            || self.beep_freq_hz < 100.0
            || self.beep_freq_hz >= f64::from(self.sample_rate_hz) * 0.45
        {
            return Err(QaError::InvalidSyncSpec(
                "beep_freq_hz must be finite and below Nyquist".into(),
            ));
        }
        if !self.beep_duration_ms.is_finite() || !(5.0..=250.0).contains(&self.beep_duration_ms) {
            return Err(QaError::InvalidSyncSpec(
                "beep_duration_ms must be in 5.0..=250.0".into(),
            ));
        }
        if !self.max_skew_ms.is_finite() || self.max_skew_ms <= 0.0 {
            return Err(QaError::InvalidSyncSpec("max_skew_ms must be > 0".into()));
        }
        if !self.max_drift_ms.is_finite() || self.max_drift_ms <= 0.0 {
            return Err(QaError::InvalidSyncSpec("max_drift_ms must be > 0".into()));
        }
        Ok(())
    }
}

/// Generated synthetic video luminance stream and 1 kHz Hann-windowed mono PCM stream.
#[derive(Debug, Clone)]
pub struct SyntheticAvSignal {
    /// Spec used to synthesize this signal.
    pub spec: AvSyncTestSpec,
    /// Per-frame normalized luminance `[0.0, 1.0]` (`1.0` = white flash frame, `0.0` = black).
    pub video_luma_frames: Vec<f32>,
    /// Mono PCM audio samples in `[-1.0, 1.0]`.
    pub audio_mono_pcm: Vec<f32>,
    /// Exact video flash timestamps in milliseconds.
    pub video_pulse_times_ms: Vec<f64>,
}

/// Per-pulse measured video flash timestamp, audio beep timestamp, and skew.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AvPulseMeasurement {
    /// Zero-based pulse index.
    pub pulse_index: usize,
    /// Detected video flash timestamp in milliseconds.
    pub video_time_ms: f64,
    /// Detected 1 kHz audio beep timestamp in milliseconds.
    pub audio_time_ms: f64,
    /// Signed skew `t_audio - t_video` in milliseconds.
    pub skew_ms: f64,
}

/// Aggregate ITU-R BT.1359 A/V sync and 10 s drift report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AvSyncReport {
    /// Per-pulse skew measurements.
    pub measurements: Vec<AvPulseMeasurement>,
    /// Maximum absolute skew `max(|t_audio - t_video|)` in milliseconds.
    pub max_abs_skew_ms: f64,
    /// Linear A/V drift extrapolated to a 10-second window in milliseconds.
    pub drift_10s_ms: f64,
    /// True iff `max_abs_skew_ms < spec.max_skew_ms` and `|drift_10s_ms| <= spec.max_drift_ms`.
    pub passed: bool,
}

/// Synthesizes a deterministic `N`-pulse white-flash + 1 kHz Hann-windowed beep test signal.
///
/// `inject_audio_offset_ms` shifts every audio beep by a fixed offset, and
/// `inject_drift_ms_per_10s` applies linear drift across the 10-second window so both
/// passing and failing CI paths can be verified deterministically.
pub fn generate_flash_beep_signal(
    spec: AvSyncTestSpec,
    inject_audio_offset_ms: f64,
    inject_drift_ms_per_10s: f64,
) -> QaResult<SyntheticAvSignal> {
    spec.validate()?;
    if !inject_audio_offset_ms.is_finite() || !inject_drift_ms_per_10s.is_finite() {
        return Err(QaError::InvalidSyncSpec(
            "injected offset and drift must be finite".into(),
        ));
    }

    let fps = spec.fps();
    let total_frames = (spec.duration_secs * fps).round() as usize;
    let total_samples = (spec.duration_secs * f64::from(spec.sample_rate_hz)).round() as usize;
    let mut video_luma_frames = vec![0.0_f32; total_frames];
    let mut audio_mono_pcm = vec![0.0_f32; total_samples];
    let mut video_pulse_times_ms = Vec::with_capacity(spec.pulse_count);

    // Space pulses cleanly inside [1.0s, duration - 1.0s] so edge windows never clip.
    let margin_s = 1.0_f64.min(spec.duration_secs * 0.15);
    let span_s = spec.duration_secs - 2.0 * margin_s;
    let beep_samples =
        ((spec.beep_duration_ms / 1000.0) * f64::from(spec.sample_rate_hz)).round() as usize;
    let sr = f64::from(spec.sample_rate_hz);

    for i in 0..spec.pulse_count {
        let frac = i as f64 / (spec.pulse_count - 1) as f64;
        let nominal_s = margin_s + frac * span_s;
        let frame_idx = (nominal_s * fps).round() as usize;
        if frame_idx >= total_frames {
            return Err(QaError::InvalidSyncSpec(
                "pulse frame index exceeded signal duration".into(),
            ));
        }
        video_luma_frames[frame_idx] = 1.0;

        let video_ms = (frame_idx as f64 / fps) * 1000.0;
        video_pulse_times_ms.push(video_ms);

        let drift_ms = inject_drift_ms_per_10s * ((video_ms - video_pulse_times_ms[0]) / 10_000.0);
        let audio_center_ms = video_ms + inject_audio_offset_ms + drift_ms;
        let audio_center_sample = ((audio_center_ms / 1000.0) * sr).round() as isize;
        let start_sample = audio_center_sample - (beep_samples as isize / 2);

        for n in 0..beep_samples {
            let idx = start_sample + n as isize;
            if idx >= 0 && (idx as usize) < total_samples {
                let hann = 0.5 * (1.0 - (2.0 * PI * n as f64 / (beep_samples - 1) as f64).cos());
                let t = n as f64 / sr;
                let carrier = (2.0 * PI * spec.beep_freq_hz * t).sin();
                audio_mono_pcm[idx as usize] += (0.85 * hann * carrier) as f32;
            }
        }
    }

    Ok(SyntheticAvSignal {
        spec,
        video_luma_frames,
        audio_mono_pcm,
        video_pulse_times_ms,
    })
}

fn detect_video_flash_times_ms(spec: AvSyncTestSpec, luma: &[f32]) -> Vec<f64> {
    let fps = spec.fps();
    let mut times = Vec::new();
    let mut in_flash = false;
    let mut start = 0usize;

    for (i, &val) in luma.iter().enumerate() {
        if val > 0.5 && !in_flash {
            in_flash = true;
            start = i;
        } else if val <= 0.5 && in_flash {
            let center = (start + i - 1) as f64 / 2.0;
            times.push((center / fps) * 1000.0);
            in_flash = false;
        }
    }
    if in_flash {
        let center = (start + luma.len() - 1) as f64 / 2.0;
        times.push((center / fps) * 1000.0);
    }
    times
}

fn build_quadrature_templates(spec: AvSyncTestSpec) -> (Vec<f64>, Vec<f64>) {
    let sr = f64::from(spec.sample_rate_hz);
    let len = ((spec.beep_duration_ms / 1000.0) * sr).round() as usize;
    let mut sin_tpl = Vec::with_capacity(len);
    let mut cos_tpl = Vec::with_capacity(len);
    for n in 0..len {
        let hann = 0.5 * (1.0 - (2.0 * PI * n as f64 / (len - 1) as f64).cos());
        let phase = 2.0 * PI * spec.beep_freq_hz * (n as f64 / sr);
        sin_tpl.push(hann * phase.sin());
        cos_tpl.push(hann * phase.cos());
    }
    (sin_tpl, cos_tpl)
}

/// Analyzes demuxed video luminance frames and mono PCM audio via quadrature matched-filter
/// cross-correlation around each flash pulse, asserting ITU-R BT.1359 (`< 15.0 ms`) skew and
/// 10-second drift (`<= ±2.0 ms`).
pub fn analyze_av_sync(
    spec: AvSyncTestSpec,
    video_luma_frames: &[f32],
    audio_mono_pcm: &[f32],
) -> QaResult<AvSyncReport> {
    spec.validate()?;
    if video_luma_frames.is_empty() || audio_mono_pcm.is_empty() {
        return Err(QaError::InvalidSyncSpec(
            "video and audio buffers must be non-empty".into(),
        ));
    }

    let video_times = detect_video_flash_times_ms(spec, video_luma_frames);
    if video_times.len() != spec.pulse_count {
        return Err(QaError::PulseCountMismatch {
            expected: spec.pulse_count,
            video_found: video_times.len(),
            audio_found: 0,
        });
    }

    let (sin_tpl, cos_tpl) = build_quadrature_templates(spec);
    let tpl_len = sin_tpl.len();
    let sr = f64::from(spec.sample_rate_hz);
    // Search +/- 200 ms around each flash to reliably catch large skew failures.
    let search_half_samples = (0.200 * sr).round() as isize;
    let min_energy_threshold = (tpl_len as f64) * 0.05;

    let mut measurements = Vec::with_capacity(spec.pulse_count);
    for (pulse_index, &video_ms) in video_times.iter().enumerate() {
        let center_sample = ((video_ms / 1000.0) * sr).round() as isize;
        let lo = (center_sample - search_half_samples - (tpl_len as isize / 2)).max(0) as usize;
        let hi_exclusive = ((center_sample + search_half_samples - (tpl_len as isize / 2))
            .min(audio_mono_pcm.len().saturating_sub(tpl_len) as isize)
            + 1)
        .max(0) as usize;

        if lo >= hi_exclusive {
            return Err(QaError::PulseCountMismatch {
                expected: spec.pulse_count,
                video_found: video_times.len(),
                audio_found: measurements.len(),
            });
        }

        // Coarse stride of 4 samples (~0.08 ms at 48 kHz), then fine 1-sample refinement.
        let mut best_start = lo;
        let mut best_mag = -1.0_f64;
        let mut s = lo;
        while s < hi_exclusive {
            let mag = quadrature_energy(&audio_mono_pcm[s..s + tpl_len], &sin_tpl, &cos_tpl);
            if mag > best_mag {
                best_mag = mag;
                best_start = s;
            }
            s += 4;
        }
        let fine_lo = best_start.saturating_sub(4).max(lo);
        let fine_hi = (best_start + 5).min(hi_exclusive);
        for cand in fine_lo..fine_hi {
            let mag = quadrature_energy(&audio_mono_pcm[cand..cand + tpl_len], &sin_tpl, &cos_tpl);
            if mag > best_mag {
                best_mag = mag;
                best_start = cand;
            }
        }

        if best_mag < min_energy_threshold {
            return Err(QaError::PulseCountMismatch {
                expected: spec.pulse_count,
                video_found: video_times.len(),
                audio_found: measurements.len(),
            });
        }

        let audio_center_sample = best_start as f64 + (tpl_len as f64 / 2.0);
        let audio_time_ms = (audio_center_sample / sr) * 1000.0;
        let skew_ms = audio_time_ms - video_ms;
        measurements.push(AvPulseMeasurement {
            pulse_index,
            video_time_ms: video_ms,
            audio_time_ms,
            skew_ms,
        });
    }

    let max_abs_skew_ms = measurements
        .iter()
        .map(|m| m.skew_ms.abs())
        .fold(0.0_f64, f64::max);

    let (Some(first), Some(last)) = (measurements.first(), measurements.last()) else {
        return Err(QaError::PulseCountMismatch {
            expected: spec.pulse_count,
            video_found: video_times.len(),
            audio_found: measurements.len(),
        });
    };
    let span_ms = (last.video_time_ms - first.video_time_ms).max(1.0);
    let drift_10s_ms = (last.skew_ms - first.skew_ms) * (10_000.0 / span_ms);

    let passed = max_abs_skew_ms < spec.max_skew_ms && drift_10s_ms.abs() <= spec.max_drift_ms;
    Ok(AvSyncReport {
        measurements,
        max_abs_skew_ms,
        drift_10s_ms,
        passed,
    })
}

fn quadrature_energy(slice: &[f32], sin_tpl: &[f64], cos_tpl: &[f64]) -> f64 {
    let mut sum_s = 0.0_f64;
    let mut sum_c = 0.0_f64;
    for ((&x, &s), &c) in slice.iter().zip(sin_tpl).zip(cos_tpl) {
        let xf = f64::from(x);
        sum_s += xf * s;
        sum_c += xf * c;
    }
    (sum_s * sum_s + sum_c * sum_c).sqrt()
}
