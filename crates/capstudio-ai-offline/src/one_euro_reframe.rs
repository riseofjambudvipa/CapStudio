// SPDX-License-Identifier: Apache-2.0

//! Milestone 31.3: Jitter-free `OneEuroFilter` (Casiez, Roussel & Vogel, CHI 2012)
//! and 9:16 Smart Auto-Reframe batch planner with shot-boundary snap.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::error::{OfflineAiError, OfflineAiResult};
use crate::vision_onnx::{CropRect, SubjectBoundingBox};

/// Reusable 1-Euro adaptive low-pass filter minimizing jitter at low speed and
/// lag during rapid subject motion.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OneEuroFilter {
    /// Minimum cutoff frequency in Hz (`> 0.0`, default `0.7`).
    pub min_cutoff_hz: f32,
    /// Speed coefficient (`>= 0.0`, default `0.008`).
    pub beta: f32,
    /// Derivative cutoff frequency in Hz (`> 0.0`, default `1.0`).
    pub d_cutoff_hz: f32,
    prev_x: Option<f32>,
    prev_dx: f32,
}

impl OneEuroFilter {
    /// Creates and validates a new `OneEuroFilter`.
    pub fn new(min_cutoff_hz: f32, beta: f32, d_cutoff_hz: f32) -> OfflineAiResult<Self> {
        if !min_cutoff_hz.is_finite()
            || min_cutoff_hz <= 0.0
            || !beta.is_finite()
            || beta < 0.0
            || !d_cutoff_hz.is_finite()
            || d_cutoff_hz <= 0.0
        {
            return Err(OfflineAiError::InvalidArgument(
                "OneEuroFilter requires finite min_cutoff_hz > 0, beta >= 0, d_cutoff_hz > 0"
                    .to_string(),
            ));
        }
        Ok(Self {
            min_cutoff_hz,
            beta,
            d_cutoff_hz,
            prev_x: None,
            prev_dx: 0.0,
        })
    }

    /// Resets filter state to `value` (e.g., on a hard shot boundary).
    pub fn reset(&mut self, value: f32) {
        if value.is_finite() {
            self.prev_x = Some(value);
            self.prev_dx = 0.0;
        }
    }

    /// Filters a new scalar sample `x` arriving after `dt_seconds > 0.0`.
    pub fn filter(&mut self, x: f32, dt_seconds: f32) -> OfflineAiResult<f32> {
        if !x.is_finite() || !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return Err(OfflineAiError::InvalidArgument(
                "OneEuroFilter sample and dt_seconds must be finite with dt_seconds > 0"
                    .to_string(),
            ));
        }
        let Some(prev_x) = self.prev_x else {
            self.prev_x = Some(x);
            self.prev_dx = 0.0;
            return Ok(x);
        };
        let dx = (x - prev_x) / dt_seconds;
        let alpha_d = euro_alpha(self.d_cutoff_hz, dt_seconds);
        let dx_hat = alpha_d * dx + (1.0 - alpha_d) * self.prev_dx;
        let cutoff = self.min_cutoff_hz + self.beta * dx_hat.abs();
        let alpha = euro_alpha(cutoff, dt_seconds);
        let x_hat = alpha * x + (1.0 - alpha) * prev_x;
        self.prev_x = Some(x_hat);
        self.prev_dx = dx_hat;
        Ok(x_hat)
    }
}

#[inline]
fn euro_alpha(cutoff_hz: f32, dt_seconds: f32) -> f32 {
    let tau = 1.0 / (2.0 * PI * cutoff_hz.max(1e-4));
    1.0 / (1.0 + tau / dt_seconds)
}

/// Summary report emitted by [`plan_one_euro_reframe_916`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OneEuroReframeReport {
    /// Strictly in-bounds 9:16 crop rectangles for each input frame.
    pub crops: Vec<CropRect>,
    /// Count of shot-boundary snaps executed.
    pub shot_snaps: usize,
    /// Relative second-difference jitter reduction ratio (`0.0..=1.0`, higher = smoother).
    pub jitter_reduction_ratio: f32,
}

/// Plans jitter-free 9:16 crop rectangles across a sequence of frame detections using
/// [`OneEuroFilter`] with instant shot-boundary snap and strict bounds clamping.
pub fn plan_one_euro_reframe_916(
    frame_width: u32,
    frame_height: u32,
    detections: &[Option<SubjectBoundingBox>],
    shot_cuts: &[bool],
    fps: f32,
    min_cutoff_hz: f32,
    beta: f32,
) -> OfflineAiResult<OneEuroReframeReport> {
    if frame_width < 9
        || frame_height < 16
        || detections.is_empty()
        || !fps.is_finite()
        || fps <= 0.0
    {
        return Err(OfflineAiError::InvalidArgument(
            "invalid frame dimensions, empty detections, or non-positive fps".to_string(),
        ));
    }
    let dt = 1.0 / fps;
    let (crop_w, crop_h) = if u64::from(frame_width) * 16 >= u64::from(frame_height) * 9 {
        ((((u64::from(frame_height) * 9) + 8) / 16) as u32, frame_height)
    } else {
        (frame_width, (((u64::from(frame_width) * 16) + 4) / 9) as u32)
    };
    let max_x = frame_width.saturating_sub(crop_w);
    let max_y = frame_height.saturating_sub(crop_h);

    let mut fx = OneEuroFilter::new(min_cutoff_hz, beta, 1.0)?;
    let mut fy = OneEuroFilter::new(min_cutoff_hz, beta, 1.0)?;
    let mut cur_cx = frame_width as f32 * 0.5;
    let mut cur_cy = frame_height as f32 * 0.5;
    let mut initialized = false;
    let mut shot_snaps = 0usize;
    let mut raw_xs = Vec::with_capacity(detections.len());
    let mut smooth_xs = Vec::with_capacity(detections.len());
    let mut snapped = Vec::with_capacity(detections.len());
    let mut crops = Vec::with_capacity(detections.len());

    for (idx, det) in detections.iter().enumerate() {
        let is_cut = shot_cuts.get(idx).copied().unwrap_or(false);
        let mut did_snap = false;
        if let Some(b) = det
            && b.confidence.is_finite()
            && b.confidence >= 0.25
        {
            let (rx, ry) = b.center();
            if !rx.is_finite() || !ry.is_finite() {
                raw_xs.push(cur_cx);
                snapped.push(false);
                smooth_xs.push(cur_cx);
                let crop_x = ((cur_cx - crop_w as f32 * 0.5).round() as i64).clamp(0, i64::from(max_x)) as u32;
                let crop_y = ((cur_cy - crop_h as f32 * 0.5).round() as i64).clamp(0, i64::from(max_y)) as u32;
                crops.push(CropRect { x: crop_x, y: crop_y, width: crop_w, height: crop_h });
                continue;
            }
            let cx = rx.clamp(0.0, frame_width as f32);
            let cy = ry.clamp(0.0, frame_height as f32);
            raw_xs.push(cx);
            let jump = (cx - cur_cx).abs() / frame_width as f32;
            if !initialized || is_cut || jump >= 0.35 {
                fx.reset(cx);
                fy.reset(cy);
                cur_cx = cx;
                cur_cy = cy;
                did_snap = true;
                if initialized {
                    shot_snaps += 1;
                }
                initialized = true;
            } else {
                cur_cx = fx.filter(cx, dt)?;
                cur_cy = fy.filter(cy, dt)?;
            }
        } else {
            raw_xs.push(cur_cx);
        }
        snapped.push(did_snap);
        smooth_xs.push(cur_cx);
        let x = (cur_cx - crop_w as f32 * 0.5).round().clamp(0.0, max_x as f32) as u32;
        let y = (cur_cy - crop_h as f32 * 0.5).round().clamp(0.0, max_y as f32) as u32;
        crops.push(CropRect {
            x,
            y,
            width: crop_w,
            height: crop_h,
        });
    }

    let jitter = |xs: &[f32]| -> f32 {
        xs.windows(3)
            .enumerate()
            .filter(|(i, _)| !snapped[*i] && !snapped[*i + 1] && !snapped[*i + 2])
            .map(|(_, w)| (w[2] - 2.0 * w[1] + w[0]).abs())
            .sum()
    };
    let raw_j = jitter(&raw_xs);
    let smooth_j = jitter(&smooth_xs);
    let jitter_reduction_ratio = if raw_j > 1e-4 {
        ((raw_j - smooth_j) / raw_j).clamp(0.0, 1.0)
    } else {
        0.0
    };

    Ok(OneEuroReframeReport {
        crops,
        shot_snaps,
        jitter_reduction_ratio,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_euro_auto_reframe_suppresses_jitter_and_snaps_on_shot_cut() {
        let mut dets = Vec::new();
        let mut cuts = Vec::new();
        for i in 0..30 {
            let cut = i == 20;
            cuts.push(cut);
            let base_x = if i < 20 { 520.0 } else { 1420.0 };
            let jitter = if i % 2 == 0 { 16.0 } else { -16.0 };
            dets.push(Some(SubjectBoundingBox {
                x: base_x + jitter - 100.0,
                y: 200.0,
                width: 200.0,
                height: 400.0,
                confidence: 0.92,
            }));
        }
        let report = plan_one_euro_reframe_916(1920, 1080, &dets, &cuts, 30.0, 0.7, 0.005)
            .expect("reframe succeeds");
        assert_eq!(report.crops.len(), 30);
        assert_eq!(report.shot_snaps, 1);
        assert!(report.jitter_reduction_ratio > 0.65);
        for c in &report.crops {
            assert!(c.x + c.width <= 1920);
            assert!(c.y + c.height <= 1080);
            assert_eq!(c.width, 608);
            assert_eq!(c.height, 1080);
        }
    }
}
