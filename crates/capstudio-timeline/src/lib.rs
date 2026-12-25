// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Exact Rational Timeline & Atomic Undo/Redo Engine
// Module:      crates/capstudio-timeline/src/lib.rs
// Purpose:     Single source of truth for timeline tracks, clips, keyframe
//              animation curves, overlap invariants, and atomic grouped
//              Undo/Redo transactions so both manual edits and multi-step AI
//              turns revert cleanly in 1 click.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  No overlapping clips on the same track; every clip has
//              `start >= 0`, `source_in >= 0`, and `duration > 0`; keyframe
//              tracks maintain sorted unique timestamps and finite parameters.
// Inputs:      `TimelineCommand` via `CommandBus::execute` and
//              `KeyframeCommand` via `TimelineEngine::execute_keyframe`.
// Outputs:     `CommandReceipt` and immutable `TimelineSnapshot`.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]
#![deny(missing_docs)]

//! Deterministic rational-time timeline engine with atomic grouped history
//! and multi-track keyframe animation curves.

/// Compound (nested) timeline clip definitions, DAG validation, and flattening.
pub mod compound_clips;
mod keyframe_math;
/// Multi-track keyframe animation curves (Cubic Bézier + Analytical Spring Physics).
pub mod keyframes;
/// Ripple-linked multi-track markers, spanned regions, and chapter model (M27.4).
pub mod markers;
/// Marker ripple edits, Undo/Redo commands, YouTube chapters, CSV & EDL export (M27.4).
pub mod marker_ops;
/// Multi-camera audio envelope sync and podcast auto-director planning.
pub mod multicam;
/// Myers O((N+M)D) picture-lock timeline reconform diff engine.
pub mod reconform_diff;
mod reconform_myers;
/// Script-to-timeline auto-assembly aligner using Smith–Waterman local DP.
pub mod script_align;
/// Multi-version take-lane comping, audition switching, and atomic flattening.
pub mod take_comping;
mod take_comping_ops;
/// Variable-BPM tempo map and musical grid engine (M26.4).
pub mod tempo_map;
/// Tempo map validation, snapping, and atomic Undo/Redo commands (M26.4).
pub mod tempo_map_ops;
/// Speed ramping, Gauss-Legendre time remapping, and audio rate segment planning.
pub mod time_remap;
/// Exact rational-time Ripple, Roll, Slip, and Slide trim operations.
pub mod trim_engine;
mod trim_ops;

use std::collections::BTreeMap;

use capstudio_api::{
    ApiError, ApiResult, Clip, CommandBus, CommandReceipt, RationalTime, TimelineCommand, Track,
};
use serde::{Deserialize, Serialize};

pub use compound_clips::{ChildCompoundRef, CompoundClipDef, CompoundClipError, CompoundRegistry, FlattenedClipInstance, MAX_NEST_DEPTH};
pub use keyframes::{AnimatableProperty, EasingCurve, Keyframe, KeyframeCommand, KeyframeTrack};
pub use marker_ops::{ChapterEntry, ChapterExportReport, MarkerCommand, apply_ripple_edit, execute_marker_command, export_chapters_csv, export_markers_edl_notes, generate_chapters};
pub use markers::{MAX_MARKERS, MAX_MARKER_TEXT_BYTES, MIN_CHAPTER_SPACING_SECS, MIN_YOUTUBE_CHAPTERS, MarkerCategory, MarkerColor, MarkerStatus, MarkerTrack, RippleShiftReport, TimelineMarker};
pub use multicam::{build_multicam_timeline_commands, estimate_audio_sync_offset_ms, plan_multicam_cuts, CameraAngle, MulticamCutDecision, MulticamDirectorConfig, MulticamError, MulticamPlan, SpeakerActivitySegment};
pub use reconform_diff::{ClipFingerprint, DEFAULT_MAX_EDIT_DISTANCE, DEFAULT_MAX_EVENTS, ReconformClip, ReconformConfig, ReconformDeltaKind, ReconformError, ReconformEvent, ReconformReport, compute_reconform_diff};
pub use script_align::{align_script_to_timeline, tokenize_script_text, AlignedTakeSegment, ScriptAlignConfig, ScriptAlignError, ScriptAssemblyPlan, ScriptLine, TakeTranscript, TranscriptToken, MAX_DP_MATRIX_CELLS};
pub use take_comping::{AuditionSlot, CompFlattenPlan, CompSegment, CrossfadeCurve, CrossfadeHint, FlattenedTakeClip, TakeCompError, TakeLane, DEFAULT_COMP_XFADE_MS, MAX_COMP_SEGMENTS, MAX_COMP_XFADE_MS, MAX_TAKES_PER_SLOT, MAX_TAKE_RATING};
pub use tempo_map::{DEFAULT_BPM_MICRO, GridDivision, MAX_BPM_MICRO, MAX_TEMPO_NODES, MAX_TIME_SIGNATURES, MIN_BPM_MICRO, MusicalPos, PPQN, SnapMode, TempoCurve, TempoMap, TempoNode, TimeSignature};
pub use tempo_map_ops::{TempoMapCommand, apply_tempo_command, execute_tempo_command, quantize_time_to_frame, snap_time_to_grid, validate_tempo_map, validate_tempo_node, validate_time_signature};
pub use time_remap::{AudioRateSegment, SourceTimeSample, SpeedRampCurve, SpeedRampPoint, TimeRemapMode, TimeRemapPlan};
pub use trim_engine::{apply_trim_operation, AudioMicroFadeHint, TrimClip, TrimConfig, TrimEdge, TrimError, TrimOperation, TrimResult, DEFAULT_AUDIO_XFADE_MS, MAX_AUDIO_XFADE_MS};

/// Immutable snapshot of all tracks, clips, and keyframe animation curves at a given revision.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineSnapshot {
    /// Deterministic ordered map of tracks by track ID.
    pub tracks: BTreeMap<String, Track>,
    /// Deterministic ordered map of clips by clip ID.
    pub clips: BTreeMap<String, Clip>,
    /// Deterministic ordered map of per-clip animatable property keyframe tracks.
    #[serde(default)]
    pub keyframe_tracks: BTreeMap<String, BTreeMap<AnimatableProperty, KeyframeTrack>>,
    /// Variable-BPM tempo map and time signature table (M26.4).
    #[serde(default)]
    pub tempo_map: TempoMap,
    /// Ripple-linked multi-track markers and chapter boundaries (M27.4).
    #[serde(default)]
    pub markers: MarkerTrack,
}

impl TimelineSnapshot {
    /// Returns the keyframe track for `(clip_id, property)`, if any keyframes exist.
    #[must_use]
    pub fn keyframe_track(
        &self,
        clip_id: &str,
        property: AnimatableProperty,
    ) -> Option<&KeyframeTrack> {
        self.keyframe_tracks
            .get(clip_id)
            .and_then(|props| props.get(&property))
    }
}

#[derive(Debug, Clone)]
struct HistoryEntry {
    label: String,
    before: TimelineSnapshot,
    after: TimelineSnapshot,
}

#[derive(Debug, Clone)]
struct ActiveGroup {
    label: String,
    before: TimelineSnapshot,
}

/// Deterministic timeline engine implementing `CommandBus`.
#[derive(Debug, Default)]
pub struct TimelineEngine {
    state: TimelineSnapshot,
    revision: u64,
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
    active_group: Option<ActiveGroup>,
}

impl TimelineEngine {
    /// Creates an empty timeline engine at revision 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a read-only reference to the current timeline snapshot.
    #[must_use]
    pub const fn snapshot(&self) -> &TimelineSnapshot {
        &self.state
    }

    /// Returns the current monotonic revision counter.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Executes an atomic keyframe command (`SetKeyframe` / `RemoveKeyframe`)
    /// participating in grouped Undo/Redo transactions and snapshot serialization.
    pub fn execute_keyframe(&mut self, command: KeyframeCommand) -> ApiResult<CommandReceipt> {
        match command {
            KeyframeCommand::SetKeyframe {
                clip_id,
                property,
                keyframe,
            } => self.apply_mutation("set_keyframe", |s| {
                if !s.clips.contains_key(&clip_id) {
                    return Err(ApiError::NotFound(format!("clip '{clip_id}'")));
                }
                s.keyframe_tracks
                    .entry(clip_id)
                    .or_default()
                    .entry(property)
                    .or_default()
                    .set_keyframe(keyframe)
            }),
            KeyframeCommand::RemoveKeyframe {
                clip_id,
                property,
                time,
            } => self.apply_mutation("remove_keyframe", |s| {
                if !s.clips.contains_key(&clip_id) {
                    return Err(ApiError::NotFound(format!("clip '{clip_id}'")));
                }
                let props = s.keyframe_tracks.get_mut(&clip_id).ok_or_else(|| {
                    ApiError::NotFound(format!("no keyframes on clip '{clip_id}'"))
                })?;
                let track = props.get_mut(&property).ok_or_else(|| {
                    ApiError::NotFound(format!(
                        "no keyframes for property '{property:?}' on clip '{clip_id}'"
                    ))
                })?;
                track.remove_keyframe(time)?;
                if track.is_empty() {
                    props.remove(&property);
                }
                if props.is_empty() {
                    s.keyframe_tracks.remove(&clip_id);
                }
                Ok(())
            }),
        }
    }

    /// Evaluates an animatable property on `clip_id` at exact rational time `at`.
    ///
    /// Returns `Ok(None)` when the clip exists but has no keyframes for `property`,
    /// or `Err(ApiError::NotFound)` when `clip_id` does not exist.
    pub fn evaluate_property(
        &self,
        clip_id: &str,
        property: AnimatableProperty,
        at: RationalTime,
    ) -> ApiResult<Option<f64>> {
        if !self.state.clips.contains_key(clip_id) {
            return Err(ApiError::NotFound(format!("clip '{clip_id}'")));
        }
        Ok(self
            .state
            .keyframe_track(clip_id, property)
            .map(|track| track.evaluate(at)))
    }

    fn receipt(&self, label: impl Into<String>) -> CommandReceipt {
        CommandReceipt {
            revision: self.revision,
            can_undo: !self.undo_stack.is_empty(),
            can_redo: !self.redo_stack.is_empty(),
            label: label.into(),
        }
    }

    fn validate_clip_placement(
        snapshot: &TimelineSnapshot,
        candidate: &Clip,
        ignore_clip_id: Option<&str>,
    ) -> ApiResult<()> {
        if !snapshot.tracks.contains_key(&candidate.track_id) {
            return Err(ApiError::NotFound(format!(
                "track '{}' does not exist",
                candidate.track_id
            )));
        }
        if candidate.start.is_negative() || candidate.source_in.is_negative() {
            return Err(ApiError::InvariantViolation(
                "clip start and source_in must be non-negative".into(),
            ));
        }
        if !candidate.duration.is_positive() {
            return Err(ApiError::InvariantViolation(
                "clip duration must be strictly positive".into(),
            ));
        }
        let cand_end = candidate.end()?;
        for existing in snapshot.clips.values() {
            if existing.track_id != candidate.track_id {
                continue;
            }
            if ignore_clip_id == Some(existing.id.as_str()) {
                continue;
            }
            let exist_end = existing.end()?;
            if candidate.start < exist_end && existing.start < cand_end {
                return Err(ApiError::InvariantViolation(format!(
                    "clip '{}' overlaps existing clip '{}' on track '{}'",
                    candidate.id, existing.id, candidate.track_id
                )));
            }
        }
        Ok(())
    }

    pub(crate) fn apply_mutation(
        &mut self,
        label: &str,
        f: impl FnOnce(&mut TimelineSnapshot) -> ApiResult<()>,
    ) -> ApiResult<CommandReceipt> {
        let mut next = self.state.clone();
        f(&mut next)?;
        let before = std::mem::replace(&mut self.state, next);
        self.revision += 1;

        if self.active_group.is_none() {
            self.undo_stack.push(HistoryEntry {
                label: label.to_owned(),
                before,
                after: self.state.clone(),
            });
            self.redo_stack.clear();
        }
        Ok(self.receipt(label))
    }
}

impl CommandBus for TimelineEngine {
    fn execute(&mut self, command: TimelineCommand) -> ApiResult<CommandReceipt> {
        match command {
            TimelineCommand::BeginGroup { label } => {
                if self.active_group.is_some() {
                    return Err(ApiError::TransactionError(
                        "nested transaction groups are not allowed".into(),
                    ));
                }
                self.active_group = Some(ActiveGroup {
                    label: label.clone(),
                    before: self.state.clone(),
                });
                Ok(self.receipt(format!("begin:{label}")))
            }
            TimelineCommand::CommitGroup => {
                let group = self.active_group.take().ok_or_else(|| {
                    ApiError::TransactionError("no active transaction group to commit".into())
                })?;
                if group.before != self.state {
                    self.undo_stack.push(HistoryEntry {
                        label: group.label.clone(),
                        before: group.before,
                        after: self.state.clone(),
                    });
                    self.redo_stack.clear();
                }
                Ok(self.receipt(format!("commit:{}", group.label)))
            }
            TimelineCommand::Undo => {
                if self.active_group.is_some() {
                    return Err(ApiError::TransactionError(
                        "cannot undo while a transaction group is open".into(),
                    ));
                }
                let entry = self
                    .undo_stack
                    .pop()
                    .ok_or_else(|| ApiError::HistoryEmpty("nothing to undo".into()))?;
                self.state = entry.before.clone();
                self.revision += 1;
                let label = entry.label.clone();
                self.redo_stack.push(entry);
                Ok(self.receipt(format!("undo:{label}")))
            }
            TimelineCommand::Redo => {
                if self.active_group.is_some() {
                    return Err(ApiError::TransactionError(
                        "cannot redo while a transaction group is open".into(),
                    ));
                }
                let entry = self
                    .redo_stack
                    .pop()
                    .ok_or_else(|| ApiError::HistoryEmpty("nothing to redo".into()))?;
                self.state = entry.after.clone();
                self.revision += 1;
                let label = entry.label.clone();
                self.undo_stack.push(entry);
                Ok(self.receipt(format!("redo:{label}")))
            }
            TimelineCommand::AddTrack(track) => self.apply_mutation("add_track", |s| {
                if s.tracks.contains_key(&track.id) {
                    return Err(ApiError::InvariantViolation(format!(
                        "track '{}' already exists",
                        track.id
                    )));
                }
                s.tracks.insert(track.id.clone(), track);
                Ok(())
            }),
            TimelineCommand::AddClip(clip) => self.apply_mutation("add_clip", |s| {
                if s.clips.contains_key(&clip.id) {
                    return Err(ApiError::InvariantViolation(format!(
                        "clip '{}' already exists",
                        clip.id
                    )));
                }
                Self::validate_clip_placement(s, &clip, None)?;
                s.clips.insert(clip.id.clone(), clip);
                Ok(())
            }),
            TimelineCommand::MoveClip {
                clip_id,
                target_track_id,
                new_start,
            } => self.apply_mutation("move_clip", |s| {
                let mut updated = s
                    .clips
                    .get(&clip_id)
                    .cloned()
                    .ok_or_else(|| ApiError::NotFound(format!("clip '{clip_id}'")))?;
                updated.track_id = target_track_id;
                updated.start = new_start;
                Self::validate_clip_placement(s, &updated, Some(&clip_id))?;
                s.clips.insert(clip_id, updated);
                Ok(())
            }),
            TimelineCommand::TrimClip {
                clip_id,
                new_source_in,
                new_duration,
            } => self.apply_mutation("trim_clip", |s| {
                let mut updated = s
                    .clips
                    .get(&clip_id)
                    .cloned()
                    .ok_or_else(|| ApiError::NotFound(format!("clip '{clip_id}'")))?;
                updated.source_in = new_source_in;
                updated.duration = new_duration;
                Self::validate_clip_placement(s, &updated, Some(&clip_id))?;
                s.clips.insert(clip_id, updated);
                Ok(())
            }),
            TimelineCommand::SplitClip {
                clip_id,
                at,
                new_clip_id,
            } => self.apply_mutation("split_clip", |s| {
                if s.clips.contains_key(&new_clip_id) {
                    return Err(ApiError::InvariantViolation(format!(
                        "clip '{new_clip_id}' already exists"
                    )));
                }
                let orig = s
                    .clips
                    .get(&clip_id)
                    .cloned()
                    .ok_or_else(|| ApiError::NotFound(format!("clip '{clip_id}'")))?;
                let orig_end = orig.end()?;
                if at <= orig.start || at >= orig_end {
                    return Err(ApiError::InvariantViolation(
                        "split point must lie strictly inside clip bounds".into(),
                    ));
                }
                let left_dur = at.checked_sub(orig.start)?;
                let right_dur = orig_end.checked_sub(at)?;
                let left = Clip {
                    duration: left_dur,
                    ..orig.clone()
                };
                let right = Clip {
                    id: new_clip_id.clone(),
                    start: at,
                    duration: right_dur,
                    source_in: orig.source_in.checked_add(left_dur)?,
                    ..orig
                };
                s.clips.insert(clip_id, left);
                s.clips.insert(new_clip_id, right);
                Ok(())
            }),
            TimelineCommand::RemoveClip { clip_id } => self.apply_mutation("remove_clip", |s| {
                s.clips
                    .remove(&clip_id)
                    .ok_or_else(|| ApiError::NotFound(format!("clip '{clip_id}'")))?;
                s.keyframe_tracks.remove(&clip_id);
                Ok(())
            }),
        }
    }
}

/// Milestone 30.2 — Cubic Hermite speed-ramp curve engine and shutter-blur velocity coupling.
pub mod speed_ramp;
pub use speed_ramp::{DEFAULT_SHUTTER_ANGLE_DEG, HermiteKnot, MAX_BLUR_RADIUS_PX, MAX_RAMP_SPEED, MAX_SHUTTER_ANGLE_DEG, MIN_RAMP_SPEED, MIN_SHUTTER_ANGLE_DEG, ShutterBlurConfig, SpeedRampEngine, SpeedRampPreset, SpeedRampSample};

#[cfg(test)]
mod tests;
