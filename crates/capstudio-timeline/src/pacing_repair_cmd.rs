// SPDX-License-Identifier: Apache-2.0

//! Atomic 1-click Undo/Redo timeline command transaction for M40.3 pacing repairs.

use capstudio_api::{
    ApiError, ApiResult, Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind,
};
use serde::{Deserialize, Serialize};

use crate::TimelineEngine;

/// Cooldown-validated pacing repair transaction request applied atomically to a track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacingRepairTransaction {
    /// Human-readable group label shown in Undo/Redo history.
    pub label: String,
    /// Target track identifier.
    pub track_id: String,
    /// Ordered non-overlapping clip spans to commit atomically.
    pub repair_clips: Vec<PacingRepairClipSpec>,
}

/// Single clip specification within [`PacingRepairTransaction`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacingRepairClipSpec {
    /// Unique clip identifier.
    pub clip_id: String,
    /// Media/overlay asset identifier.
    pub asset_ref: String,
    /// Timeline start time.
    pub start: RationalTime,
    /// Source in-point.
    pub source_in: RationalTime,
    /// Clip duration (`> 0`).
    pub duration: RationalTime,
}

/// Applies all pacing repair clip insertions as a single atomic `BeginGroup`/`CommitGroup`
/// transaction so the entire AI pacing pass reverts in 1 click.
pub fn apply_pacing_repair_transaction(
    engine: &mut TimelineEngine,
    tx: &PacingRepairTransaction,
) -> ApiResult<usize> {
    if tx.label.trim().is_empty() || tx.track_id.trim().is_empty() {
        return Err(ApiError::InvariantViolation(
            "pacing repair transaction label and track_id must be non-empty".to_owned(),
        ));
    }
    if tx.repair_clips.is_empty() {
        return Ok(0);
    }

    engine.execute(TimelineCommand::BeginGroup {
        label: tx.label.clone(),
    })?;

    if !engine.snapshot().tracks.contains_key(&tx.track_id) {
        engine.execute(TimelineCommand::AddTrack(Track {
            id: tx.track_id.clone(),
            name: "Pacing Repairs".to_owned(),
            kind: TrackKind::Video,
        }))?;
    }

    for clip in &tx.repair_clips {
        engine.execute(TimelineCommand::AddClip(Clip {
            id: clip.clip_id.clone(),
            track_id: tx.track_id.clone(),
            asset_ref: clip.asset_ref.clone(),
            start: clip.start,
            duration: clip.duration,
            source_in: clip.source_in,
        }))?;
    }

    engine.execute(TimelineCommand::CommitGroup)?;
    Ok(tx.repair_clips.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_pacing_repair_undoes_in_one_click() {
        let mut engine = TimelineEngine::new();
        let tx = PacingRepairTransaction {
            label: "M40 Pacing Repair".to_owned(),
            track_id: "v-broll".to_owned(),
            repair_clips: vec![
                PacingRepairClipSpec {
                    clip_id: "broll-1".to_owned(),
                    asset_ref: "asset-punch-1".to_owned(),
                    start: RationalTime::new(60, 30).expect("t1"),
                    source_in: RationalTime::ZERO,
                    duration: RationalTime::new(90, 30).expect("d1"),
                },
                PacingRepairClipSpec {
                    clip_id: "broll-2".to_owned(),
                    asset_ref: "asset-punch-2".to_owned(),
                    start: RationalTime::new(300, 30).expect("t2"),
                    source_in: RationalTime::ZERO,
                    duration: RationalTime::new(60, 30).expect("d2"),
                },
            ],
        };
        let count = apply_pacing_repair_transaction(&mut engine, &tx).expect("commit");
        assert_eq!(count, 2);
        assert_eq!(engine.snapshot().clips.len(), 2);

        engine.execute(TimelineCommand::Undo).expect("1-click undo");
        assert!(engine.snapshot().clips.is_empty());
        engine.execute(TimelineCommand::Redo).expect("1-click redo");
        assert_eq!(engine.snapshot().clips.len(), 2);
    }
}
