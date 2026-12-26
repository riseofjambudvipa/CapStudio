// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.3 — Multi-Aspect Batch Repurpose Factory (`16:9` -> `9:16` / `1:1` / `4:5`).
//!
//! Clones a master horizontal sequence into platform-ready vertical/square/portrait
//! deliveries by combining M32.4 WIS-DP viral highlight selection, jitter-suppressed
//! subject crop tracking with shot-cut snapping, and cross-platform safe-zone clamping.

use serde::{Deserialize, Serialize};

use crate::error::{AutopilotError, AutopilotResult};
use crate::viral_highlights::{
    HighlightSpanInput, ScoredHighlightClip, ViralHighlightRequest, select_viral_highlights,
};

/// Supported target aspect ratios for batch repurposing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepurposeAspect {
    /// 9:16 vertical short-form (`1080x1920`, Reels / Shorts / TikTok).
    Vertical9x16,
    /// 1:1 square feed (`1080x1080`).
    Square1x1,
    /// 4:5 portrait feed (`1080x1350`, Instagram / LinkedIn).
    Portrait4x5,
    /// 16:9 widescreen master (`1920x1080`, YouTube).
    Landscape16x9,
}

impl RepurposeAspect {
    /// Target output pixel dimensions `(width, height)`.
    pub fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Vertical9x16 => (1080, 1920),
            Self::Square1x1 => (1080, 1080),
            Self::Portrait4x5 => (1080, 1350),
            Self::Landscape16x9 => (1920, 1080),
        }
    }

    /// Safe-zone rectangle `(x_min, y_min, x_max, y_max)` in normalized `[0, 1]` coordinates.
    pub fn safe_zone(self) -> [f32; 4] {
        match self {
            Self::Vertical9x16 => [0.111, 0.150, 0.722, 0.650],
            Self::Square1x1 => [0.060, 0.080, 0.940, 0.880],
            Self::Portrait4x5 => [0.070, 0.100, 0.900, 0.820],
            Self::Landscape16x9 => [0.050, 0.050, 0.950, 0.920],
        }
    }
}

/// Per-frame subject tracking observation on the master canvas.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SubjectTrackSample {
    /// Timestamp in milliseconds.
    pub time_ms: u64,
    /// Normalized subject X center in `[0.0, 1.0]`.
    pub subject_x: f32,
    /// Normalized subject Y center in `[0.0, 1.0]`.
    pub subject_y: f32,
    /// True if a hard shot cut occurs at this frame (triggers instant snap).
    pub is_shot_cut: bool,
}

/// Smoothed crop window in normalized master-frame coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RepurposeCropKeyframe {
    /// Timestamp in milliseconds.
    pub time_ms: u64,
    /// Left edge `x` in `[0.0, 1.0 - width]`.
    pub x: f32,
    /// Top edge `y` in `[0.0, 1.0 - height]`.
    pub y: f32,
    /// Normalized crop width in `(0.0, 1.0]`.
    pub width: f32,
    /// Normalized crop height in `(0.0, 1.0]`.
    pub height: f32,
}

/// Single aspect-ratio delivery plan produced by the batch factory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepurposeDeliveryPlan {
    /// Target aspect ratio.
    pub aspect: RepurposeAspect,
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
    /// Normalized safe-zone rectangle `[x_min, y_min, x_max, y_max]`.
    pub safe_zone: [f32; 4],
    /// Selected non-overlapping highlight clips from M32.4 WIS-DP.
    pub selected_clips: Vec<ScoredHighlightClip>,
    /// Smoothed subject-reframe crop keyframes.
    pub crop_keyframes: Vec<RepurposeCropKeyframe>,
    /// Total duration of selected clips in milliseconds.
    pub total_duration_ms: u64,
}

/// Request for multi-aspect batch repurposing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchRepurposeRequest {
    /// Master video width (`> 0`).
    pub source_width: u32,
    /// Master video height (`> 0`).
    pub source_height: u32,
    /// Target aspects to generate (non-empty).
    pub target_aspects: Vec<RepurposeAspect>,
    /// Candidate highlight spans for WIS-DP extraction.
    pub highlight_spans: Vec<HighlightSpanInput>,
    /// Subject tracking observations across the master timeline.
    pub subject_track: Vec<SubjectTrackSample>,
    /// Maximum highlight clips per delivery (`1..=16`).
    pub max_clips: usize,
    /// Cooldown between highlight clips in milliseconds.
    pub cooldown_ms: u64,
    /// Smoothing factor `alpha` in `(0.0, 1.0]` (smaller = smoother; shot cuts snap `1.0`).
    pub smoothing_alpha: f32,
}

/// Output bundle of all requested aspect-ratio delivery plans.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchRepurposeReport {
    /// Source dimensions `(width, height)`.
    pub source_width: u32,
    /// Source height.
    pub source_height: u32,
    /// Generated per-aspect delivery plans.
    pub deliveries: Vec<RepurposeDeliveryPlan>,
}

/// Runs the Multi-Aspect Batch Repurpose Factory deterministically.
pub fn plan_batch_repurpose(req: &BatchRepurposeRequest) -> AutopilotResult<BatchRepurposeReport> {
    if req.source_width == 0 || req.source_height == 0 {
        return Err(AutopilotError::InvalidJobSpec { reason:             "source dimensions must be > 0" });
    }
    if req.target_aspects.is_empty() {
        return Err(AutopilotError::InvalidJobSpec { reason:             "target_aspects must be non-empty" });
    }
    if !req.smoothing_alpha.is_finite()
        || req.smoothing_alpha <= 0.0
        || req.smoothing_alpha > 1.0
    {
        return Err(AutopilotError::InvalidJobSpec { reason:             "smoothing_alpha must be in (0.0, 1.0]" });
    }
    if req.subject_track.is_empty() {
        return Err(AutopilotError::InvalidJobSpec { reason:             "subject_track must be non-empty" });
    }
    for s in &req.subject_track {
        if !s.subject_x.is_finite()
            || !s.subject_y.is_finite()
            || !(0.0..=1.0).contains(&s.subject_x)
            || !(0.0..=1.0).contains(&s.subject_y)
        {
            return Err(AutopilotError::InvalidJobSpec { reason:                 "subject_track coordinates must be finite in [0.0, 1.0]" });
        }
    }

    let hl_plan = select_viral_highlights(&ViralHighlightRequest {
        candidates: req.highlight_spans.clone(),
        max_clips: req.max_clips.clamp(1, 16),
        min_cooldown_ms: req.cooldown_ms,
        target_clip_duration_ms: 30_000,
        min_clip_duration_ms: 10_000,
        max_clip_duration_ms: 90_000,
    })?;

    let src_ratio = req.source_width as f32 / req.source_height as f32;
    let mut deliveries = Vec::with_capacity(req.target_aspects.len());

    for &aspect in &req.target_aspects {
        let (tw, th) = aspect.dimensions();
        let target_ratio = tw as f32 / th as f32;
        let (crop_w, crop_h) = if target_ratio < src_ratio {
            ((target_ratio / src_ratio).clamp(0.05, 1.0), 1.0_f32)
        } else {
            (1.0_f32, (src_ratio / target_ratio).clamp(0.05, 1.0))
        };

        let mut smoothed_x = req.subject_track[0].subject_x;
        let mut smoothed_y = req.subject_track[0].subject_y;
        let mut keyframes = Vec::with_capacity(req.subject_track.len());

        for (idx, sample) in req.subject_track.iter().enumerate() {
            if idx == 0 || sample.is_shot_cut {
                smoothed_x = sample.subject_x;
                smoothed_y = sample.subject_y;
            } else {
                // Velocity-adaptive OneEuro-style smoothing: faster movement raises alpha.
                let delta = (sample.subject_x - smoothed_x)
                    .abs()
                    .max((sample.subject_y - smoothed_y).abs());
                let adaptive_alpha = (req.smoothing_alpha + delta * 1.5).clamp(0.05, 1.0);
                smoothed_x += adaptive_alpha * (sample.subject_x - smoothed_x);
                smoothed_y += adaptive_alpha * (sample.subject_y - smoothed_y);
            }
            let x = (smoothed_x - crop_w * 0.5).clamp(0.0, 1.0 - crop_w);
            let y = (smoothed_y - crop_h * 0.5).clamp(0.0, 1.0 - crop_h);
            keyframes.push(RepurposeCropKeyframe {
                time_ms: sample.time_ms,
                x,
                y,
                width: crop_w,
                height: crop_h,
            });
        }

        let total_duration_ms = hl_plan
            .selected_clips
            .iter()
            .map(|c| c.end_ms.saturating_sub(c.start_ms))
            .sum();

        deliveries.push(RepurposeDeliveryPlan {
            aspect,
            width: tw,
            height: th,
            safe_zone: aspect.safe_zone(),
            selected_clips: hl_plan.selected_clips.clone(),
            crop_keyframes: keyframes,
            total_duration_ms,
        });
    }

    Ok(BatchRepurposeReport {
        source_width: req.source_width,
        source_height: req.source_height,
        deliveries,
    })
}
