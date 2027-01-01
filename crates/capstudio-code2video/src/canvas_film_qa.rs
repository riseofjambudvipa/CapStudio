// SPDX-License-Identifier: Apache-2.0

//! Clean-room Canvas Short-Film QA, 4-Axis Segmented Camera Motion Classifier,
//! Pause-Based Narration Alignment (`samay`), and Resumable Partial Frame-Range
//! Chunk Planner (`M37.3`).

use serde::{Deserialize, Serialize};

use crate::error::{Code2VideoError, Code2VideoResult};

/// Axis-aligned bounding box in pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CanvasBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl CanvasBox {
    /// Returns `true` when `self` and `other` have strictly positive overlap area.
    pub fn intersects(&self, other: &Self) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

/// Timed text element sampled during the `0.1s` text-region collision audit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimedTextRegion {
    pub id: String,
    pub start_sec: f64,
    pub end_sec: f64,
    pub bounds: CanvasBox,
}

/// Collision or out-of-bounds finding emitted by [`audit_text_region_collisions`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextCollisionFinding {
    pub sample_sec: f64,
    pub primary_id: String,
    pub secondary_id: Option<String>,
    pub reason: String,
}

/// Audits a `canvas-short-film` timeline every `0.1s` for text-to-text overlap and
/// safe-region overflow.
/// Maximum timeline duration accepted by `audit_text_region_collisions` (4 hours).
pub const MAX_AUDIT_DURATION_SEC: f64 = 14_400.0;

/// Maximum resumable frame chunks accepted by `plan_resumable_frame_chunks`.
pub const MAX_RESUMABLE_FRAME_CHUNKS: usize = 100_000;
/// Maximum timed text regions audited in a single pass.
pub const MAX_AUDIT_TEXT_REGIONS: usize = 256;
/// Maximum collision findings accumulated before stopping early.
pub const MAX_AUDIT_COLLISION_FINDINGS: usize = 10_000;

pub fn audit_text_region_collisions(
    duration_sec: f64,
    safe_region: CanvasBox,
    regions: &[TimedTextRegion],
) -> Code2VideoResult<Vec<TextCollisionFinding>> {
    if duration_sec <= 0.0 || !duration_sec.is_finite() || duration_sec > MAX_AUDIT_DURATION_SEC {
        return Err(Code2VideoError::InvalidTiming {
            reason: "duration_sec must be positive, finite, and within MAX_AUDIT_DURATION_SEC",
        });
    }
    if regions.len() > MAX_AUDIT_TEXT_REGIONS {
        return Err(Code2VideoError::InvalidTiming {
            reason: "regions count exceeds MAX_AUDIT_TEXT_REGIONS",
        });
    }
    let steps = (duration_sec * 10.0).ceil() as usize;
    let mut findings = Vec::new();

    for step in 0..=steps {
        let t = ((step as f64) * 0.1).min(duration_sec);
        let active: Vec<&TimedTextRegion> = regions
            .iter()
            .filter(|r| t >= r.start_sec && t < r.end_sec)
            .collect();

        for r in &active {
            let out_of_safe = r.bounds.x < safe_region.x
                || r.bounds.y < safe_region.y
                || (r.bounds.x + r.bounds.width) > (safe_region.x + safe_region.width)
                || (r.bounds.y + r.bounds.height) > (safe_region.y + safe_region.height);
            if out_of_safe {
                findings.push(TextCollisionFinding {
                    sample_sec: (t * 10.0).round() / 10.0,
                    primary_id: r.id.clone(),
                    secondary_id: None,
                    reason: "text region exceeds safe bounds".to_owned(),
                });
            }
        }

        for i in 0..active.len() {
            for j in (i + 1)..active.len() {
                if findings.len() >= MAX_AUDIT_COLLISION_FINDINGS {
                    return Ok(findings);
                }
                if active[i].bounds.intersects(&active[j].bounds) {
                    findings.push(TextCollisionFinding {
                        sample_sec: (t * 10.0).round() / 10.0,
                        primary_id: active[i].id.clone(),
                        secondary_id: Some(active[j].id.clone()),
                        reason: "overlapping text regions".to_owned(),
                    });
                }
            }
        }
        if findings.len() >= MAX_AUDIT_COLLISION_FINDINGS {
            return Ok(findings);
        }
    }

    Ok(findings)
}

/// Loop-seam continuity verification report comparing `frame[0]` and `frame[N-1]` state vectors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoopSeamReport {
    pub seamless: bool,
    pub max_channel_delta: f64,
    pub tolerance: f64,
}

/// Verifies loop-seam continuity between the first and last rendered frame feature vectors
/// (`canvas-short-film` pure seeded `drawFrame(n)` loop gate).
pub fn verify_loop_seam_continuity(
    first_frame_state: &[f64],
    last_frame_state: &[f64],
    tolerance: f64,
) -> Code2VideoResult<LoopSeamReport> {
    if first_frame_state.is_empty() || first_frame_state.len() != last_frame_state.len() {
        return Err(Code2VideoError::InvalidTiming {
            reason: "first and last frame state vectors must be non-empty and equal length"
                ,
        });
    }
    let tol = tolerance.abs();
    let max_delta = first_frame_state
        .iter()
        .zip(last_frame_state.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    Ok(LoopSeamReport {
        seamless: max_delta <= tol,
        max_channel_delta: max_delta,
        tolerance: tol,
    })
}

/// Single `0.1s` camera motion sample across 4 axes (`x`, `y`, `zoom`, `roll_deg`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraAxisSample {
    pub x_shift: f64,
    pub y_shift: f64,
    pub zoom_delta: f64,
    pub roll_deg: f64,
    /// Optical-flow / feature-match confidence in `[0.0, 1.0]`.
    pub confidence: f64,
}

/// Classified dominant camera movement with explicit `CannotTell` abstention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraMotionVerdict {
    Static,
    PanLeft,
    PanRight,
    TiltUp,
    TiltDown,
    ZoomIn,
    ZoomOut,
    RollClockwise,
    RollCounterClockwise,
    Compound,
    CannotTell,
}

/// Classifies 4-axis segmented camera motion using `rea-video` calibrated per-axis thresholds
/// (`x: 0.02`, `y: 0.02`, `zoom: 0.01`, `roll: 2.0 deg`) and abstains with
/// [`CameraMotionVerdict::CannotTell`] when mean tracking confidence `< 0.50`.
pub fn classify_camera_motion(samples: &[CameraAxisSample]) -> CameraMotionVerdict {
    if samples.is_empty() {
        return CameraMotionVerdict::CannotTell;
    }
    let n = samples.len() as f64;
    let mean_conf = samples.iter().map(|s| s.confidence).sum::<f64>() / n;
    if mean_conf < 0.50 || !mean_conf.is_finite() {
        return CameraMotionVerdict::CannotTell;
    }

    let sum_x: f64 = samples.iter().map(|s| s.x_shift).sum();
    let sum_y: f64 = samples.iter().map(|s| s.y_shift).sum();
    let sum_z: f64 = samples.iter().map(|s| s.zoom_delta).sum();
    let sum_r: f64 = samples.iter().map(|s| s.roll_deg).sum();

    let mut active = Vec::new();
    if sum_x.abs() >= 0.02 {
        active.push(if sum_x > 0.0 {
            CameraMotionVerdict::PanRight
        } else {
            CameraMotionVerdict::PanLeft
        });
    }
    if sum_y.abs() >= 0.02 {
        active.push(if sum_y > 0.0 {
            CameraMotionVerdict::TiltDown
        } else {
            CameraMotionVerdict::TiltUp
        });
    }
    if sum_z.abs() >= 0.01 {
        active.push(if sum_z > 0.0 {
            CameraMotionVerdict::ZoomIn
        } else {
            CameraMotionVerdict::ZoomOut
        });
    }
    if sum_r.abs() >= 2.0 {
        active.push(if sum_r > 0.0 {
            CameraMotionVerdict::RollClockwise
        } else {
            CameraMotionVerdict::RollCounterClockwise
        });
    }

    match active.len() {
        0 => CameraMotionVerdict::Static,
        1 => active[0],
        _ => CameraMotionVerdict::Compound,
    }
}

/// Detected speech segment `(start_ms, end_ms)` bounded by silence pauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechPauseSegment {
    pub start_ms: u64,
    pub end_ms: u64,
}

/// Aligned narration line entry (`samay` pause-alignment pattern).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlignedLineTiming {
    pub line_index: usize,
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

/// Aligns narration lines to pause-delimited audio segments without requiring LLM audio hearing.
/// When segment count differs from line count, distributes lines proportionally across total speech.
pub fn align_lines_to_pauses(
    lines: &[String],
    segments: &[SpeechPauseSegment],
) -> Code2VideoResult<Vec<AlignedLineTiming>> {
    if lines.is_empty() || segments.is_empty() {
        return Err(Code2VideoError::InvalidTiming {
            reason: "pause alignment requires non-empty lines and speech segments",
        });
    }
    for seg in segments {
        if seg.end_ms <= seg.start_ms {
            return Err(Code2VideoError::InvalidTiming {
                reason: "speech segment must have end_ms > start_ms",
            });
        }
    }

    if lines.len() == segments.len() {
        return Ok(lines
            .iter()
            .zip(segments.iter())
            .enumerate()
            .map(|(idx, (text, seg))| AlignedLineTiming {
                line_index: idx,
                text: text.clone(),
                start_ms: seg.start_ms,
                end_ms: seg.end_ms,
            })
            .collect());
    }

    let span_start = segments.first().map_or(0, |s| s.start_ms);
    let span_end = segments.last().map_or(0, |s| s.end_ms);
    let total_ms = span_end.saturating_sub(span_start).max(1);
    let total_chars: usize = lines
        .iter()
        .map(|l| l.chars().count().max(1))
        .sum::<usize>()
        .max(1);

    let mut out = Vec::with_capacity(lines.len());
    let mut cursor = span_start;
    for (idx, line) in lines.iter().enumerate() {
        let weight = line.chars().count().max(1);
        let end_ms = if idx + 1 == lines.len() {
            span_end
        } else {
            let dur = ((total_ms as u128 * weight as u128) / total_chars as u128) as u64;
            cursor.saturating_add(dur.max(1)).min(span_end)
        };
        out.push(AlignedLineTiming {
            line_index: idx,
            text: line.clone(),
            start_ms: cursor,
            end_ms: end_ms.max(cursor.saturating_add(1)),
        });
        cursor = end_ms;
    }
    Ok(out)
}

/// Resumable partial frame-range chunk (`--frames A-B` + skip-done chunking).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumableFrameChunk {
    pub chunk_index: usize,
    pub start_frame: u64,
    pub end_frame: u64,
    pub skipped_already_done: bool,
}

/// Plans resumable frame-range chunks for `[range_start, range_end)` skipping any chunk
/// index already present in `completed_chunks`.
pub fn plan_resumable_frame_chunks(
    range_start: u64,
    range_end: u64,
    chunk_size: u64,
    completed_chunks: &[usize],
) -> Code2VideoResult<Vec<ResumableFrameChunk>> {
    if range_end <= range_start || chunk_size == 0 {
        return Err(Code2VideoError::InvalidTiming {
            reason: "invalid frame range or zero chunk_size",
        });
    }
    let total_chunks = (range_end - range_start).div_ceil(chunk_size);
    if total_chunks > MAX_RESUMABLE_FRAME_CHUNKS as u64 {
        return Err(Code2VideoError::InvalidTiming {
            reason: "frame chunk count exceeds MAX_RESUMABLE_FRAME_CHUNKS",
        });
    }
    let completed_set: std::collections::HashSet<usize> =
        completed_chunks.iter().copied().collect();
    let mut chunks = Vec::with_capacity(total_chunks as usize);
    let mut cursor = range_start;
    let mut idx = 0_usize;
    while cursor < range_end {
        let next = cursor.saturating_add(chunk_size).min(range_end);
        chunks.push(ResumableFrameChunk {
            chunk_index: idx,
            start_frame: cursor,
            end_frame: next,
            skipped_already_done: completed_set.contains(&idx),
        });
        cursor = next;
        idx += 1;
    }
    Ok(chunks)
}
