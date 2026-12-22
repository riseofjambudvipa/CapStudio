// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Magnetic Timeline Ripple / Roll / Slip / Slide Trim Engine
// Module:      crates/capstudio-timeline/src/trim_engine.rs
// Purpose:     Public types, invariant validators, and entry point for exact
//              integer RationalTime NLE trim operations (Ripple, Roll, Slip,
//              Slide) with media handle clamping, sync-lock, and audio
//              micro-crossfade hints.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web (WASM)
// Invariants:  Zero floating-point drift across NTSC (24000/1001, 30000/1001,
//              60000/1001) and integer frame rates; no overlapping clips on any
//              track; source_in >= 0 and source_in + duration <= media_duration;
//              total timeline duration strictly preserved for Roll/Slip/Slide.
// Inputs:      Clip slice, `TrimOperation`, and `TrimConfig`.
// Outputs:     `Result<TrimResult, TrimError>` with verified invariants.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

//! Exact rational-time Ripple, Roll, Slip, and Slide trim engine.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use capstudio_api::{ApiError, RationalTime};
use serde::{Deserialize, Serialize};

use crate::trim_ops::{apply_ripple, apply_roll, apply_slide, apply_slip};

/// Maximum permitted audio micro-crossfade duration in milliseconds.
pub const MAX_AUDIO_XFADE_MS: f64 = 250.0;

/// Default audio micro-crossfade duration in milliseconds to prevent edit clicks.
pub const DEFAULT_AUDIO_XFADE_MS: f64 = 5.0;

/// Errors returned by trim engine validation or execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrimError {
    /// A clip identifier was empty or whitespace-only.
    EmptyClipId,
    /// A clip violated fundamental bounds or uniqueness invariants.
    InvalidClip {
        /// Identifier of the invalid clip.
        clip_id: String,
        /// Human-readable reason for rejection.
        reason: String,
    },
    /// Referenced clip was not found in the timeline slice.
    ClipNotFound {
        /// Missing clip identifier.
        clip_id: String,
    },
    /// A Roll or Slide edit lacked a required immediately adjacent neighbor.
    AdjacentClipMissing {
        /// Target clip identifier.
        clip_id: String,
        /// Missing neighbor side (`"left"` or `"right"`).
        side: String,
    },
    /// Two clips on the same track overlap in timeline time.
    OverlapDetected {
        /// Track containing the overlap.
        track_id: String,
        /// Earlier clip identifier.
        left_id: String,
        /// Later clip identifier.
        right_id: String,
    },
    /// Resulting clip duration fell below `min_clip_duration` when clamping is disabled.
    InvalidDuration {
        /// Affected clip identifier.
        clip_id: String,
        /// Human-readable reason.
        reason: String,
    },
    /// Resulting source range exceeded `[0, media_duration]` when clamping is disabled.
    InvalidHandleBounds {
        /// Affected clip identifier.
        clip_id: String,
        /// Human-readable reason.
        reason: String,
    },
    /// Exact rational arithmetic failed (e.g., overflow).
    InvalidRationalTime {
        /// Human-readable reason.
        reason: String,
    },
    /// Configuration parameters failed validation.
    InvalidConfig {
        /// Human-readable reason.
        reason: String,
    },
}

impl fmt::Display for TrimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyClipId => write!(f, "clip_id must not be empty"),
            Self::InvalidClip { clip_id, reason } => write!(f, "invalid clip '{clip_id}': {reason}"),
            Self::ClipNotFound { clip_id } => write!(f, "clip '{clip_id}' not found"),
            Self::AdjacentClipMissing { clip_id, side } => {
                write!(f, "clip '{clip_id}' requires an adjacent {side} neighbor")
            }
            Self::OverlapDetected {
                track_id,
                left_id,
                right_id,
            } => write!(
                f,
                "overlap on track '{track_id}' between '{left_id}' and '{right_id}'"
            ),
            Self::InvalidDuration { clip_id, reason } => {
                write!(f, "invalid duration on clip '{clip_id}': {reason}")
            }
            Self::InvalidHandleBounds { clip_id, reason } => {
                write!(f, "handle bounds exceeded on clip '{clip_id}': {reason}")
            }
            Self::InvalidRationalTime { reason } => write!(f, "invalid rational time: {reason}"),
            Self::InvalidConfig { reason } => write!(f, "invalid trim config: {reason}"),
        }
    }
}

impl std::error::Error for TrimError {}

pub(crate) fn map_time_err(err: ApiError) -> TrimError {
    TrimError::InvalidRationalTime {
        reason: err.to_string(),
    }
}

/// Timeline clip with full source media duration and sync-lock metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrimClip {
    /// Unique clip identifier.
    pub id: String,
    /// Owning track identifier.
    pub track_id: String,
    /// Clip start position on the timeline (`>= 0`).
    pub start: RationalTime,
    /// In-point offset within the underlying source media (`>= 0`).
    pub source_in: RationalTime,
    /// Visible clip duration on the timeline (`> 0`).
    pub duration: RationalTime,
    /// Total length of the underlying source media (`>= source_in + duration`).
    pub media_duration: RationalTime,
    /// Whether this clip carries audio requiring micro-crossfade click suppression.
    pub has_audio: bool,
    /// Whether this clip shifts with multi-track sync-lock during Ripple edits.
    pub sync_locked: bool,
}

impl TrimClip {
    /// Returns the exclusive timeline end (`start + duration`).
    pub fn end(&self) -> Result<RationalTime, TrimError> {
        self.start.checked_add(self.duration).map_err(map_time_err)
    }

    /// Returns the exclusive source out-point (`source_in + duration`).
    pub fn source_out(&self) -> Result<RationalTime, TrimError> {
        self.source_in.checked_add(self.duration).map_err(map_time_err)
    }

    /// Returns available tail handle (`media_duration - source_out`).
    pub fn tail_handle(&self) -> Result<RationalTime, TrimError> {
        let out = self.source_out()?;
        self.media_duration.checked_sub(out).map_err(map_time_err)
    }

    /// Validates all clip invariants fail-closed.
    pub fn validate(&self) -> Result<(), TrimError> {
        if self.id.trim().is_empty() {
            return Err(TrimError::EmptyClipId);
        }
        if self.track_id.trim().is_empty() {
            return Err(TrimError::InvalidClip {
                clip_id: self.id.clone(),
                reason: "track_id must not be empty".into(),
            });
        }
        if self.start.is_negative() || self.source_in.is_negative() || !self.duration.is_positive() {
            return Err(TrimError::InvalidClip {
                clip_id: self.id.clone(),
                reason: "start/source_in must be >= 0 and duration > 0".into(),
            });
        }
        if self.source_out()? > self.media_duration {
            return Err(TrimError::InvalidClip {
                clip_id: self.id.clone(),
                reason: "source_in + duration exceeds media_duration".into(),
            });
        }
        let _ = self.end()?;
        Ok(())
    }
}

/// Which edge of a clip is targeted by a Ripple trim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrimEdge {
    /// Head (left / in-point) edge of the clip.
    In,
    /// Tail (right / out-point) edge of the clip.
    Out,
}

/// Supported NLE trim operations over exact `RationalTime`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TrimOperation {
    /// Magnetic Ripple trim: adjusts one edge and shifts downstream clips.
    Ripple {
        /// Target clip identifier.
        clip_id: String,
        /// Edge being trimmed (`In` or `Out`).
        edge: TrimEdge,
        /// Signed rational trim delta.
        delta: RationalTime,
        /// Whether sync-locked clips on other tracks also shift.
        sync_lock: bool,
    },
    /// Roll trim: moves the shared edit point between two adjacent clips.
    Roll {
        /// Left adjacent clip identifier.
        left_clip_id: String,
        /// Right adjacent clip identifier.
        right_clip_id: String,
        /// Signed shift of the edit boundary (`> 0` extends left, trims right).
        delta: RationalTime,
    },
    /// Slip trim: shifts `source_in` within media handles without moving timeline bounds.
    Slip {
        /// Target clip identifier.
        clip_id: String,
        /// Signed shift applied to `source_in`.
        delta: RationalTime,
    },
    /// Slide trim: moves target clip in timeline time, adjusting adjacent left/right neighbors.
    Slide {
        /// Target clip identifier.
        clip_id: String,
        /// Signed shift applied to target clip's timeline `start`.
        delta: RationalTime,
    },
}

/// Configuration for trim bounds clamping and audio micro-fade hints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrimConfig {
    /// Minimum permitted clip duration (`> 0`).
    pub min_clip_duration: RationalTime,
    /// When `true`, clamps `delta` to media handles and `min_clip_duration`;
    /// when `false`, out-of-bounds deltas fail closed.
    pub clamp_to_handles: bool,
    /// Audio micro-crossfade hint duration in milliseconds (`0.0..=250.0`).
    pub default_audio_xfade_ms: f64,
}

impl Default for TrimConfig {
    fn default() -> Self {
        Self {
            min_clip_duration: RationalTime::new(1, 30).unwrap_or(RationalTime::ZERO),
            clamp_to_handles: true,
            default_audio_xfade_ms: DEFAULT_AUDIO_XFADE_MS,
        }
    }
}

impl TrimConfig {
    /// Validates configuration invariants fail-closed.
    pub fn validate(&self) -> Result<(), TrimError> {
        if !self.min_clip_duration.is_positive() {
            return Err(TrimError::InvalidConfig {
                reason: "min_clip_duration must be strictly positive".into(),
            });
        }
        if !self.default_audio_xfade_ms.is_finite()
            || self.default_audio_xfade_ms < 0.0
            || self.default_audio_xfade_ms > MAX_AUDIO_XFADE_MS
        {
            return Err(TrimError::InvalidConfig {
                reason: format!(
                    "default_audio_xfade_ms must be finite and within 0.0..={MAX_AUDIO_XFADE_MS}"
                ),
            });
        }
        Ok(())
    }
}

/// Audio micro-crossfade metadata hint emitted for modified audio edit points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioMicroFadeHint {
    /// Track containing the edit boundary.
    pub track_id: String,
    /// Exact rational timeline timestamp of the edit boundary.
    pub edit_point: RationalTime,
    /// Recommended micro-crossfade duration in milliseconds.
    pub duration_ms: f64,
    /// Machine-readable reason tag for the hint.
    pub reason: String,
}

/// Verified output of an executed NLE trim operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrimResult {
    /// Updated timeline clips in input order.
    pub clips: Vec<TrimClip>,
    /// Requested signed delta from the `TrimOperation`.
    pub requested_delta: RationalTime,
    /// Actual applied signed delta after any handle/duration clamping.
    pub applied_delta: RationalTime,
    /// Whether `applied_delta != requested_delta` due to clamping.
    pub clamped: bool,
    /// Verified invariant: zero overlapping clips on any track.
    pub no_overlap: bool,
    /// Verified invariant: total timeline duration equals before-duration.
    pub total_duration_preserved: bool,
    /// Verified invariant: all clips satisfy `0 <= source_in` and `source_out <= media_duration`.
    pub source_bounds_ok: bool,
    /// Total timeline duration before the trim.
    pub timeline_duration_before: RationalTime,
    /// Total timeline duration after the trim.
    pub timeline_duration_after: RationalTime,
    /// Identifiers of clips whose timeline `start` shifted.
    pub shifted_clip_ids: Vec<String>,
    /// Recommended audio micro-crossfade duration in ms (`0.0` if no audio affected).
    pub audio_xfade_ms: f64,
    /// Detailed per-boundary audio micro-crossfade hints.
    pub audio_xfade_hints: Vec<AudioMicroFadeHint>,
}

/// Executes a Ripple, Roll, Slip, or Slide trim operation over exact `RationalTime`.
pub fn apply_trim_operation(
    clips: &[TrimClip],
    op: &TrimOperation,
    config: &TrimConfig,
) -> Result<TrimResult, TrimError> {
    config.validate()?;
    validate_timeline(clips)?;

    let duration_before = compute_total_duration(clips)?;
    let mut updated = clips.to_vec();
    let mut shifted_clip_ids = Vec::new();
    let mut audio_hints = Vec::new();

    let (requested_delta, applied_delta) = match op {
        TrimOperation::Ripple {
            clip_id,
            edge,
            delta,
            sync_lock,
        } => apply_ripple(
            &mut updated,
            clip_id,
            *edge,
            *delta,
            *sync_lock,
            config,
            &mut shifted_clip_ids,
            &mut audio_hints,
        )?,
        TrimOperation::Roll {
            left_clip_id,
            right_clip_id,
            delta,
        } => apply_roll(
            &mut updated,
            left_clip_id,
            right_clip_id,
            *delta,
            config,
            &mut shifted_clip_ids,
            &mut audio_hints,
        )?,
        TrimOperation::Slip { clip_id, delta } => {
            apply_slip(&mut updated, clip_id, *delta, config, &mut audio_hints)?
        }
        TrimOperation::Slide { clip_id, delta } => apply_slide(
            &mut updated,
            clip_id,
            *delta,
            config,
            &mut shifted_clip_ids,
            &mut audio_hints,
        )?,
    };

    validate_timeline(&updated)?;
    let duration_after = compute_total_duration(&updated)?;
    let audio_xfade_ms = if audio_hints.is_empty() {
        0.0
    } else {
        config.default_audio_xfade_ms
    };

    Ok(TrimResult {
        clips: updated,
        requested_delta,
        applied_delta,
        clamped: applied_delta != requested_delta,
        no_overlap: true,
        total_duration_preserved: duration_before == duration_after,
        source_bounds_ok: true,
        timeline_duration_before: duration_before,
        timeline_duration_after: duration_after,
        shifted_clip_ids,
        audio_xfade_ms,
        audio_xfade_hints: audio_hints,
    })
}

fn validate_timeline(clips: &[TrimClip]) -> Result<(), TrimError> {
    let mut seen_ids = BTreeSet::new();
    let mut by_track: BTreeMap<&str, Vec<&TrimClip>> = BTreeMap::new();
    for clip in clips {
        clip.validate()?;
        if !seen_ids.insert(clip.id.as_str()) {
            return Err(TrimError::InvalidClip {
                clip_id: clip.id.clone(),
                reason: "duplicate clip_id".into(),
            });
        }
        by_track.entry(clip.track_id.as_str()).or_default().push(clip);
    }
    for (track_id, mut track_clips) in by_track {
        track_clips.sort_by_key(|c| c.start);
        for pair in track_clips.windows(2) {
            if pair[0].end()? > pair[1].start {
                return Err(TrimError::OverlapDetected {
                    track_id: track_id.to_string(),
                    left_id: pair[0].id.clone(),
                    right_id: pair[1].id.clone(),
                });
            }
        }
    }
    Ok(())
}

fn compute_total_duration(clips: &[TrimClip]) -> Result<RationalTime, TrimError> {
    let mut max_end = RationalTime::ZERO;
    for clip in clips {
        let end = clip.end()?;
        if end > max_end {
            max_end = end;
        }
    }
    Ok(max_end)
}
