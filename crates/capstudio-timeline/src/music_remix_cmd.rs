// SPDX-License-Identifier: Apache-2.0

//! Atomic `TimelineCommand` transaction for beat-synchronous music retargeting
//! (`M38.3`, `#149`).
//!
//! Replaces an existing music clip with its retargeted contiguous beat segments
//! inside a single grouped Undo/Redo transaction so one-click Undo restores the
//! original clip bit-identically.

use capstudio_api::{
    ApiError, ApiResult, Clip, CommandBus, RationalTime, TimelineCommand,
};
use serde::{Deserialize, Serialize};

use crate::TimelineEngine;

/// Maximum permitted segments in a single atomic music remix transaction.
pub const MAX_REMIX_SEGMENTS: usize = 512;
/// Minimum allowed residual stretch ratio (`-3%`).
pub const MIN_RESIDUAL_STRETCH_RATIO: f64 = 0.97;
/// Maximum allowed residual stretch ratio (`+3%`).
pub const MAX_RESIDUAL_STRETCH_RATIO: f64 = 1.03;

/// Single contiguous source-media segment produced by music retargeting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicRemixSegmentSpec {
    /// Source-media in-point for this beat run.
    pub source_in: RationalTime,
    /// Duration of this beat run on the timeline.
    pub duration: RationalTime,
    /// Equal-power crossfade hint at the segment entry (milliseconds).
    pub crossfade_ms: u32,
}

/// Command payload applying a beat-retargeted music arrangement atomically.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicRemixPlanCommand {
    /// Target audio track ID.
    pub track_id: String,
    /// Existing music clip ID to replace.
    pub original_clip_id: String,
    /// Media asset reference for the generated remix clips.
    pub asset_ref: String,
    /// Timeline start position where the remixed arrangement begins.
    pub timeline_start: RationalTime,
    /// Requested exact target duration.
    pub target_duration: RationalTime,
    /// Residual time-stretch ratio bounded within `[0.97, 1.03]`.
    pub residual_stretch_ratio: f64,
    /// Ordered contiguous remix segments to place back-to-back.
    pub segments: Vec<MusicRemixSegmentSpec>,
}

/// Receipt returned after committing a music remix transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicRemixCommitReceipt {
    /// Undo/Redo group label recorded in [`TimelineEngine`].
    pub group_label: String,
    /// Original clip ID removed during replacement.
    pub removed_clip_id: String,
    /// Newly created remix clip IDs in timeline order.
    pub created_clip_ids: Vec<String>,
    /// Combined rational duration of all placed remix segments.
    pub final_duration: RationalTime,
    /// Resulting monotonic timeline revision.
    pub revision: u64,
}

impl MusicRemixPlanCommand {
    /// Validates remix transaction bounds fail-closed.
    pub fn validate(&self) -> ApiResult<()> {
        if self.track_id.trim().is_empty() || self.original_clip_id.trim().is_empty() {
            return Err(ApiError::InvariantViolation(
                "track_id and original_clip_id must be non-empty".into(),
            ));
        }
        if self.asset_ref.trim().is_empty() {
            return Err(ApiError::InvariantViolation(
                "asset_ref must be non-empty".into(),
            ));
        }
        if self.segments.is_empty() || self.segments.len() > MAX_REMIX_SEGMENTS {
            return Err(ApiError::InvariantViolation(format!(
                "segments count must be in 1..={MAX_REMIX_SEGMENTS}"
            )));
        }
        if !self.residual_stretch_ratio.is_finite()
            || !(MIN_RESIDUAL_STRETCH_RATIO..=MAX_RESIDUAL_STRETCH_RATIO)
                .contains(&self.residual_stretch_ratio)
        {
            return Err(ApiError::InvariantViolation(
                "residual_stretch_ratio must be finite in [0.97, 1.03]".into(),
            ));
        }
        if self.timeline_start.is_negative() || !self.target_duration.is_positive() {
            return Err(ApiError::InvalidTime(
                "timeline_start must be >= 0 and target_duration > 0".into(),
            ));
        }
        for seg in &self.segments {
            if seg.source_in.is_negative() || !seg.duration.is_positive() {
                return Err(ApiError::InvalidTime(
                    "each remix segment requires source_in >= 0 and duration > 0".into(),
                ));
            }
            if seg.crossfade_ms > 500 {
                return Err(ApiError::InvariantViolation(
                    "segment crossfade_ms must be <= 500".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Applies [`MusicRemixPlanCommand`] inside a single atomic grouped Undo/Redo
/// transaction on [`TimelineEngine`].
pub fn apply_music_remix_transaction(
    engine: &mut TimelineEngine,
    cmd: &MusicRemixPlanCommand,
) -> ApiResult<MusicRemixCommitReceipt> {
    cmd.validate()?;

    let existing = engine
        .snapshot()
        .clips
        .get(&cmd.original_clip_id)
        .ok_or_else(|| ApiError::NotFound(format!("clip `{}` not found", cmd.original_clip_id)))?;
    if existing.track_id != cmd.track_id {
        return Err(ApiError::InvariantViolation(format!(
            "clip `{}` belongs to track `{}`, not `{}`",
            cmd.original_clip_id, existing.track_id, cmd.track_id
        )));
    }

    let group_label = format!("music_remix:{}", cmd.original_clip_id);
    engine.execute(TimelineCommand::BeginGroup {
        label: group_label.clone(),
    })?;

    engine.execute(TimelineCommand::RemoveClip {
        clip_id: cmd.original_clip_id.clone(),
    })?;

    let mut cursor = cmd.timeline_start;
    let mut created_clip_ids = Vec::with_capacity(cmd.segments.len());
    let mut total_dur = RationalTime::ZERO;

    for (idx, seg) in cmd.segments.iter().enumerate() {
        let clip_id = format!("{}_remix_{idx:03}", cmd.original_clip_id);
        let clip = Clip {
            id: clip_id.clone(),
            track_id: cmd.track_id.clone(),
            asset_ref: cmd.asset_ref.clone(),
            start: cursor,
            duration: seg.duration,
            source_in: seg.source_in,
        };
        engine.execute(TimelineCommand::AddClip(clip))?;
        cursor = cursor.checked_add(seg.duration)?;
        total_dur = total_dur.checked_add(seg.duration)?;
        created_clip_ids.push(clip_id);
    }

    engine.execute(TimelineCommand::CommitGroup)?;

    Ok(MusicRemixCommitReceipt {
        group_label,
        removed_clip_id: cmd.original_clip_id.clone(),
        created_clip_ids,
        final_duration: total_dur,
        revision: engine.revision(),
    })
}
