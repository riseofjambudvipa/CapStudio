// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Command Bus & Timeline Domain Contracts
// Module:      crates/capstudio-api/src/command.rs
// Purpose:     Typed domain models (`Track`, `Clip`) and `TimelineCommand`
//              contract executed uniformly by UI, CLI, MCP, and AI agents.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Every state mutation is represented as a serializable command.
// Inputs:      `TimelineCommand` variants.
// Outputs:     `CommandReceipt` confirming revision and undo/redo availability.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use serde::{Deserialize, Serialize};

use crate::error::ApiResult;
use crate::time::RationalTime;

/// Media category of a timeline track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrackKind {
    /// Video / composited visual layer.
    Video,
    /// Audio waveform / stem layer.
    Audio,
    /// Captions, kinetic typography, or vector overlay layer.
    Overlay,
}

/// Logical track in a CapStudio timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// Stable unique track identifier.
    pub id: String,
    /// Human-readable track title.
    pub name: String,
    /// Media category.
    pub kind: TrackKind,
}

/// Single media or procedural clip placed on a track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clip {
    /// Stable unique clip identifier.
    pub id: String,
    /// Parent track identifier.
    pub track_id: String,
    /// Asset URI or procedural generator identifier.
    pub asset_ref: String,
    /// Exact start instant on the timeline (`>= 0`).
    pub start: RationalTime,
    /// Exact clip duration (`> 0`).
    pub duration: RationalTime,
    /// Source in-point offset (`>= 0`).
    pub source_in: RationalTime,
}

impl Clip {
    /// Returns the exclusive end instant (`start + duration`).
    pub fn end(&self) -> ApiResult<RationalTime> {
        self.start.checked_add(self.duration)
    }
}

/// Uniform serializable command contract for UI, CLI, MCP, and AI agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimelineCommand {
    /// Adds a new track to the timeline.
    AddTrack(Track),
    /// Inserts a clip onto an existing track (rejecting overlaps).
    AddClip(Clip),
    /// Moves a clip to a new start time (optionally onto another track).
    MoveClip {
        /// Identifier of the clip to move.
        clip_id: String,
        /// Target track identifier.
        target_track_id: String,
        /// New exact timeline start instant.
        new_start: RationalTime,
    },
    /// Trims a clip's duration and source in-point.
    TrimClip {
        /// Identifier of the clip to trim.
        clip_id: String,
        /// New source in-point offset.
        new_source_in: RationalTime,
        /// New exact duration (`> 0`).
        new_duration: RationalTime,
    },
    /// Splits a clip at an exact timeline instant into two adjacent clips.
    SplitClip {
        /// Identifier of the clip to split.
        clip_id: String,
        /// Exact timeline instant strictly inside `(start, end)`.
        at: RationalTime,
        /// Identifier assigned to the newly created right-hand clip.
        new_clip_id: String,
    },
    /// Removes a clip by identifier.
    RemoveClip {
        /// Identifier of the clip to remove.
        clip_id: String,
    },
    /// Begins an atomic undo/redo transaction group (e.g., an AI edit turn).
    BeginGroup {
        /// Human-readable label shown in Undo history.
        label: String,
    },
    /// Commits the active atomic transaction group as a single undoable step.
    CommitGroup,
    /// Reverts the most recent atomic transaction.
    Undo,
    /// Reapplies the most recently undone atomic transaction.
    Redo,
}

/// Receipt returned after executing a command through a `CommandBus`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandReceipt {
    /// Monotonic revision number after command execution.
    pub revision: u64,
    /// Whether an undo step is currently available.
    pub can_undo: bool,
    /// Whether a redo step is currently available.
    pub can_redo: bool,
    /// Optional human-readable description of the executed transaction.
    pub label: String,
}

/// Uniform Software-API entry point implemented by CapStudio engines.
pub trait CommandBus {
    /// Executes a typed `TimelineCommand` atomically.
    fn execute(&mut self, command: TimelineCommand) -> ApiResult<CommandReceipt>;
}
