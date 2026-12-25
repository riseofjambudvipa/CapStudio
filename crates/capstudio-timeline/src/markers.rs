// SPDX-License-Identifier: Apache-2.0

//! Ripple-linked multi-track markers, spanned regions, and YouTube/podcast
//! chapter data model using exact rational timestamps (`RationalTime`).

use std::collections::BTreeMap;

use capstudio_api::{ApiError, ApiResult, RationalTime};
use serde::{Deserialize, Serialize};

/// Maximum number of markers permitted in a single [`MarkerTrack`].
pub const MAX_MARKERS: usize = 4_096;
/// Minimum required spacing in whole seconds between consecutive YouTube chapters.
pub const MIN_CHAPTER_SPACING_SECS: i64 = 10;
/// Minimum number of chapters required for valid YouTube chapter indexing.
pub const MIN_YOUTUBE_CHAPTERS: usize = 3;
/// Maximum UTF-8 byte length permitted for a marker's `label` or `note` field.
pub const MAX_MARKER_TEXT_BYTES: usize = 1_024;

/// Eight canonical marker colors aligned with NLE/EDL locator conventions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MarkerColor {
    /// Red locator (alerts, errors, urgent notes).
    Red,
    /// Orange locator (secondary callouts).
    Orange,
    /// Yellow locator (default editorial marker).
    #[default]
    Yellow,
    /// Green locator (approved, good take, resolved cue).
    Green,
    /// Cyan locator (audio/SFX cues).
    Cyan,
    /// Blue locator (chapter markers, structural beats).
    Blue,
    /// Purple locator (VFX/motion-graphics notes).
    Purple,
    /// White locator (general/neutral notes).
    White,
}

impl MarkerColor {
    /// Returns the uppercase EDL locator color token.
    #[must_use]
    pub const fn edl_name(self) -> &'static str {
        match self {
            Self::Red => "RED",
            Self::Orange => "ORANGE",
            Self::Yellow => "YELLOW",
            Self::Green => "GREEN",
            Self::Cyan => "CYAN",
            Self::Blue => "BLUE",
            Self::Purple => "PURPLE",
            Self::White => "WHITE",
        }
    }
}

/// Functional category of a timeline marker.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MarkerCategory {
    /// Editorial or client review comment.
    #[default]
    Review,
    /// YouTube/podcast chapter boundary.
    Chapter,
    /// VFX, compositing, or motion-graphics note.
    VfxNote,
    /// Audio mixing, foley, or music cue.
    AudioCue,
    /// General action item / follow-up task.
    Todo,
}

/// Workflow resolution status of a timeline marker.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MarkerStatus {
    /// Open / unresolved marker.
    #[default]
    Open,
    /// Completed / resolved marker.
    Resolved,
}

/// A point marker or spanned region anchored to an exact [`RationalTime`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineMarker {
    /// Unique stable identifier for the marker.
    pub id: String,
    /// Exact rational timeline start position (`>= 0`).
    pub position: RationalTime,
    /// Optional positive duration; `None` denotes a point marker, `Some(d)` a spanned region.
    pub duration: Option<RationalTime>,
    /// Short display title (UTF-8, `<= MAX_MARKER_TEXT_BYTES` bytes).
    pub label: String,
    /// Extended annotation or review comment (UTF-8, `<= MAX_MARKER_TEXT_BYTES` bytes).
    pub note: String,
    /// Display and EDL export color.
    pub color: MarkerColor,
    /// Functional category (`Chapter` feeds YouTube/podcast export).
    pub category: MarkerCategory,
    /// Open/resolved workflow status.
    pub status: MarkerStatus,
    /// Optional linked track identifier for track-scoped ripple workflows.
    #[serde(default)]
    pub linked_track_id: Option<String>,
    /// Optional linked clip identifier.
    #[serde(default)]
    pub linked_clip_id: Option<String>,
}

impl TimelineMarker {
    /// Validates marker identifier, bounds, text length limits, and duration invariants.
    pub fn validate(&self) -> ApiResult<()> {
        if self.id.trim().is_empty() {
            return Err(ApiError::InvariantViolation(
                "marker id must not be empty".into(),
            ));
        }
        if self.position.is_negative() {
            return Err(ApiError::InvalidTime(
                "marker position must be non-negative".into(),
            ));
        }
        if let Some(dur) = self.duration {
            if !dur.is_positive() {
                return Err(ApiError::InvalidTime(
                    "spanned marker duration must be strictly positive".into(),
                ));
            }
            let _ = self.position.checked_add(dur)?;
        }
        if self.label.len() > MAX_MARKER_TEXT_BYTES {
            return Err(ApiError::InvariantViolation(format!(
                "marker label length {} exceeds MAX_MARKER_TEXT_BYTES ({MAX_MARKER_TEXT_BYTES})",
                self.label.len()
            )));
        }
        if self.note.len() > MAX_MARKER_TEXT_BYTES {
            return Err(ApiError::InvariantViolation(format!(
                "marker note length {} exceeds MAX_MARKER_TEXT_BYTES ({MAX_MARKER_TEXT_BYTES})",
                self.note.len()
            )));
        }
        Ok(())
    }

    /// Returns the exclusive end time `position + duration` for a spanned region,
    /// or `Ok(None)` for a point marker.
    pub fn end(&self) -> ApiResult<Option<RationalTime>> {
        match self.duration {
            Some(dur) => Ok(Some(self.position.checked_add(dur)?)),
            None => Ok(None),
        }
    }
}

/// Ordered collection of timeline markers backed by a deterministic `BTreeMap`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkerTrack {
    #[serde(default)]
    markers: BTreeMap<String, TimelineMarker>,
}

impl MarkerTrack {
    /// Creates an empty marker track.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a validated marker, rejecting duplicates and enforcing [`MAX_MARKERS`].
    pub fn add(&mut self, marker: TimelineMarker) -> ApiResult<()> {
        marker.validate()?;
        if self.markers.len() >= MAX_MARKERS {
            return Err(ApiError::InvariantViolation(format!(
                "marker count exceeds MAX_MARKERS ({MAX_MARKERS})"
            )));
        }
        if self.markers.contains_key(&marker.id) {
            return Err(ApiError::InvariantViolation(format!(
                "marker '{}' already exists",
                marker.id
            )));
        }
        self.markers.insert(marker.id.clone(), marker);
        Ok(())
    }

    /// Replaces an existing marker by `marker.id` after full validation.
    pub fn update(&mut self, marker: TimelineMarker) -> ApiResult<()> {
        marker.validate()?;
        if !self.markers.contains_key(&marker.id) {
            return Err(ApiError::NotFound(format!("marker '{}'", marker.id)));
        }
        self.markers.insert(marker.id.clone(), marker);
        Ok(())
    }

    /// Removes and returns the marker with `id`, or `Err(ApiError::NotFound)`.
    pub fn remove(&mut self, id: &str) -> ApiResult<TimelineMarker> {
        self.markers
            .remove(id)
            .ok_or_else(|| ApiError::NotFound(format!("marker '{id}'")))
    }

    /// Returns a reference to the marker with `id`, if present.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&TimelineMarker> {
        self.markers.get(id)
    }

    /// Returns the total number of markers in the track.
    #[must_use]
    pub fn len(&self) -> usize {
        self.markers.len()
    }

    /// Returns `true` when the track contains no markers.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.markers.is_empty()
    }

    /// Returns all markers sorted deterministically by `(position, id)`.
    #[must_use]
    pub fn list_sorted(&self) -> Vec<&TimelineMarker> {
        let mut items: Vec<&TimelineMarker> = self.markers.values().collect();
        items.sort_by(|a, b| a.position.cmp(&b.position).then_with(|| a.id.cmp(&b.id)));
        items
    }

    /// Clears all markers from the track.
    pub fn clear(&mut self) {
        self.markers.clear();
    }

    /// Provides mutable access to the underlying map for crate-internal ripple edits.
    pub(crate) fn markers_mut(&mut self) -> &mut BTreeMap<String, TimelineMarker> {
        &mut self.markers
    }
}

/// Summary report returned by `marker_ops::apply_ripple_edit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RippleShiftReport {
    /// Count of markers/regions strictly shifted in start position.
    pub shifted_count: usize,
    /// Count of spanned regions shortened by a ripple delete overlap.
    pub shortened_count: usize,
    /// Count of spanned regions extended by a ripple insert straddling the edit point.
    pub extended_count: usize,
    /// Sorted list of marker IDs removed because they fell inside a deleted range.
    pub removed_ids: Vec<String>,
    /// Count of markers unaffected by the edit.
    pub unchanged_count: usize,
    /// Exact edit start position passed to the ripple operation.
    pub edit_start: RationalTime,
    /// Exact rational delta (`> 0` insert, `< 0` delete, `0` no-op).
    pub delta: RationalTime,
}
