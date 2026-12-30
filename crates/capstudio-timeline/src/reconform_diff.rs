// SPDX-License-Identifier: Apache-2.0

//! M24.4 — Myers `O((N+M)D)` Picture-Lock Timeline Reconform Diff Engine.
//!
//! Computes deterministic minimal shortest-edit-script diffs between an old and
//! new picture-lock timeline, classifies turnover deltas (`Unchanged`, `Insert`,
//! `Delete`, `TrimIn`, `TrimOut`, `Move`, `SpeedChange`), enforces bounded
//! `max_edit_distance` and `max_events` fail-closed guards, and proves exact
//! integer frame conservation (`old_duration + net_frame_delta == new_duration`).

use std::fmt;

use serde::{Deserialize, Serialize};

/// Default maximum Myers edit distance `D` before failing closed.
pub const DEFAULT_MAX_EDIT_DISTANCE: usize = 512;
/// Default maximum emitted reconform events before failing closed.
pub const DEFAULT_MAX_EVENTS: usize = 4_096;

/// Error returned by picture-lock reconform diffing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReconformError {
    /// A clip violated non-empty ID, frame ordering, or finite positive speed invariants.
    InvalidClip {
        /// Identifier of the offending clip.
        clip_id: String,
        /// Human-readable validation reason.
        reason: String,
    },
    /// Configuration parameters were zero or invalid.
    InvalidConfig {
        /// Human-readable reason.
        reason: String,
    },
    /// Myers edit distance exceeded the configured bounded `D` limit.
    EditDistanceLimitExceeded {
        /// Configured maximum `D`.
        limit: usize,
    },
    /// Emitted event count exceeded `max_events`.
    MaxEventsExceeded {
        /// Number of events produced.
        events: usize,
        /// Configured maximum event count.
        limit: usize,
    },
    /// Integer frame duration arithmetic overflowed `i64`.
    FrameArithmeticOverflow {
        /// Context where overflow occurred.
        reason: String,
    },
}

impl fmt::Display for ReconformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidClip { clip_id, reason } => {
                write!(f, "invalid reconform clip '{clip_id}': {reason}")
            }
            Self::InvalidConfig { reason } => write!(f, "invalid reconform config: {reason}"),
            Self::EditDistanceLimitExceeded { limit } => {
                write!(f, "Myers edit distance exceeded bounded limit {limit}")
            }
            Self::MaxEventsExceeded { events, limit } => {
                write!(f, "reconform event count {events} exceeded limit {limit}")
            }
            Self::FrameArithmeticOverflow { reason } => {
                write!(f, "integer frame arithmetic overflow: {reason}")
            }
        }
    }
}

impl std::error::Error for ReconformError {}

/// Canonical integer-frame clip record for picture-lock reconform diffing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReconformClip {
    /// Unique clip identifier within its timeline snapshot.
    pub clip_id: String,
    /// Media asset / reel source identifier.
    pub source_id: String,
    /// Track identifier (e.g., `"V1"`, `"A1"`).
    pub track: String,
    /// Source media in-point in integer frames (`>= 0`).
    pub src_in: i64,
    /// Source media out-point in integer frames (`> src_in`).
    pub src_out: i64,
    /// Timeline start frame (`>= 0`).
    pub timeline_in: i64,
    /// Timeline end frame (`> timeline_in`).
    pub timeline_out: i64,
    /// Playback speed ratio (`1.0` = normal speed, finite `> 0.0`).
    pub speed_ratio: f64,
}

impl ReconformClip {
    /// Returns the exact integer timeline duration (`timeline_out - timeline_in`).
    pub fn timeline_duration(&self) -> Result<i64, ReconformError> {
        self.timeline_out
            .checked_sub(self.timeline_in)
            .ok_or_else(|| ReconformError::FrameArithmeticOverflow {
                reason: format!("clip '{}' timeline duration overflow", self.clip_id),
            })
    }

    /// Computes the canonical exact-equality fingerprint for Myers matching.
    #[must_use]
    pub fn fingerprint(&self) -> ClipFingerprint {
        ClipFingerprint {
            source_id: self.source_id.clone(),
            track: self.track.clone(),
            src_in: self.src_in,
            src_out: self.src_out,
            timeline_in: self.timeline_in,
            timeline_out: self.timeline_out,
            speed_milli: (self.speed_ratio * 1_000.0).round() as i64,
        }
    }
}

/// Exact-equality canonical clip fingerprint used by Myers `O((N+M)D)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ClipFingerprint {
    /// Source media identifier.
    pub source_id: String,
    /// Track identifier.
    pub track: String,
    /// Source in frame.
    pub src_in: i64,
    /// Source out frame.
    pub src_out: i64,
    /// Timeline in frame.
    pub timeline_in: i64,
    /// Timeline out frame.
    pub timeline_out: i64,
    /// Quantized speed ratio (`round(speed_ratio * 1000)`).
    pub speed_milli: i64,
}

/// Semantic picture-lock turnover delta classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReconformDeltaKind {
    /// Identical clip placement, source span, track, and speed.
    Unchanged,
    /// New clip inserted in the new cut.
    Insert,
    /// Clip removed from the old cut.
    Delete,
    /// Clip head (`src_in`) trimmed while `src_out` stayed constant.
    TrimIn,
    /// Clip tail (`src_out`) trimmed while `src_in` stayed constant.
    TrimOut,
    /// Same source span moved in timeline position or track.
    Move,
    /// Same source clip with modified playback speed ratio.
    SpeedChange,
}

/// Single deterministic reconform event in the turnover report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReconformEvent {
    /// Deterministic 0-based event index.
    pub index: usize,
    /// Classified turnover operation kind.
    pub kind: ReconformDeltaKind,
    /// Canonical index in the old timeline, when applicable.
    pub old_index: Option<usize>,
    /// Canonical index in the new timeline, when applicable.
    pub new_index: Option<usize>,
    /// Clip state in the old cut, when applicable.
    pub old_clip: Option<ReconformClip>,
    /// Clip state in the new cut, when applicable.
    pub new_clip: Option<ReconformClip>,
    /// Exact integer timeline duration delta (`new_dur - old_dur`).
    pub frame_delta: i64,
}

/// Configuration for bounded Myers reconform diffing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconformConfig {
    /// Maximum allowed Myers edit distance `D` before failing closed.
    pub max_edit_distance: usize,
    /// Maximum allowed output events before failing closed.
    pub max_events: usize,
    /// Whether to include `Unchanged` events in the returned event list.
    pub include_unchanged: bool,
}

impl Default for ReconformConfig {
    fn default() -> Self {
        Self {
            max_edit_distance: DEFAULT_MAX_EDIT_DISTANCE,
            max_events: DEFAULT_MAX_EVENTS,
            include_unchanged: true,
        }
    }
}

/// Complete picture-lock reconform diff report with exact frame conservation proof.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReconformReport {
    /// Exact minimal Myers edit distance `D` (`raw_deletes + raw_inserts`).
    pub myers_distance: usize,
    /// Exact sum of integer clip timeline durations in the old cut.
    pub old_duration: i64,
    /// Exact sum of integer clip timeline durations in the new cut.
    pub new_duration: i64,
    /// Exact sum of `event.frame_delta` across all reconform events.
    pub net_frame_delta: i64,
    /// Always `true` when `old_duration + net_frame_delta == new_duration`.
    pub frame_conservation_ok: bool,
    /// Deterministically ordered turnover events.
    pub events: Vec<ReconformEvent>,
}

use crate::reconform_myers::{RawOp, myers_ses, sum_clip_durations, validate_and_canonicalize};

fn classify_pair(old_c: &ReconformClip, new_c: &ReconformClip) -> Option<ReconformDeltaKind> {
    if old_c.source_id != new_c.source_id {
        return None;
    }
    let old_speed = (old_c.speed_ratio * 1_000.0).round() as i64;
    let new_speed = (new_c.speed_ratio * 1_000.0).round() as i64;
    if old_speed != new_speed {
        return Some(ReconformDeltaKind::SpeedChange);
    }
    if old_c.src_in != new_c.src_in && old_c.src_out == new_c.src_out {
        return Some(ReconformDeltaKind::TrimIn);
    }
    if old_c.src_in == new_c.src_in && old_c.src_out != new_c.src_out {
        return Some(ReconformDeltaKind::TrimOut);
    }
    if old_c.src_in == new_c.src_in
        && old_c.src_out == new_c.src_out
        && (old_c.track != new_c.track || old_c.timeline_in != new_c.timeline_in)
    {
        return Some(ReconformDeltaKind::Move);
    }
    None
}

/// Computes a deterministic bounded Myers `O((N+M)D)` picture-lock reconform diff.
pub fn compute_reconform_diff(
    old_clips: &[ReconformClip],
    new_clips: &[ReconformClip],
    config: &ReconformConfig,
) -> Result<ReconformReport, ReconformError> {
    if config.max_events == 0 {
        return Err(ReconformError::InvalidConfig {
            reason: "max_events must be > 0".to_string(),
        });
    }
    if config.max_edit_distance > crate::reconform_myers::MAX_RECONFORM_EDIT_DISTANCE {
        return Err(ReconformError::InvalidConfig {
            reason: format!(
                "max_edit_distance {} exceeds safety ceiling {}",
                config.max_edit_distance,
                crate::reconform_myers::MAX_RECONFORM_EDIT_DISTANCE
            ),
        });
    }
    let old_sorted = validate_and_canonicalize(old_clips)?;
    let new_sorted = validate_and_canonicalize(new_clips)?;
    let old_duration = sum_clip_durations(&old_sorted, "old timeline")?;
    let new_duration = sum_clip_durations(&new_sorted, "new timeline")?;

    let old_fp: Vec<ClipFingerprint> = old_sorted.iter().map(ReconformClip::fingerprint).collect();
    let new_fp: Vec<ClipFingerprint> = new_sorted.iter().map(ReconformClip::fingerprint).collect();
    let (myers_distance, raw_ops) = myers_ses(&old_fp, &new_fp, config.max_edit_distance)?;

    let mut events = Vec::new();
    let mut deletes = Vec::new();
    let mut inserts = Vec::new();

    for op in raw_ops {
        match op {
            RawOp::Equal(oi, ni) => {
                if config.include_unchanged {
                    events.push(ReconformEvent {
                        index: 0,
                        kind: ReconformDeltaKind::Unchanged,
                        old_index: Some(oi),
                        new_index: Some(ni),
                        old_clip: Some(old_sorted[oi].clone()),
                        new_clip: Some(new_sorted[ni].clone()),
                        frame_delta: 0,
                    });
                }
            }
            RawOp::Delete(oi) => deletes.push(oi),
            RawOp::Insert(ni) => inserts.push(ni),
        }
    }

    let mut insert_used = vec![false; inserts.len()];
    for oi in deletes {
        let old_c = &old_sorted[oi];
        let mut best: Option<(usize, u8, i64, usize, ReconformDeltaKind)> = None;
        for (pos, &ni) in inserts.iter().enumerate() {
            if insert_used[pos] {
                continue;
            }
            let new_c = &new_sorted[ni];
            let Some(kind) = classify_pair(old_c, new_c) else {
                continue;
            };
            let track_penalty = u8::from(old_c.track != new_c.track);
            let dist = (old_c.timeline_in - new_c.timeline_in).abs();
            let candidate = (pos, track_penalty, dist, ni, kind);
            let is_better = match best {
                None => true,
                Some((_, bp, bd, bni, _)) => (track_penalty, dist, ni) < (bp, bd, bni),
            };
            if is_better {
                best = Some(candidate);
            }
        }
        if let Some((pos, _, _, ni, kind)) = best {
            insert_used[pos] = true;
            let new_c = &new_sorted[ni];
            let delta = new_c
                .timeline_duration()?
                .checked_sub(old_c.timeline_duration()?)
                .ok_or_else(|| ReconformError::FrameArithmeticOverflow {
                    reason: "paired event frame_delta overflow".to_string(),
                })?;
            events.push(ReconformEvent {
                index: 0,
                kind,
                old_index: Some(oi),
                new_index: Some(ni),
                old_clip: Some(old_c.clone()),
                new_clip: Some(new_c.clone()),
                frame_delta: delta,
            });
        } else {
            let neg_dur = old_c.timeline_duration()?.checked_neg().ok_or_else(|| {
                ReconformError::FrameArithmeticOverflow {
                    reason: "delete event frame_delta negation overflow".to_string(),
                }
            })?;
            events.push(ReconformEvent {
                index: 0,
                kind: ReconformDeltaKind::Delete,
                old_index: Some(oi),
                new_index: None,
                old_clip: Some(old_c.clone()),
                new_clip: None,
                frame_delta: neg_dur,
            });
        }
    }

    for (pos, &ni) in inserts.iter().enumerate() {
        if !insert_used[pos] {
            let new_c = &new_sorted[ni];
            events.push(ReconformEvent {
                index: 0,
                kind: ReconformDeltaKind::Insert,
                old_index: None,
                new_index: Some(ni),
                old_clip: None,
                new_clip: Some(new_c.clone()),
                frame_delta: new_c.timeline_duration()?,
            });
        }
    }

    if events.len() > config.max_events {
        return Err(ReconformError::MaxEventsExceeded {
            events: events.len(),
            limit: config.max_events,
        });
    }

    events.sort_by_key(|e| {
        let anchor = e
            .new_clip
            .as_ref()
            .or(e.old_clip.as_ref())
            .map_or(i64::MAX, |c| c.timeline_in);
        (
            anchor,
            e.kind,
            e.old_index.unwrap_or(usize::MAX),
            e.new_index.unwrap_or(usize::MAX),
        )
    });

    let mut net_frame_delta = 0_i64;
    for (idx, event) in events.iter_mut().enumerate() {
        event.index = idx;
        net_frame_delta = net_frame_delta
            .checked_add(event.frame_delta)
            .ok_or_else(|| ReconformError::FrameArithmeticOverflow {
                reason: "net_frame_delta sum overflow".to_string(),
            })?;
    }

    let frame_conservation_ok = old_duration.checked_add(net_frame_delta) == Some(new_duration);

    Ok(ReconformReport {
        myers_distance,
        old_duration,
        new_duration,
        net_frame_delta,
        frame_conservation_ok,
        events,
    })
}
