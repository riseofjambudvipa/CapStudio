// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Magnetic Timeline Trim Operation Kernels
// Module:      crates/capstudio-timeline/src/trim_ops.rs
// Purpose:     Internal exact-RationalTime execution kernels for Ripple, Roll,
//              Slip, and Slide trim operations invoked by `trim_engine.rs`.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  All arithmetic uses checked `RationalTime`; handle clamping and
//              fail-closed error paths guarantee zero float drift.
// Inputs:      Mutable `TrimClip` slice and validated `TrimConfig`.
// Outputs:     `(requested_delta, applied_delta)` + shifted IDs + audio hints.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use capstudio_api::RationalTime;

use crate::trim_engine::{
    map_time_err, AudioMicroFadeHint, TrimClip, TrimConfig, TrimEdge, TrimError,
};

fn find_clip_index(clips: &[TrimClip], clip_id: &str) -> Result<usize, TrimError> {
    if clip_id.trim().is_empty() {
        return Err(TrimError::EmptyClipId);
    }
    clips
        .iter()
        .position(|c| c.id == clip_id)
        .ok_or_else(|| TrimError::ClipNotFound {
            clip_id: clip_id.to_string(),
        })
}

fn clamp_or_err(
    delta: RationalTime,
    min_delta: RationalTime,
    max_delta: RationalTime,
    config: &TrimConfig,
    clip_id: &str,
    duration_violation: bool,
) -> Result<RationalTime, TrimError> {
    if min_delta > max_delta {
        return Err(TrimError::InvalidDuration {
            clip_id: clip_id.to_string(),
            reason: "no valid trim range satisfies min_clip_duration and media handles".into(),
        });
    }
    if delta < min_delta || delta > max_delta {
        if config.clamp_to_handles {
            return Ok(delta.clamp(min_delta, max_delta));
        }
        return if duration_violation {
            Err(TrimError::InvalidDuration {
                clip_id: clip_id.to_string(),
                reason: "delta violates min_clip_duration".into(),
            })
        } else {
            Err(TrimError::InvalidHandleBounds {
                clip_id: clip_id.to_string(),
                reason: "delta exceeds available media handles".into(),
            })
        };
    }
    Ok(delta)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_ripple(
    clips: &mut [TrimClip],
    clip_id: &str,
    edge: TrimEdge,
    delta: RationalTime,
    sync_lock: bool,
    config: &TrimConfig,
    shifted_clip_ids: &mut Vec<String>,
    audio_hints: &mut Vec<AudioMicroFadeHint>,
) -> Result<(RationalTime, RationalTime), TrimError> {
    let idx = find_clip_index(clips, clip_id)?;
    let target = clips[idx].clone();
    let old_end = target.end()?;

    let (applied, downstream_shift, edit_point) = match edge {
        TrimEdge::Out => {
            let min_delta = config
                .min_clip_duration
                .checked_sub(target.duration)
                .map_err(map_time_err)?;
            let max_delta = target.tail_handle()?;
            let applied = clamp_or_err(
                delta,
                min_delta,
                max_delta,
                config,
                clip_id,
                delta < min_delta,
            )?;
            clips[idx].duration = target.duration.checked_add(applied).map_err(map_time_err)?;
            let new_end = clips[idx].end()?;
            (applied, applied, new_end)
        }
        TrimEdge::In => {
            let min_delta = RationalTime::ZERO
                .checked_sub(target.source_in)
                .map_err(map_time_err)?;
            let max_delta = target
                .duration
                .checked_sub(config.min_clip_duration)
                .map_err(map_time_err)?;
            let applied = clamp_or_err(
                delta,
                min_delta,
                max_delta,
                config,
                clip_id,
                delta > max_delta,
            )?;
            clips[idx].source_in = target.source_in.checked_add(applied).map_err(map_time_err)?;
            clips[idx].duration = target.duration.checked_sub(applied).map_err(map_time_err)?;
            let shift = RationalTime::ZERO.checked_sub(applied).map_err(map_time_err)?;
            (applied, shift, target.start)
        }
    };

    if downstream_shift != RationalTime::ZERO {
        for (i, clip) in clips.iter_mut().enumerate() {
            if i == idx {
                continue;
            }
            let same_track = clip.track_id == target.track_id;
            if (same_track || (sync_lock && clip.sync_locked)) && clip.start >= old_end {
                let new_start = clip
                    .start
                    .checked_add(downstream_shift)
                    .map_err(map_time_err)?;
                if new_start.is_negative() {
                    return Err(TrimError::InvalidClip {
                        clip_id: clip.id.clone(),
                        reason: "ripple shift would move clip before timeline zero".into(),
                    });
                }
                clip.start = new_start;
                shifted_clip_ids.push(clip.id.clone());
            }
        }
    }

    if target.has_audio && applied != RationalTime::ZERO && config.default_audio_xfade_ms > 0.0 {
        audio_hints.push(AudioMicroFadeHint {
            track_id: target.track_id,
            edit_point,
            duration_ms: config.default_audio_xfade_ms,
            reason: "ripple_edit_boundary".into(),
        });
    }
    Ok((delta, applied))
}

pub(crate) fn apply_roll(
    clips: &mut [TrimClip],
    left_id: &str,
    right_id: &str,
    delta: RationalTime,
    config: &TrimConfig,
    shifted_clip_ids: &mut Vec<String>,
    audio_hints: &mut Vec<AudioMicroFadeHint>,
) -> Result<(RationalTime, RationalTime), TrimError> {
    let left_idx = find_clip_index(clips, left_id)?;
    let right_idx = find_clip_index(clips, right_id)?;
    if left_idx == right_idx
        || clips[left_idx].track_id != clips[right_idx].track_id
        || clips[left_idx].end()? != clips[right_idx].start
    {
        return Err(TrimError::AdjacentClipMissing {
            clip_id: left_id.to_string(),
            side: "right".into(),
        });
    }

    let left = clips[left_idx].clone();
    let right = clips[right_idx].clone();

    let min_left = config
        .min_clip_duration
        .checked_sub(left.duration)
        .map_err(map_time_err)?;
    let min_right = RationalTime::ZERO
        .checked_sub(right.source_in)
        .map_err(map_time_err)?;
    let max_left = left.tail_handle()?;
    let max_right = right
        .duration
        .checked_sub(config.min_clip_duration)
        .map_err(map_time_err)?;

    let min_delta = min_left.max(min_right);
    let max_delta = max_left.min(max_right);
    let dur_violation = delta < min_left || delta > max_right;
    let applied = clamp_or_err(delta, min_delta, max_delta, config, left_id, dur_violation)?;

    clips[left_idx].duration = left.duration.checked_add(applied).map_err(map_time_err)?;
    clips[right_idx].start = right.start.checked_add(applied).map_err(map_time_err)?;
    clips[right_idx].source_in = right.source_in.checked_add(applied).map_err(map_time_err)?;
    clips[right_idx].duration = right.duration.checked_sub(applied).map_err(map_time_err)?;

    if applied != RationalTime::ZERO {
        shifted_clip_ids.push(right.id.clone());
        if (left.has_audio || right.has_audio) && config.default_audio_xfade_ms > 0.0 {
            audio_hints.push(AudioMicroFadeHint {
                track_id: left.track_id,
                edit_point: clips[right_idx].start,
                duration_ms: config.default_audio_xfade_ms,
                reason: "roll_edit_boundary".into(),
            });
        }
    }
    Ok((delta, applied))
}

pub(crate) fn apply_slip(
    clips: &mut [TrimClip],
    clip_id: &str,
    delta: RationalTime,
    config: &TrimConfig,
    audio_hints: &mut Vec<AudioMicroFadeHint>,
) -> Result<(RationalTime, RationalTime), TrimError> {
    let idx = find_clip_index(clips, clip_id)?;
    let target = clips[idx].clone();
    let min_delta = RationalTime::ZERO
        .checked_sub(target.source_in)
        .map_err(map_time_err)?;
    let max_delta = target.tail_handle()?;
    let applied = clamp_or_err(delta, min_delta, max_delta, config, clip_id, false)?;

    clips[idx].source_in = target.source_in.checked_add(applied).map_err(map_time_err)?;

    if target.has_audio && applied != RationalTime::ZERO && config.default_audio_xfade_ms > 0.0 {
        audio_hints.push(AudioMicroFadeHint {
            track_id: target.track_id.clone(),
            edit_point: target.start,
            duration_ms: config.default_audio_xfade_ms,
            reason: "slip_in_boundary".into(),
        });
        let target_end = target.end()?;
        audio_hints.push(AudioMicroFadeHint {
            track_id: target.track_id,
            edit_point: target_end,
            duration_ms: config.default_audio_xfade_ms,
            reason: "slip_out_boundary".into(),
        });
    }
    Ok((delta, applied))
}

pub(crate) fn apply_slide(
    clips: &mut [TrimClip],
    clip_id: &str,
    delta: RationalTime,
    config: &TrimConfig,
    shifted_clip_ids: &mut Vec<String>,
    audio_hints: &mut Vec<AudioMicroFadeHint>,
) -> Result<(RationalTime, RationalTime), TrimError> {
    let idx = find_clip_index(clips, clip_id)?;
    let target = clips[idx].clone();
    let target_end = target.end()?;

    let left_idx = clips
        .iter()
        .enumerate()
        .position(|(i, c)| {
            i != idx && c.track_id == target.track_id && c.end().ok() == Some(target.start)
        })
        .ok_or_else(|| TrimError::AdjacentClipMissing {
            clip_id: clip_id.to_string(),
            side: "left".into(),
        })?;
    let right_idx = clips
        .iter()
        .enumerate()
        .position(|(i, c)| i != idx && c.track_id == target.track_id && c.start == target_end)
        .ok_or_else(|| TrimError::AdjacentClipMissing {
            clip_id: clip_id.to_string(),
            side: "right".into(),
        })?;

    let left = clips[left_idx].clone();
    let right = clips[right_idx].clone();

    let min_left = config
        .min_clip_duration
        .checked_sub(left.duration)
        .map_err(map_time_err)?;
    let min_right = RationalTime::ZERO
        .checked_sub(right.source_in)
        .map_err(map_time_err)?;
    let max_left = left.tail_handle()?;
    let max_right = right
        .duration
        .checked_sub(config.min_clip_duration)
        .map_err(map_time_err)?;

    let min_delta = min_left.max(min_right);
    let max_delta = max_left.min(max_right);
    let dur_violation = delta < min_left || delta > max_right;
    let applied = clamp_or_err(delta, min_delta, max_delta, config, clip_id, dur_violation)?;

    clips[left_idx].duration = left.duration.checked_add(applied).map_err(map_time_err)?;
    clips[idx].start = target.start.checked_add(applied).map_err(map_time_err)?;
    clips[right_idx].start = right.start.checked_add(applied).map_err(map_time_err)?;
    clips[right_idx].source_in = right.source_in.checked_add(applied).map_err(map_time_err)?;
    clips[right_idx].duration = right.duration.checked_sub(applied).map_err(map_time_err)?;

    if applied != RationalTime::ZERO {
        shifted_clip_ids.push(target.id.clone());
        shifted_clip_ids.push(right.id.clone());
        if (left.has_audio || target.has_audio || right.has_audio)
            && config.default_audio_xfade_ms > 0.0
        {
            audio_hints.push(AudioMicroFadeHint {
                track_id: target.track_id.clone(),
                edit_point: clips[idx].start,
                duration_ms: config.default_audio_xfade_ms,
                reason: "slide_left_boundary".into(),
            });
            audio_hints.push(AudioMicroFadeHint {
                track_id: target.track_id,
                edit_point: clips[right_idx].start,
                duration_ms: config.default_audio_xfade_ms,
                reason: "slide_right_boundary".into(),
            });
        }
    }
    Ok((delta, applied))
}
