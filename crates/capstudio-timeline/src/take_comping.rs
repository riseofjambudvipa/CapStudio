// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Multi-Version Take-Lane Comping & Audition Engine (M25.4)
// Module:      crates/capstudio-timeline/src/take_comping.rs
// Purpose:     Non-destructive multi-take audition slots, exact integer
//              RationalTime quick-swipe comping, automatic equal-power audio
//              crossfade splice hints, handle-coverage validation, and atomic
//              grouped `TimelineCommand` flatten-to-track for 1-click Undo/Redo.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Exact integer `RationalTime` conservation (`sum(seg.duration)
//              == slot.duration`, zero gaps, zero overlaps); zero NTSC drift
//              (`24000/1001`, `30000/1001`, `60000/1001`); fail-closed on
//              duplicate `take_id`, empty takes, rating > 5, handle overflow,
//              or exceeded take/segment ceilings.
// Inputs:      `AuditionSlot`, `TakeLane`, swipe ranges, and crossfade config.
// Outputs:     Validated `CompFlattenPlan`, `Vec<CrossfadeHint>`, and atomic
//              `Vec<TimelineCommand>` batches for `TimelineEngine`.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

//! Multi-version take-lane comping, audition switching, and atomic flattening.

use std::fmt;

use capstudio_api::{ApiError, RationalTime, TimelineCommand};
use serde::{Deserialize, Serialize};

use crate::take_comping_ops::{
    apply_swipe_range, commit_comp_to_commands, compute_crossfade_hints, find_take,
    flatten_to_plan, map_segment_source, validate_slot,
    validate_take_lane,
};

/// Maximum number of candidate takes permitted inside a single audition slot.
pub const MAX_TAKES_PER_SLOT: usize = 64;
/// Maximum number of comp segments permitted inside a single audition slot.
pub const MAX_COMP_SEGMENTS: usize = 512;
/// Default equal-power audio crossfade duration at internal comp splices (ms).
pub const DEFAULT_COMP_XFADE_MS: u32 = 15;
/// Maximum permitted crossfade duration at internal comp splices (ms).
pub const MAX_COMP_XFADE_MS: u32 = 500;
/// Maximum permitted star rating for a take lane (`0..=5`).
pub const MAX_TAKE_RATING: u8 = 5;

/// Audio crossfade curve shape recommended at internal comp splice boundaries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CrossfadeCurve {
    /// Constant-power cosine/sine curve (default for uncorrelated audio takes).
    #[default]
    EqualPower,
    /// Linear amplitude ramp (best for phase-coherent multi-mic takes).
    Linear,
    /// Smooth S-curve taper for gentle dialogue transitions.
    SCurve,
}

/// Errors returned by take-lane comping and audition operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TakeCompError {
    /// Required identifier (slot, track, take, or source) was empty or whitespace.
    EmptyIdentifier {
        /// Name of the field that was empty.
        field: &'static str,
    },
    /// Slot contained zero takes or attempted to remove its final remaining take.
    EmptyTakes,
    /// Take count exceeded `MAX_TAKES_PER_SLOT`.
    TooManyTakes {
        /// Attempted take count.
        count: usize,
        /// Hard upper limit.
        max: usize,
    },
    /// Segment count exceeded `MAX_COMP_SEGMENTS`.
    TooManySegments {
        /// Attempted segment count.
        count: usize,
        /// Hard upper limit.
        max: usize,
    },
    /// Duplicate `take_id` detected inside the same audition slot.
    DuplicateTakeId(String),
    /// Referenced `take_id` does not exist in this audition slot.
    UnknownTakeId(String),
    /// Attempted to remove a take currently used by an active comp segment.
    TakeInUse(String),
    /// Rating exceeded `MAX_TAKE_RATING` (`5`).
    InvalidRating(u8),
    /// Crossfade duration exceeded `MAX_COMP_XFADE_MS`.
    InvalidCrossfadeMs(u32),
    /// Slot or swipe time range was invalid, negative, zero-length, or out of bounds.
    InvalidRange(String),
    /// Take media range (`src_in..src_out`) does not cover the requested segment.
    InsufficientHandle {
        /// Take whose source bounds were violated.
        take_id: String,
        /// Detailed explanation of the coverage violation.
        reason: String,
    },
    /// Segment list failed gapless/non-overlapping duration conservation invariant.
    InvariantViolation(String),
    /// Checked exact rational arithmetic overflowed.
    TimeArithmetic(String),
}

impl fmt::Display for TakeCompError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyIdentifier { field } => write!(f, "{field} must not be empty"),
            Self::EmptyTakes => write!(f, "audition slot must contain at least one take"),
            Self::TooManyTakes { count, max } => write!(f, "take count {count} exceeds max {max}"),
            Self::TooManySegments { count, max } => {
                write!(f, "segment count {count} exceeds max {max}")
            }
            Self::DuplicateTakeId(id) => write!(f, "duplicate take_id '{id}'"),
            Self::UnknownTakeId(id) => write!(f, "unknown take_id '{id}'"),
            Self::TakeInUse(id) => write!(f, "take_id '{id}' is referenced by an active segment"),
            Self::InvalidRating(r) => write!(f, "rating {r} exceeds max {MAX_TAKE_RATING}"),
            Self::InvalidCrossfadeMs(ms) => {
                write!(f, "crossfade_ms {ms} exceeds max {MAX_COMP_XFADE_MS}")
            }
            Self::InvalidRange(msg) => write!(f, "invalid range: {msg}"),
            Self::InsufficientHandle { take_id, reason } => {
                write!(f, "insufficient handle on take '{take_id}': {reason}")
            }
            Self::InvariantViolation(msg) => write!(f, "comp invariant violation: {msg}"),
            Self::TimeArithmetic(msg) => write!(f, "rational time arithmetic error: {msg}"),
        }
    }
}

impl std::error::Error for TakeCompError {}

impl From<ApiError> for TakeCompError {
    fn from(err: ApiError) -> Self {
        Self::TimeArithmetic(err.to_string())
    }
}

/// Candidate media take aligned inside an `AuditionSlot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeLane {
    /// Unique identifier of this take within its parent `AuditionSlot`.
    pub take_id: String,
    /// Asset URI or media identifier backing this take.
    pub source_id: String,
    /// Usable source media start (`>= 0`).
    pub src_in: RationalTime,
    /// Usable source media exclusive end (`> src_in`).
    pub src_out: RationalTime,
    /// Alignment offset relative to `src_in` at `slot.timeline_start`.
    #[serde(default = "zero_time")]
    pub sync_offset: RationalTime,
    /// Editor star rating (`0..=5`).
    #[serde(default)]
    pub rating: u8,
    /// Optional editor notes (e.g. `"best inflection"`, `"room tone clean"`).
    #[serde(default)]
    pub notes: String,
    /// Whether this take is flagged as a favorite pick.
    #[serde(default)]
    pub favorite: bool,
}

const fn zero_time() -> RationalTime {
    RationalTime::ZERO
}

/// Contiguous timeline slice within an `AuditionSlot` assigned to one take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompSegment {
    /// Identifier of the take supplying media for this segment.
    pub take_id: String,
    /// Exact timeline start instant of this segment.
    pub timeline_start: RationalTime,
    /// Exact strictly positive duration of this segment.
    pub duration: RationalTime,
}

impl CompSegment {
    /// Returns the exclusive timeline end instant (`timeline_start + duration`).
    pub fn end(&self) -> Result<RationalTime, TakeCompError> {
        Ok(self.timeline_start.checked_add(self.duration)?)
    }
}

/// Automatic audio crossfade hint emitted at an internal comp splice boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrossfadeHint {
    /// Exact timeline instant of the splice boundary.
    pub at: RationalTime,
    /// Effective crossfade duration in milliseconds (clamped to adjacent segments).
    pub duration_ms: u32,
    /// Recommended crossfade gain curve.
    pub curve: CrossfadeCurve,
    /// Take ending at `at`.
    pub outgoing_take_id: String,
    /// Take starting at `at`.
    pub incoming_take_id: String,
    /// Total symmetric source-media handle available across both sides (ms).
    pub handle_available_ms: u32,
}

/// Resolved flat clip instance produced by flattening an `AuditionSlot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlattenedTakeClip {
    /// Deterministic clip identifier for timeline insertion.
    pub clip_id: String,
    /// Target track identifier.
    pub track_id: String,
    /// Source take identifier.
    pub take_id: String,
    /// Underlying media asset URI.
    pub source_id: String,
    /// Exact timeline start instant.
    pub timeline_start: RationalTime,
    /// Exact clip duration.
    pub duration: RationalTime,
    /// Exact mapped source media in-point.
    pub source_in: RationalTime,
}

/// Lossless flatten plan ready for audio/video rendering or `TimelineEngine` commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompFlattenPlan {
    /// Parent audition slot identifier.
    pub slot_id: String,
    /// Target timeline track identifier.
    pub track_id: String,
    /// Exact total slot duration conserved across all flattened clips.
    pub total_duration: RationalTime,
    /// Ordered, gapless, non-overlapping flattened clips.
    pub clips: Vec<FlattenedTakeClip>,
    /// Automatic audio crossfade hints for every internal take transition.
    pub crossfades: Vec<CrossfadeHint>,
}

/// Non-destructive multi-take audition and quick-swipe comping container.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditionSlot {
    /// Unique identifier of this audition slot.
    pub slot_id: String,
    /// Target timeline track identifier.
    pub track_id: String,
    /// Exact timeline start instant (`>= 0`).
    pub timeline_start: RationalTime,
    /// Exact total slot duration (`> 0`).
    pub duration: RationalTime,
    /// Currently selected primary audition take identifier.
    pub active_take_id: String,
    /// Candidate take lanes belonging to this slot (`1..=MAX_TAKES_PER_SLOT`).
    pub takes: Vec<TakeLane>,
    /// Contiguous comp segments partitioning `[timeline_start, timeline_start + duration)`.
    pub segments: Vec<CompSegment>,
    /// Preferred internal splice crossfade duration in milliseconds.
    pub crossfade_ms: u32,
    /// Preferred internal splice crossfade curve shape.
    pub crossfade_curve: CrossfadeCurve,
}

impl AuditionSlot {
    /// Constructs and validates a new `AuditionSlot` initialized to a full-slot
    /// single segment referencing `active_take_id`.
    pub fn new(
        slot_id: impl Into<String>,
        track_id: impl Into<String>,
        timeline_start: RationalTime,
        duration: RationalTime,
        takes: Vec<TakeLane>,
        active_take_id: impl Into<String>,
    ) -> Result<Self, TakeCompError> {
        let active = active_take_id.into();
        let slot = Self {
            slot_id: slot_id.into(),
            track_id: track_id.into(),
            timeline_start,
            duration,
            active_take_id: active.clone(),
            takes,
            segments: vec![CompSegment {
                take_id: active,
                timeline_start,
                duration,
            }],
            crossfade_ms: DEFAULT_COMP_XFADE_MS,
            crossfade_curve: CrossfadeCurve::EqualPower,
        };
        slot.validate()?;
        Ok(slot)
    }

    /// Returns the exclusive timeline end instant (`timeline_start + duration`).
    pub fn end(&self) -> Result<RationalTime, TakeCompError> {
        Ok(self.timeline_start.checked_add(self.duration)?)
    }

    /// Configures internal splice crossfade duration and curve (fail-closed).
    pub fn set_crossfade(
        &mut self,
        crossfade_ms: u32,
        curve: CrossfadeCurve,
    ) -> Result<(), TakeCompError> {
        if crossfade_ms > MAX_COMP_XFADE_MS {
            return Err(TakeCompError::InvalidCrossfadeMs(crossfade_ms));
        }
        self.crossfade_ms = crossfade_ms;
        self.crossfade_curve = curve;
        Ok(())
    }

    /// Validates every structural, handle-coverage, and exact duration invariant.
    pub fn validate(&self) -> Result<(), TakeCompError> {
        validate_slot(self)
    }

    /// Adds a new candidate take lane to the slot (fail-closed on duplicates or caps).
    pub fn add_take(&mut self, take: TakeLane) -> Result<(), TakeCompError> {
        if self.takes.len() >= MAX_TAKES_PER_SLOT {
            return Err(TakeCompError::TooManyTakes {
                count: self.takes.len() + 1,
                max: MAX_TAKES_PER_SLOT,
            });
        }
        validate_take_lane(&take)?;
        if self.takes.iter().any(|t| t.take_id == take.take_id) {
            return Err(TakeCompError::DuplicateTakeId(take.take_id));
        }
        self.takes.push(take);
        Ok(())
    }

    /// Removes an unused candidate take lane from the slot.
    pub fn remove_take(&mut self, take_id: &str) -> Result<TakeLane, TakeCompError> {
        let Some(pos) = self.takes.iter().position(|t| t.take_id == take_id) else {
            return Err(TakeCompError::UnknownTakeId(take_id.to_owned()));
        };
        if self.takes.len() <= 1 {
            return Err(TakeCompError::EmptyTakes);
        }
        if self.active_take_id == take_id || self.segments.iter().any(|s| s.take_id == take_id) {
            return Err(TakeCompError::TakeInUse(take_id.to_owned()));
        }
        Ok(self.takes.remove(pos))
    }

    /// Updates star rating, favorite flag, and optional notes for a take.
    pub fn rate_take(
        &mut self,
        take_id: &str,
        rating: u8,
        favorite: bool,
        notes: Option<String>,
    ) -> Result<(), TakeCompError> {
        if rating > MAX_TAKE_RATING {
            return Err(TakeCompError::InvalidRating(rating));
        }
        let take = self
            .takes
            .iter_mut()
            .find(|t| t.take_id == take_id)
            .ok_or_else(|| TakeCompError::UnknownTakeId(take_id.to_owned()))?;
        take.rating = rating;
        take.favorite = favorite;
        if let Some(n) = notes {
            take.notes = n;
        }
        Ok(())
    }

    /// Non-destructively switches the entire audition slot to `take_id`.
    pub fn switch_active_take(&mut self, take_id: &str) -> Result<(), TakeCompError> {
        let take = find_take(self, take_id)?;
        let slot_end = self.end()?;
        let _ = map_segment_source(self.timeline_start, take, self.timeline_start, slot_end)?;
        self.active_take_id = take_id.to_owned();
        self.segments = vec![CompSegment {
            take_id: take_id.to_owned(),
            timeline_start: self.timeline_start,
            duration: self.duration,
        }];
        Ok(())
    }

    /// Cycles the active audition take by `delta` steps (wrapping modulo take count).
    pub fn cycle_active_take(&mut self, delta: isize) -> Result<&str, TakeCompError> {
        let len = self.takes.len();
        if len == 0 {
            return Err(TakeCompError::EmptyTakes);
        }
        let cur = self
            .takes
            .iter()
            .position(|t| t.take_id == self.active_take_id)
            .ok_or_else(|| TakeCompError::UnknownTakeId(self.active_take_id.clone()))?;
        let next_idx = (cur as isize + delta).rem_euclid(len as isize) as usize;
        let next_id = self.takes[next_idx].take_id.clone();
        self.switch_active_take(&next_id)?;
        Ok(self.active_take_id.as_str())
    }

    /// Applies a non-destructive quick-swipe comp selection assigning `take_id`
    /// to exact integer `RationalTime` interval `[range_start, range_end)`.
    pub fn swipe_comp_range(
        &mut self,
        take_id: &str,
        range_start: RationalTime,
        range_end: RationalTime,
    ) -> Result<(), TakeCompError> {
        apply_swipe_range(self, take_id, range_start, range_end)
    }

    /// Computes automatic audio crossfade hints for all internal splice boundaries.
    pub fn compute_crossfade_hints(&self) -> Result<Vec<CrossfadeHint>, TakeCompError> {
        compute_crossfade_hints(self)
    }

    /// Produces a validated, lossless flatten plan with mapped source in-points
    /// and automatic internal splice crossfade hints.
    pub fn flatten_to_plan(&self) -> Result<CompFlattenPlan, TakeCompError> {
        flatten_to_plan(self)
    }

    /// Emits an atomic grouped `TimelineCommand` sequence (`BeginGroup`, optional
    /// `RemoveClip` for `replaced_clip_ids`, `AddClip` per comp segment, `CommitGroup`)
    /// so committing a take comp onto `TimelineEngine` supports 1-click Undo/Redo.
    pub fn commit_comp_to_commands(
        &self,
        replaced_clip_ids: &[String],
    ) -> Result<Vec<TimelineCommand>, TakeCompError> {
        commit_comp_to_commands(self, replaced_clip_ids)
    }
}
