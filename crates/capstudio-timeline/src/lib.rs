// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Exact Rational Timeline & Atomic Undo/Redo Engine
// Module:      crates/capstudio-timeline/src/lib.rs
// Purpose:     Single source of truth for timeline tracks, clips, overlap
//              invariants, and atomic grouped Undo/Redo transactions so both
//              manual edits and multi-step AI turns revert cleanly in 1 click.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  No overlapping clips on the same track; every clip has
//              `start >= 0`, `source_in >= 0`, and `duration > 0`.
// Inputs:      `TimelineCommand` via `CommandBus::execute`.
// Outputs:     `CommandReceipt` and immutable `TimelineSnapshot`.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]
#![deny(missing_docs)]

//! Deterministic rational-time timeline engine with atomic grouped history.

use std::collections::BTreeMap;

use capstudio_api::{
    ApiError, ApiResult, Clip, CommandBus, CommandReceipt, TimelineCommand, Track,
};
use serde::{Deserialize, Serialize};

/// Immutable snapshot of all tracks and clips at a given revision.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineSnapshot {
    /// Deterministic ordered map of tracks by track ID.
    pub tracks: BTreeMap<String, Track>,
    /// Deterministic ordered map of clips by clip ID.
    pub clips: BTreeMap<String, Clip>,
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

    fn apply_mutation(&mut self, label: &str, f: impl FnOnce(&mut TimelineSnapshot) -> ApiResult<()>) -> ApiResult<CommandReceipt> {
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
                Ok(())
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capstudio_api::{RationalTime, TrackKind};

    #[test]
    fn atomic_ai_turn_group_undoes_and_redoes_in_one_click() {
        let mut engine = TimelineEngine::new();
        engine
            .execute(TimelineCommand::AddTrack(Track {
                id: "v1".into(),
                name: "Main Video".into(),
                kind: TrackKind::Video,
            }))
            .unwrap();

        engine
            .execute(TimelineCommand::BeginGroup {
                label: "AI rough cut".into(),
            })
            .unwrap();
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: "c1".into(),
                track_id: "v1".into(),
                asset_ref: "media://intro.mp4".into(),
                start: RationalTime::ZERO,
                duration: RationalTime::new(10, 1).unwrap(),
                source_in: RationalTime::ZERO,
            }))
            .unwrap();
        engine
            .execute(TimelineCommand::SplitClip {
                clip_id: "c1".into(),
                at: RationalTime::new(4, 1).unwrap(),
                new_clip_id: "c2".into(),
            })
            .unwrap();
        engine.execute(TimelineCommand::CommitGroup).unwrap();
        assert_eq!(engine.snapshot().clips.len(), 2);

        // Single Undo reverses the entire AI turn cleanly.
        engine.execute(TimelineCommand::Undo).unwrap();
        assert_eq!(engine.snapshot().clips.len(), 0);

        // Single Redo restores both split clips identically.
        engine.execute(TimelineCommand::Redo).unwrap();
        assert_eq!(engine.snapshot().clips.len(), 2);
        assert_eq!(
            engine.snapshot().clips["c2"].source_in,
            RationalTime::new(4, 1).unwrap()
        );
    }

    #[test]
    fn rejects_overlapping_clips_on_same_track() {
        let mut engine = TimelineEngine::new();
        engine
            .execute(TimelineCommand::AddTrack(Track {
                id: "v1".into(),
                name: "Video".into(),
                kind: TrackKind::Video,
            }))
            .unwrap();
        engine
            .execute(TimelineCommand::AddClip(Clip {
                id: "c1".into(),
                track_id: "v1".into(),
                asset_ref: "media://a.mp4".into(),
                start: RationalTime::ZERO,
                duration: RationalTime::new(5, 1).unwrap(),
                source_in: RationalTime::ZERO,
            }))
            .unwrap();
        let err = engine
            .execute(TimelineCommand::AddClip(Clip {
                id: "c2".into(),
                track_id: "v1".into(),
                asset_ref: "media://b.mp4".into(),
                start: RationalTime::new(3, 1).unwrap(),
                duration: RationalTime::new(4, 1).unwrap(),
                source_in: RationalTime::ZERO,
            }))
            .unwrap_err();
        assert!(matches!(err, ApiError::InvariantViolation(_)));
    }
}
