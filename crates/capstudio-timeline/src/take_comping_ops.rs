// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Take-Lane Comping Internal Operations & Validators (M25.4)
// Module:      crates/capstudio-timeline/src/take_comping_ops.rs
// Purpose:     Internal exact-rational helpers for take-lane validation,
//              quick-swipe range splitting/coalescing, source handle mapping,
//              and automatic equal-power audio crossfade hint computation.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Exact integer RationalTime arithmetic with zero floating-point
//              drift; fail-closed on handle overflow, gaps, overlaps, or caps.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use std::collections::BTreeSet;

use capstudio_api::{Clip, RationalTime, TimelineCommand};

use crate::take_comping::{
    AuditionSlot, CompFlattenPlan, CompSegment, CrossfadeHint, FlattenedTakeClip, TakeCompError, TakeLane, MAX_COMP_SEGMENTS,
    MAX_COMP_XFADE_MS, MAX_TAKES_PER_SLOT, MAX_TAKE_RATING,
};

pub(crate) fn validate_slot(slot: &AuditionSlot) -> Result<(), TakeCompError> {
    if slot.slot_id.trim().is_empty() {
        return Err(TakeCompError::EmptyIdentifier { field: "slot_id" });
    }
    if slot.track_id.trim().is_empty() {
        return Err(TakeCompError::EmptyIdentifier { field: "track_id" });
    }
    if slot.timeline_start.is_negative() {
        return Err(TakeCompError::InvalidRange("timeline_start must be >= 0".into()));
    }
    if !slot.duration.is_positive() {
        return Err(TakeCompError::InvalidRange("slot duration must be > 0".into()));
    }
    if slot.crossfade_ms > MAX_COMP_XFADE_MS {
        return Err(TakeCompError::InvalidCrossfadeMs(slot.crossfade_ms));
    }
    if slot.takes.is_empty() {
        return Err(TakeCompError::EmptyTakes);
    }
    if slot.takes.len() > MAX_TAKES_PER_SLOT {
        return Err(TakeCompError::TooManyTakes {
            count: slot.takes.len(),
            max: MAX_TAKES_PER_SLOT,
        });
    }
    let mut seen = BTreeSet::new();
    for take in &slot.takes {
        validate_take_lane(take)?;
        if !seen.insert(take.take_id.as_str()) {
            return Err(TakeCompError::DuplicateTakeId(take.take_id.clone()));
        }
    }
    if !seen.contains(slot.active_take_id.as_str()) {
        return Err(TakeCompError::UnknownTakeId(slot.active_take_id.clone()));
    }
    validate_segments(slot)
}

pub(crate) fn validate_take_lane(take: &TakeLane) -> Result<(), TakeCompError> {
    if take.take_id.trim().is_empty() {
        return Err(TakeCompError::EmptyIdentifier { field: "take_id" });
    }
    if take.source_id.trim().is_empty() {
        return Err(TakeCompError::EmptyIdentifier { field: "source_id" });
    }
    if take.src_in.is_negative() || take.src_out <= take.src_in {
        return Err(TakeCompError::InvalidRange(format!(
            "take '{}' requires 0 <= src_in < src_out",
            take.take_id
        )));
    }
    if take.rating > MAX_TAKE_RATING {
        return Err(TakeCompError::InvalidRating(take.rating));
    }
    Ok(())
}

pub(crate) fn validate_segments(slot: &AuditionSlot) -> Result<(), TakeCompError> {
    if slot.segments.is_empty() {
        return Err(TakeCompError::InvariantViolation("segments must not be empty".into()));
    }
    if slot.segments.len() > MAX_COMP_SEGMENTS {
        return Err(TakeCompError::TooManySegments {
            count: slot.segments.len(),
            max: MAX_COMP_SEGMENTS,
        });
    }
    let mut cursor = slot.timeline_start;
    let mut total = RationalTime::ZERO;
    for seg in &slot.segments {
        if !seg.duration.is_positive() {
            return Err(TakeCompError::InvariantViolation(
                "segment duration must be > 0".into(),
            ));
        }
        if seg.timeline_start != cursor {
            return Err(TakeCompError::InvariantViolation(
                "segments must be contiguous with zero gaps and zero overlaps".into(),
            ));
        }
        let seg_end = seg.end()?;
        let take = find_take(slot, &seg.take_id)?;
        let _ = map_segment_source(slot.timeline_start, take, seg.timeline_start, seg_end)?;
        total = total.checked_add(seg.duration)?;
        cursor = seg_end;
    }
    if total != slot.duration || cursor != slot.end()? {
        return Err(TakeCompError::InvariantViolation(
            "sum of segment durations must equal exact slot duration".into(),
        ));
    }
    Ok(())
}

pub(crate) fn find_take<'a>(
    slot: &'a AuditionSlot,
    take_id: &str,
) -> Result<&'a TakeLane, TakeCompError> {
    slot.takes
        .iter()
        .find(|t| t.take_id == take_id)
        .ok_or_else(|| TakeCompError::UnknownTakeId(take_id.to_owned()))
}

pub(crate) fn map_segment_source(
    slot_start: RationalTime,
    take: &TakeLane,
    seg_start: RationalTime,
    seg_end: RationalTime,
) -> Result<(RationalTime, RationalTime), TakeCompError> {
    let offset = seg_start.checked_sub(slot_start)?;
    let duration = seg_end.checked_sub(seg_start)?;
    let src_start = take.src_in.checked_add(offset)?.checked_add(take.sync_offset)?;
    let src_end = src_start.checked_add(duration)?;
    if src_start < take.src_in {
        return Err(TakeCompError::InsufficientHandle {
            take_id: take.take_id.clone(),
            reason: "mapped source_in precedes take src_in".into(),
        });
    }
    if src_end > take.src_out {
        return Err(TakeCompError::InsufficientHandle {
            take_id: take.take_id.clone(),
            reason: "mapped source_out exceeds take src_out".into(),
        });
    }
    Ok((src_start, src_end))
}

pub(crate) fn apply_swipe_range(
    slot: &mut AuditionSlot,
    take_id: &str,
    range_start: RationalTime,
    range_end: RationalTime,
) -> Result<(), TakeCompError> {
    let slot_end = slot.end()?;
    if range_start >= range_end || range_start < slot.timeline_start || range_end > slot_end {
        return Err(TakeCompError::InvalidRange(
            "swipe range must satisfy slot_start <= range_start < range_end <= slot_end".into(),
        ));
    }
    let take = find_take(slot, take_id)?;
    let _ = map_segment_source(slot.timeline_start, take, range_start, range_end)?;

    let mut updated = Vec::with_capacity(slot.segments.len() + 2);
    let mut inserted = false;
    for seg in &slot.segments {
        let seg_end = seg.end()?;
        if seg_end <= range_start || seg.timeline_start >= range_end {
            if !inserted && seg.timeline_start >= range_end {
                updated.push(CompSegment {
                    take_id: take_id.to_owned(),
                    timeline_start: range_start,
                    duration: range_end.checked_sub(range_start)?,
                });
                inserted = true;
            }
            updated.push(seg.clone());
            continue;
        }
        if seg.timeline_start < range_start {
            updated.push(CompSegment {
                take_id: seg.take_id.clone(),
                timeline_start: seg.timeline_start,
                duration: range_start.checked_sub(seg.timeline_start)?,
            });
        }
        if !inserted {
            updated.push(CompSegment {
                take_id: take_id.to_owned(),
                timeline_start: range_start,
                duration: range_end.checked_sub(range_start)?,
            });
            inserted = true;
        }
        if seg_end > range_end {
            updated.push(CompSegment {
                take_id: seg.take_id.clone(),
                timeline_start: range_end,
                duration: seg_end.checked_sub(range_end)?,
            });
        }
    }
    if !inserted {
        updated.push(CompSegment {
            take_id: take_id.to_owned(),
            timeline_start: range_start,
            duration: range_end.checked_sub(range_start)?,
        });
    }
    let merged = coalesce_segments(updated)?;
    if merged.len() > MAX_COMP_SEGMENTS {
        return Err(TakeCompError::TooManySegments {
            count: merged.len(),
            max: MAX_COMP_SEGMENTS,
        });
    }
    slot.segments = merged;
    slot.active_take_id = take_id.to_owned();
    validate_segments(slot)
}

pub(crate) fn compute_crossfade_hints(
    slot: &AuditionSlot,
) -> Result<Vec<CrossfadeHint>, TakeCompError> {
    validate_slot(slot)?;
    let mut hints = Vec::with_capacity(slot.segments.len().saturating_sub(1));
    for pair in slot.segments.windows(2) {
        let (out_seg, in_seg) = (&pair[0], &pair[1]);
        if out_seg.take_id == in_seg.take_id {
            continue;
        }
        let out_take = find_take(slot, &out_seg.take_id)?;
        let in_take = find_take(slot, &in_seg.take_id)?;
        let splice_at = out_seg.end()?;
        let (_, out_src_end) =
            map_segment_source(slot.timeline_start, out_take, out_seg.timeline_start, splice_at)?;
        let (in_src_start, _) =
            map_segment_source(slot.timeline_start, in_take, in_seg.timeline_start, in_seg.end()?)?;

        let out_handle = out_take.src_out.checked_sub(out_src_end)?;
        let in_handle = in_src_start.checked_sub(in_take.src_in)?;
        let half_handle_ms = rational_to_ms_floor(out_handle.min(in_handle));
        let handle_available_ms = half_handle_ms.saturating_mul(2);

        let max_seg_half = rational_to_ms_floor(out_seg.duration)
            .min(rational_to_ms_floor(in_seg.duration))
            / 2;
        let duration_ms = slot.crossfade_ms.min(max_seg_half);

        hints.push(CrossfadeHint {
            at: splice_at,
            duration_ms,
            curve: slot.crossfade_curve,
            outgoing_take_id: out_seg.take_id.clone(),
            incoming_take_id: in_seg.take_id.clone(),
            handle_available_ms,
        });
    }
    Ok(hints)
}

fn coalesce_segments(segments: Vec<CompSegment>) -> Result<Vec<CompSegment>, TakeCompError> {
    let mut out: Vec<CompSegment> = Vec::with_capacity(segments.len());
    for seg in segments {
        if let Some(last) = out.last_mut()
            && last.take_id == seg.take_id
        {
            last.duration = last.duration.checked_add(seg.duration)?;
            continue;
        }
        out.push(seg);
    }
    Ok(out)
}

fn rational_to_ms_floor(t: RationalTime) -> u32 {
    if t.num() <= 0 {
        return 0;
    }
    let ms = (i128::from(t.num()) * 1_000) / i128::from(t.den());
    u32::try_from(ms).unwrap_or(u32::MAX)
}

pub(crate) fn flatten_to_plan(slot: &AuditionSlot) -> Result<CompFlattenPlan, TakeCompError> {
    validate_slot(slot)?;
    let crossfades = compute_crossfade_hints(slot)?;
    let mut clips = Vec::with_capacity(slot.segments.len());
    for (idx, seg) in slot.segments.iter().enumerate() {
        let take = find_take(slot, &seg.take_id)?;
        let (source_in, _) =
            map_segment_source(slot.timeline_start, take, seg.timeline_start, seg.end()?)?;
        clips.push(FlattenedTakeClip {
            clip_id: format!("comp_{}_{idx:04}", slot.slot_id),
            track_id: slot.track_id.clone(),
            take_id: take.take_id.clone(),
            source_id: take.source_id.clone(),
            timeline_start: seg.timeline_start,
            duration: seg.duration,
            source_in,
        });
    }
    Ok(CompFlattenPlan {
        slot_id: slot.slot_id.clone(),
        track_id: slot.track_id.clone(),
        total_duration: slot.duration,
        clips,
        crossfades,
    })
}

pub(crate) fn commit_comp_to_commands(
    slot: &AuditionSlot,
    replaced_clip_ids: &[String],
) -> Result<Vec<TimelineCommand>, TakeCompError> {
    let plan = flatten_to_plan(slot)?;
    let mut cmds = Vec::with_capacity(replaced_clip_ids.len() + plan.clips.len() + 2);
    cmds.push(TimelineCommand::BeginGroup {
        label: format!("take_comp_flatten:{}", slot.slot_id),
    });
    for clip_id in replaced_clip_ids {
        if clip_id.trim().is_empty() {
            return Err(TakeCompError::EmptyIdentifier { field: "replaced_clip_id" });
        }
        cmds.push(TimelineCommand::RemoveClip { clip_id: clip_id.clone() });
    }
    for flat in plan.clips {
        cmds.push(TimelineCommand::AddClip(Clip {
            id: flat.clip_id,
            track_id: flat.track_id,
            asset_ref: flat.source_id,
            start: flat.timeline_start,
            duration: flat.duration,
            source_in: flat.source_in,
        }));
    }
    cmds.push(TimelineCommand::CommitGroup);
    Ok(cmds)
}
