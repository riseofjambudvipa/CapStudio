// SPDX-License-Identifier: Apache-2.0

//! Beat/transient onset detection and plosive-safe zero-crossing cut snapping.

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Configuration for short-time energy onset detection and cut snapping.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OnsetSnapConfig {
    /// Analysis window size in audio frames (e.g., `512` at 48 kHz ≈ 10.7 ms).
    pub window_frames: usize,
    /// Hop size between consecutive analysis windows in frames (e.g., `256`).
    pub hop_frames: usize,
    /// Minimum RMS ratio (`current_rms / previous_rms`) required to mark an onset.
    pub energy_ratio_threshold: f32,
    /// Minimum absolute RMS floor to ignore low-level room noise.
    pub min_rms_floor: f32,
    /// Minimum refractory separation in frames between detected onsets.
    pub min_separation_frames: usize,
}

impl Default for OnsetSnapConfig {
    fn default() -> Self {
        Self {
            window_frames: 512,
            hop_frames: 256,
            energy_ratio_threshold: 2.2,
            min_rms_floor: 0.05,
            min_separation_frames: 2_400,
        }
    }
}

/// Outcome of snapping a requested edit frame to a beat onset or local zero-crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapOutcome {
    /// Snapped cleanly to a detected beat or transient onset frame.
    BeatOnset(usize),
    /// Snapped to the nearest low-energy zero-crossing to avoid a plosive click/pop.
    ZeroCrossing(usize),
}

impl SnapOutcome {
    /// Returns the resolved frame index regardless of snap strategy.
    #[must_use]
    pub const fn frame(self) -> usize {
        match self {
            Self::BeatOnset(frame) | Self::ZeroCrossing(frame) => frame,
        }
    }
}

/// Detects sharp rhythmic or percussive energy onsets in interleaved `f32` audio.
pub fn detect_energy_onsets(
    samples: &[f32],
    channels: u32,
    config: OnsetSnapConfig,
) -> AudioResult<Vec<usize>> {
    validate_snap_inputs(samples, channels, config)?;

    let ch = channels as usize;
    let total_frames = samples.len() / ch;
    if total_frames < config.window_frames {
        return Ok(Vec::new());
    }

    let mut onsets = Vec::new();
    let mut prev_rms = 0.0_f32;
    let mut last_onset_frame: Option<usize> = None;

    let mut start = 0;
    while start + config.window_frames <= total_frames {
        let rms = window_rms(samples, ch, start, config.window_frames);
        let ratio_ok = if prev_rms <= 1e-6 {
            rms >= config.min_rms_floor
        } else {
            rms >= config.min_rms_floor && (rms / prev_rms) >= config.energy_ratio_threshold
        };

        if ratio_ok {
            let localized = locate_rising_edge_in_window(
                samples,
                ch,
                start,
                config.window_frames,
                config.min_rms_floor,
            );
            let separated = last_onset_frame
                .is_none_or(|prev| localized.saturating_sub(prev) >= config.min_separation_frames);
            if separated {
                onsets.push(localized);
                last_onset_frame = Some(localized);
            }
        }

        prev_rms = rms;
        start += config.hop_frames;
    }

    Ok(onsets)
}

/// Snaps `requested_frame` to the nearest beat onset within `tolerance_frames`, or otherwise
/// to the nearest local zero-crossing within `zero_crossing_radius` to prevent plosive clicks.
pub fn snap_cut_point(
    samples: &[f32],
    channels: u32,
    requested_frame: usize,
    onsets: &[usize],
    tolerance_frames: usize,
    zero_crossing_radius: usize,
) -> AudioResult<SnapOutcome> {
    if !(1..=16).contains(&channels) {
        return Err(AudioError::InvalidChannelCount(channels));
    }
    let ch = channels as usize;
    if samples.is_empty() || !samples.len().is_multiple_of(ch) {
        return Err(AudioError::InvalidBufferLayout(
            "samples must be non-empty and aligned to channel count".to_string(),
        ));
    }

    let total_frames = samples.len() / ch;
    if requested_frame >= total_frames {
        return Err(AudioError::InvalidArgument(format!(
            "requested_frame {requested_frame} out of range for {total_frames} frames"
        )));
    }

    if let Some(&nearest_onset) = onsets
        .iter()
        .filter(|&&onset| onset.abs_diff(requested_frame) <= tolerance_frames)
        .min_by_key(|&&onset| onset.abs_diff(requested_frame))
    {
        return Ok(SnapOutcome::BeatOnset(nearest_onset));
    }

    let search_start = requested_frame.saturating_sub(zero_crossing_radius);
    let search_end = (requested_frame + zero_crossing_radius).min(total_frames - 1);

    let mut best_frame = requested_frame;
    let mut best_distance = usize::MAX;
    let mut best_abs_amp = f32::INFINITY;

    for frame in search_start..search_end {
        let cur = mono_mix_frame(samples, ch, frame);
        let next = mono_mix_frame(samples, ch, frame + 1);
        let crosses_zero = (cur <= 0.0 && next >= 0.0) || (cur >= 0.0 && next <= 0.0);
        if crosses_zero {
            let candidate = if cur.abs() <= next.abs() {
                frame
            } else {
                frame + 1
            };
            let distance = candidate.abs_diff(requested_frame);
            if distance < best_distance {
                best_distance = distance;
                best_frame = candidate;
            }
        }
    }

    if best_distance != usize::MAX {
        return Ok(SnapOutcome::ZeroCrossing(best_frame));
    }

    // Fallback: pick minimum-amplitude frame inside search window to minimize transient pop.
    for frame in search_start..=search_end {
        let amp = mono_mix_frame(samples, ch, frame).abs();
        if amp < best_abs_amp {
            best_abs_amp = amp;
            best_frame = frame;
        }
    }
    Ok(SnapOutcome::ZeroCrossing(best_frame))
}

fn validate_snap_inputs(
    samples: &[f32],
    channels: u32,
    config: OnsetSnapConfig,
) -> AudioResult<()> {
    if !(1..=16).contains(&channels) {
        return Err(AudioError::InvalidChannelCount(channels));
    }
    if samples.is_empty() || !samples.len().is_multiple_of(channels as usize) {
        return Err(AudioError::InvalidBufferLayout(
            "samples must be non-empty and divisible by channel count".to_string(),
        ));
    }
    if config.window_frames == 0 || config.hop_frames == 0 {
        return Err(AudioError::InvalidArgument(
            "window_frames and hop_frames must be greater than zero".to_string(),
        ));
    }
    if !config.energy_ratio_threshold.is_finite() || config.energy_ratio_threshold <= 1.0 {
        return Err(AudioError::InvalidArgument(
            "energy_ratio_threshold must be finite and greater than 1.0".to_string(),
        ));
    }
    Ok(())
}

fn locate_rising_edge_in_window(
    samples: &[f32],
    channels: usize,
    start_frame: usize,
    window_frames: usize,
    threshold: f32,
) -> usize {
    for frame in start_frame..(start_frame + window_frames) {
        if mono_mix_frame(samples, channels, frame).abs() >= threshold {
            return frame;
        }
    }
    start_frame
}

fn window_rms(samples: &[f32], channels: usize, start_frame: usize, window_frames: usize) -> f32 {
    let mut sum_sq = 0.0_f64;
    for frame in start_frame..(start_frame + window_frames) {
        let mono = f64::from(mono_mix_frame(samples, channels, frame));
        sum_sq += mono * mono;
    }
    (sum_sq / window_frames as f64).sqrt() as f32
}

fn mono_mix_frame(samples: &[f32], channels: usize, frame: usize) -> f32 {
    let base = frame * channels;
    let mut acc = 0.0_f32;
    for c in 0..channels {
        acc += samples[base + c];
    }
    acc / channels as f32
}
