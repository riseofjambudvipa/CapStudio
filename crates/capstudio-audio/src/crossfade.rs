// SPDX-License-Identifier: Apache-2.0

//! J-cut / L-cut timeline bounds and equal-power raised-cosine crossfade mixing.

use std::f64::consts::FRAC_PI_2;

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

/// Audio transition timing relative to a visual edit cut point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CutTransitionKind {
    /// Audio transitions symmetrically around the video cut.
    SymmetricCrossfade {
        /// Total crossfade overlap in frames.
        overlap_frames: u64,
    },
    /// J-cut: incoming audio starts `audio_lead_frames` before the visual cut.
    JCut {
        /// Number of audio frames that lead the visual cut.
        audio_lead_frames: u64,
        /// Crossfade overlap length in frames.
        overlap_frames: u64,
    },
    /// L-cut: outgoing audio trails `audio_trail_frames` after the visual cut.
    LCut {
        /// Number of audio frames that trail past the visual cut.
        audio_trail_frames: u64,
        /// Crossfade overlap length in frames.
        overlap_frames: u64,
    },
}

/// Fade envelope law applied across the overlap region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrossfadeCurve {
    /// Equal-power cosine/sine crossfade (`cos^2 + sin^2 = 1`, zero center dip).
    EqualPowerCosine,
    /// Linear amplitude crossfade (`1 - t`, `t`) for tightly correlated signals.
    Linear,
}

/// Computed frame window `[start_frame, end_frame)` where the audio crossfade occurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioCutWindow {
    /// Inclusive start frame of the audio transition.
    pub start_frame: u64,
    /// Exclusive end frame of the audio transition.
    pub end_frame: u64,
}

/// Computes the exact audio crossfade window for a video cut at `video_cut_frame`.
pub fn compute_jl_cut_window(
    video_cut_frame: u64,
    transition: CutTransitionKind,
) -> AudioResult<AudioCutWindow> {
    let (center_frame, overlap_frames) = match transition {
        CutTransitionKind::SymmetricCrossfade { overlap_frames } => {
            (video_cut_frame, overlap_frames)
        }
        CutTransitionKind::JCut {
            audio_lead_frames,
            overlap_frames,
        } => {
            let shifted = video_cut_frame.checked_sub(audio_lead_frames).ok_or_else(|| {
                AudioError::InvalidArgument(format!(
                    "J-cut lead ({audio_lead_frames}) exceeds video_cut_frame ({video_cut_frame})"
                ))
            })?;
            (shifted, overlap_frames)
        }
        CutTransitionKind::LCut {
            audio_trail_frames,
            overlap_frames,
        } => {
            let shifted = video_cut_frame
                .checked_add(audio_trail_frames)
                .ok_or_else(|| {
                    AudioError::InvalidArgument("L-cut frame position overflow".to_string())
                })?;
            (shifted, overlap_frames)
        }
    };

    if overlap_frames == 0 {
        return Err(AudioError::InvalidArgument(
            "overlap_frames must be greater than zero".to_string(),
        ));
    }

    let half_before = overlap_frames / 2;
    let start_frame = center_frame.saturating_sub(half_before);
    let end_frame = start_frame.checked_add(overlap_frames).ok_or_else(|| {
        AudioError::InvalidArgument("crossfade end_frame overflow".to_string())
    })?;

    Ok(AudioCutWindow {
        start_frame,
        end_frame,
    })
}

/// Blends equal-length interleaved `outgoing` and `incoming` PCM slices using `curve`.
pub fn render_crossfade_f32(
    outgoing: &[f32],
    incoming: &[f32],
    channels: u32,
    curve: CrossfadeCurve,
) -> AudioResult<Vec<f32>> {
    if !(1..=16).contains(&channels) {
        return Err(AudioError::InvalidChannelCount(channels));
    }
    if outgoing.is_empty() || outgoing.len() != incoming.len() {
        return Err(AudioError::InvalidBufferLayout(format!(
            "outgoing ({}) and incoming ({}) buffers must be non-empty and equal length",
            outgoing.len(),
            incoming.len()
        )));
    }
    let ch = channels as usize;
    if !outgoing.len().is_multiple_of(ch) {
        return Err(AudioError::InvalidBufferLayout(format!(
            "buffer length {} is not divisible by channel count {channels}",
            outgoing.len()
        )));
    }

    let frame_count = outgoing.len() / ch;
    let mut output = vec![0.0_f32; outgoing.len()];

    for frame in 0..frame_count {
        let t = if frame_count == 1 {
            0.5
        } else {
            frame as f64 / (frame_count - 1) as f64
        };

        let (gain_out, gain_in) = match curve {
            CrossfadeCurve::EqualPowerCosine => {
                let angle = t * FRAC_PI_2;
                (angle.cos() as f32, angle.sin() as f32)
            }
            CrossfadeCurve::Linear => ((1.0 - t) as f32, t as f32),
        };

        let base = frame * ch;
        for c in 0..ch {
            let mixed = outgoing[base + c] * gain_out + incoming[base + c] * gain_in;
            output[base + c] = mixed.clamp(-1.0, 1.0);
        }
    }

    Ok(output)
}
