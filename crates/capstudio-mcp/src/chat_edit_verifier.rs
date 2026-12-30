// SPDX-License-Identifier: Apache-2.0

//! ChatCut-grade conversational NLE primitives for CapStudio MCP (`M37.2`):
//! - Typed Selection Mode Annotate Reference Chips (`ClipRef`, `FrameRangeRef`,
//!   `TranscriptSpanRef`, `RegionBoxRef`, `PenMaskRef`).
//! - Frame-native Gap-Preserving vs. Same-Track Ripple edit planner + speech cleanup presets.
//! - Fail-closed Two-Pass Structural + Visual/Audio Verification Gate (never passing on
//!   mutation metadata alone).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{McpError, McpResult};

/// Normalized 2D point in `[0.0, 1.0]` frame coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizedPoint {
    /// Horizontal coordinate in `[0.0, 1.0]`.
    pub x: f64,
    /// Vertical coordinate in `[0.0, 1.0]`.
    pub y: f64,
}

/// Structured Selection Mode reference chip attached to a conversational edit prompt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AnnotateChip {
    /// Reference to a specific timeline item instance by ID.
    ClipRef {
        /// Unique timeline item identifier.
        clip_id: String,
        /// Owning track identifier.
        track_id: String,
    },
    /// Reference to an explicit `[start_frame, end_frame)` range.
    FrameRangeRef {
        /// Inclusive start frame index.
        start_frame: u64,
        /// Exclusive end frame index.
        end_frame: u64,
    },
    /// Reference to a transcript word span for text-driven cuts.
    TranscriptSpanRef {
        /// First word index (inclusive).
        start_word_idx: usize,
        /// Last word index (exclusive).
        end_word_idx: usize,
        /// Verbatim snippet text for auditability.
        excerpt: String,
    },
    /// Normalized bounding box annotation on the preview canvas.
    RegionBoxRef {
        /// Left edge in `[0.0, 1.0]`.
        x: f64,
        /// Top edge in `[0.0, 1.0]`.
        y: f64,
        /// Box width in `(0.0, 1.0]`.
        w: f64,
        /// Box height in `(0.0, 1.0]`.
        h: f64,
    },
    /// Freehand pen stroke mask drawn on the preview frame.
    PenMaskRef {
        /// Target frame index for the mask.
        frame_index: u64,
        /// Polyline vertices in normalized `[0.0, 1.0]` space.
        points: Vec<NormalizedPoint>,
    },
}

/// Validates every attached [`AnnotateChip`] before planning an AI edit.
pub fn validate_annotate_chips(chips: &[AnnotateChip]) -> McpResult<()> {
    if chips.is_empty() {
        return Err(McpError::InvalidArgument(
            "at least one annotate reference chip is required".to_owned(),
        ));
    }
    for chip in chips {
        match chip {
            AnnotateChip::ClipRef { clip_id, track_id } => {
                if clip_id.trim().is_empty() || track_id.trim().is_empty() {
                    return Err(McpError::InvalidArgument(
                        "ClipRef requires non-empty clip_id and track_id".to_owned(),
                    ));
                }
            }
            AnnotateChip::FrameRangeRef {
                start_frame,
                end_frame,
            } => {
                if end_frame <= start_frame {
                    return Err(McpError::InvalidArgument(
                        "FrameRangeRef requires end_frame > start_frame".to_owned(),
                    ));
                }
            }
            AnnotateChip::TranscriptSpanRef {
                start_word_idx,
                end_word_idx,
                excerpt,
            } => {
                if end_word_idx <= start_word_idx || excerpt.trim().is_empty() {
                    return Err(McpError::InvalidArgument(
                        "TranscriptSpanRef requires end_word_idx > start_word_idx and excerpt"
                            .to_owned(),
                    ));
                }
            }
            AnnotateChip::RegionBoxRef { x, y, w, h } => {
                let valid = (0.0..=1.0).contains(x)
                    && (0.0..=1.0).contains(y)
                    && *w > 0.0
                    && *h > 0.0
                    && (*x + *w) <= 1.0001
                    && (*y + *h) <= 1.0001;
                if !valid {
                    return Err(McpError::InvalidArgument(
                        "RegionBoxRef coordinates must stay within [0.0, 1.0]".to_owned(),
                    ));
                }
            }
            AnnotateChip::PenMaskRef { points, .. } => {
                if points.len() < 2 {
                    return Err(McpError::InvalidArgument(
                        "PenMaskRef requires at least 2 stroke points".to_owned(),
                    ));
                }
                for pt in points {
                    if !(0.0..=1.0).contains(&pt.x) || !(0.0..=1.0).contains(&pt.y) {
                        return Err(McpError::InvalidArgument(
                            "PenMaskRef points must stay within [0.0, 1.0]".to_owned(),
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

/// Frame-native timeline item instance referencing a shared media asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineItemInstance {
    /// Unique timeline instance identifier.
    pub item_id: String,
    /// Shared asset identifier in the media library.
    pub asset_id: String,
    /// Track identifier this instance sits on.
    pub track_id: String,
    /// Inclusive start frame on the timeline.
    pub start_frame: u64,
    /// Duration in frames (`> 0`).
    pub duration_frames: u64,
}

/// Gap-handling policy for destructive/trim timeline edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapEditMode {
    /// Default ChatCut-safe behavior: removing a clip leaves an explicit gap.
    PreserveGap,
    /// Explicitly requested same-track ripple: shifts later clips on the same track left.
    SameTrackRipple,
}

/// Speech cleanup aggressiveness preset for pause/filler/retake trimming.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechCleanupPreset {
    /// Preserves conversational breathing (`>= 450 ms` pauses trimmed).
    Natural,
    /// Fast short-form pacing (`>= 220 ms` pauses trimmed).
    Tight,
    /// Documentary/podcast pacing (`>= 750 ms` pauses trimmed).
    Relaxed,
}

impl SpeechCleanupPreset {
    /// Minimum pause duration in milliseconds eligible for cleanup.
    pub const fn min_pause_ms(self) -> u64 {
        match self {
            Self::Natural => 450,
            Self::Tight => 220,
            Self::Relaxed => 750,
        }
    }
}

/// Resulting timeline state and checkpoint record after planning a removal edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedTimelineEdit {
    /// Updated timeline item list.
    pub items: Vec<TimelineItemInstance>,
    /// Explicit gap left behind (`Some((start, end))`) when `PreserveGap` is active.
    pub created_gap_frames: Option<(u64, u64)>,
    /// Number of downstream clips shifted left under `SameTrackRipple`.
    pub rippled_item_count: usize,
    /// Deterministic RFC 6902 summary JSON for dry-run inspection.
    pub patch_summary: Value,
}

/// Plans a frame-native clip deletion honoring `PreserveGap` by default and only rippling
/// downstream items on the same track when [`GapEditMode::SameTrackRipple`] is explicit.
pub fn plan_clip_removal_edit(
    items: &[TimelineItemInstance],
    target_item_id: &str,
    mode: GapEditMode,
) -> McpResult<PlannedTimelineEdit> {
    let target = items
        .iter()
        .find(|i| i.item_id == target_item_id)
        .ok_or_else(|| McpError::InvalidArgument(format!("unknown clip `{target_item_id}`")))?;
    let gap_start = target.start_frame;
    let gap_end = target.start_frame.saturating_add(target.duration_frames);
    let delta = target.duration_frames;
    let target_track = target.track_id.as_str();

    let mut next_items = Vec::with_capacity(items.len().saturating_sub(1));
    let mut rippled = 0_usize;
    for item in items {
        if item.item_id == target_item_id {
            continue;
        }
        let mut cloned = item.clone();
        if mode == GapEditMode::SameTrackRipple
            && cloned.track_id == target_track
            && cloned.start_frame >= gap_end
        {
            cloned.start_frame = cloned.start_frame.saturating_sub(delta);
            rippled += 1;
        }
        next_items.push(cloned);
    }

    let created_gap_frames = match mode {
        GapEditMode::PreserveGap => Some((gap_start, gap_end)),
        GapEditMode::SameTrackRipple => None,
    };

    let patch_summary = json!({
        "op": "remove_clip",
        "target_item_id": target_item_id,
        "mode": mode,
        "created_gap_frames": created_gap_frames,
        "rippled_item_count": rippled
    });

    Ok(PlannedTimelineEdit {
        items: next_items,
        created_gap_frames,
        rippled_item_count: rippled,
        patch_summary,
    })
}

/// Pass 1: Structural state proof obtained from `read_project` / `inspect_item`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuralProof {
    /// Expected post-edit timeline item count.
    pub expected_item_count: usize,
    /// Observed post-edit timeline item count.
    pub observed_item_count: usize,
    /// Monotonic project revision observed after mutation.
    pub project_revision: u64,
    /// Whether `inspect_item` confirmed target state invariants.
    pub invariants_matched: bool,
}

/// Pass 2: Visual & audio proof obtained from `render.preview_frame` / audio waveform inspection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualAudioProof {
    /// Frame indices visually rendered and inspected.
    pub inspected_frames: Vec<u64>,
    /// Mean frame luma across inspected preview frames (`0..=255`).
    pub preview_mean_luma: f64,
    /// Audio peak in dBFS across the edited range.
    pub audio_peak_dbfs: f64,
    /// Explicit visual check confirming no unintended black frame or overlay overlap.
    pub visual_artifacts_clear: bool,
}

/// Final verdict from the fail-closed Two-Pass Structural + Visual Verification Gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwoPassVerificationReport {
    /// `true` ONLY when BOTH Pass 1 (Structural) AND Pass 2 (Visual/Audio) pass.
    pub verified: bool,
    /// Whether Pass 1 structural verification succeeded.
    pub structural_ok: bool,
    /// Whether Pass 2 visual/audio verification succeeded.
    pub visual_audio_ok: bool,
    /// Concrete failure reasons if `verified == false`.
    pub failure_reasons: Vec<String>,
}

/// Enforces the ChatCut Two-Pass Verification Gate: agents may NEVER declare an edit
/// complete from structural mutation metadata alone; visual/audio proof is mandatory.
pub fn verify_chat_edit_two_pass(
    structural: Option<&StructuralProof>,
    visual_audio: Option<&VisualAudioProof>,
) -> TwoPassVerificationReport {
    let mut failure_reasons = Vec::new();

    let structural_ok = match structural {
        None => {
            failure_reasons.push("missing Pass 1 structural proof (read_project/inspect_item)".to_owned());
            false
        }
        Some(s) => {
            let mut ok = true;
            if s.observed_item_count != s.expected_item_count {
                failure_reasons.push(format!(
                    "item count mismatch: expected {}, observed {}",
                    s.expected_item_count, s.observed_item_count
                ));
                ok = false;
            }
            if !s.invariants_matched {
                failure_reasons.push("structural invariants did not match".to_owned());
                ok = false;
            }
            ok
        }
    };

    let visual_audio_ok = match visual_audio {
        None => {
            failure_reasons.push(
                "missing Pass 2 visual/audio proof (preview_timeline/render.preview_frame required)"
                    .to_owned(),
            );
            false
        }
        Some(v) => {
            let mut ok = true;
            if v.inspected_frames.is_empty() {
                failure_reasons.push("Pass 2 inspected_frames must be non-empty".to_owned());
                ok = false;
            }
            if !v.visual_artifacts_clear {
                failure_reasons.push("Pass 2 reported visual artifact or overlap".to_owned());
                ok = false;
            }
            if !v.preview_mean_luma.is_finite() || !(0.0..=255.0).contains(&v.preview_mean_luma) {
                failure_reasons.push("Pass 2 preview_mean_luma must be finite in 0..=255".to_owned());
                ok = false;
            }
            if !v.audio_peak_dbfs.is_finite() || v.audio_peak_dbfs > -0.1 {
                failure_reasons.push(format!(
                    "Pass 2 audio clipping or non-finite peak detected ({:.2} dBFS)",
                    v.audio_peak_dbfs
                ));
                ok = false;
            }
            ok
        }
    };

    TwoPassVerificationReport {
        verified: structural_ok && visual_audio_ok,
        structural_ok,
        visual_audio_ok,
        failure_reasons,
    }
}
