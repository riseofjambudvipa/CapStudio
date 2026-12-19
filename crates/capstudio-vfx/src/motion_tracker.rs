// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust 2D point and 2-point planar similarity motion tracker.
//!
//! Uses zero-mean normalized cross-correlation (NCC) on grayscale luma patches with
//! parabolic sub-pixel peak refinement, occlusion gating, and EMA smoothing so captions,
//! stickers, and callouts can attach reliably to moving and zooming objects without
//! external computer-vision dependencies.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

/// Configuration parameters for NCC patch tracking.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrackerConfig {
    /// Half-size of the square template patch in pixels (`patch_size = 2 * r + 1`).
    pub patch_radius_px: u32,
    /// Half-size of the search window around the predicted position in pixels.
    pub search_radius_px: u32,
    /// Minimum NCC confidence threshold in `[0.0, 1.0]` before marking a frame occluded.
    pub min_confidence: f32,
    /// EMA smoothing factor in `(0.0, 1.0]` (`1.0` = no smoothing lag).
    pub smoothing_alpha: f32,
}

impl Default for TrackerConfig {
    fn default() -> Self {
        Self {
            patch_radius_px: 8,
            search_radius_px: 20,
            min_confidence: 0.55,
            smoothing_alpha: 1.0,
        }
    }
}

impl TrackerConfig {
    /// Validates patch radius, search radius, confidence threshold, and EMA smoothing factor.
    pub fn validate(&self) -> VfxResult<()> {
        if self.patch_radius_px == 0 || self.patch_radius_px > 32 {
            return Err(VfxError::InvalidConfig { reason: "patch_radius_px must be in 1..=32" });
        }
        if self.search_radius_px < self.patch_radius_px || self.search_radius_px > 64 {
            return Err(VfxError::InvalidConfig {
                reason: "search_radius_px must be in patch_radius_px..=64",
            });
        }
        if !self.min_confidence.is_finite() || !(0.0..=1.0).contains(&self.min_confidence) {
            return Err(VfxError::InvalidConfig {
                reason: "min_confidence must be finite and in [0.0, 1.0]",
            });
        }
        if !self.smoothing_alpha.is_finite()
            || self.smoothing_alpha <= 0.0
            || self.smoothing_alpha > 1.0
        {
            return Err(VfxError::InvalidConfig {
                reason: "smoothing_alpha must be finite and in (0.0, 1.0]",
            });
        }
        Ok(())
    }
}

/// 2D floating-point pixel coordinate in frame space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrackPoint2D {
    pub x: f32,
    pub y: f32,
}

/// Per-frame tracked position and planar similarity transform relative to frame 0.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrackedFrameTransform {
    pub frame_index: u64,
    pub position: TrackPoint2D,
    pub delta_x: f32,
    pub delta_y: f32,
    pub scale: f32,
    pub rotation_rad: f32,
    pub confidence: f32,
    pub occluded: bool,
}

/// Output summary of a single-point or 2-point similarity motion track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotionTrackResult {
    pub anchor: TrackPoint2D,
    pub frames: Vec<TrackedFrameTransform>,
    pub occluded_count: usize,
    pub mean_confidence: f32,
}

/// Tracks a single 2D luma patch across sequential grayscale frames using NCC.
///
/// Each element of `frames` must be a row-major 8-bit luma plane of length `width * height`.
/// Matches with confidence below `config.min_confidence` are gated as `occluded = true`
/// and hold the last valid position to prevent runaway drift.
pub fn track_single_point_luma(
    frames: &[&[u8]],
    width: u32,
    height: u32,
    anchor: TrackPoint2D,
    config: TrackerConfig,
) -> VfxResult<MotionTrackResult> {
    config.validate()?;
    validate_frames(frames, width, height)?;
    validate_point_in_bounds(anchor, width, height)?;

    let (w, h) = (width as usize, height as usize);
    let (r, sr) = (config.patch_radius_px as i32, config.search_radius_px as i32);
    let template = extract_patch(frames[0], w, h, anchor.x.round() as i32, anchor.y.round() as i32, r);
    let template_stats = ZeroMeanPatch::from_samples(&template);
    let frame0_conf = if template_stats.energy > 1e-6 { 1.0 } else { 0.0 };

    let mut out = Vec::with_capacity(frames.len());
    out.push(TrackedFrameTransform {
        frame_index: 0,
        position: anchor,
        delta_x: 0.0,
        delta_y: 0.0,
        scale: 1.0,
        rotation_rad: 0.0,
        confidence: frame0_conf,
        occluded: false,
    });

    let mut last_valid_pos = anchor;
    let mut smoothed_pos = anchor;
    let mut occluded_count = 0_usize;
    let mut confidence_sum = f64::from(frame0_conf);

    let grid_dim = (2 * sr + 1) as usize;
    let mut score_grid = vec![f64::NEG_INFINITY; grid_dim * grid_dim];
    let mut candidate_buf = vec![0.0_f64; template.len()];
    let require_interior = w > (2 * r as usize) && h > (2 * r as usize);

    for (frame_idx, frame) in frames.iter().enumerate().skip(1) {
        if template_stats.energy <= 1e-6 {
            occluded_count += 1;
            out.push(held_frame(frame_idx as u64, smoothed_pos, anchor, 0.0));
            continue;
        }

        let (center_x, center_y) = (last_valid_pos.x.round() as i32, last_valid_pos.y.round() as i32);
        score_grid.fill(f64::NEG_INFINITY);
        let (mut best_score, mut best_gx, mut best_gy) = (f64::NEG_INFINITY, sr as usize, sr as usize);
        let (mut best_cx, mut best_cy) = (center_x, center_y);

        for dy in -sr..=sr {
            let cy = center_y + dy;
            if cy < 0 || cy >= h as i32 || (require_interior && (cy - r < 0 || cy + r >= h as i32)) {
                continue;
            }
            let gy = (dy + sr) as usize;
            for dx in -sr..=sr {
                let cx = center_x + dx;
                if cx < 0 || cx >= w as i32 || (require_interior && (cx - r < 0 || cx + r >= w as i32)) {
                    continue;
                }
                let gx = (dx + sr) as usize;
                fill_patch(frame, w, h, cx, cy, r, &mut candidate_buf);
                let score = compute_ncc(&template_stats, &candidate_buf);
                score_grid[gy * grid_dim + gx] = score;
                if score > best_score {
                    best_score = score;
                    best_gx = gx;
                    best_gy = gy;
                    best_cx = cx;
                    best_cy = cy;
                }
            }
        }

        let confidence = if best_score.is_finite() { best_score.clamp(0.0, 1.0) as f32 } else { 0.0 };
        confidence_sum += f64::from(confidence);

        if confidence < config.min_confidence {
            occluded_count += 1;
            out.push(held_frame(frame_idx as u64, smoothed_pos, anchor, confidence));
            continue;
        }

        let sub_x = if best_gx > 0 && best_gx + 1 < grid_dim {
            let base = best_gy * grid_dim + best_gx;
            parabolic_peak_offset(score_grid[base - 1], score_grid[base], score_grid[base + 1])
        } else {
            0.0
        };
        let sub_y = if best_gy > 0 && best_gy + 1 < grid_dim {
            let base = best_gy * grid_dim + best_gx;
            parabolic_peak_offset(
                score_grid[base - grid_dim],
                score_grid[base],
                score_grid[base + grid_dim],
            )
        } else {
            0.0
        };

        let raw_pos = TrackPoint2D {
            x: (f64::from(best_cx) + sub_x) as f32,
            y: (f64::from(best_cy) + sub_y) as f32,
        };
        let alpha = config.smoothing_alpha;
        smoothed_pos = TrackPoint2D {
            x: alpha * raw_pos.x + (1.0 - alpha) * smoothed_pos.x,
            y: alpha * raw_pos.y + (1.0 - alpha) * smoothed_pos.y,
        };
        last_valid_pos = raw_pos;

        out.push(TrackedFrameTransform {
            frame_index: frame_idx as u64,
            position: smoothed_pos,
            delta_x: smoothed_pos.x - anchor.x,
            delta_y: smoothed_pos.y - anchor.y,
            scale: 1.0,
            rotation_rad: 0.0,
            confidence,
            occluded: false,
        });
    }

    Ok(MotionTrackResult {
        anchor,
        frames: out,
        occluded_count,
        mean_confidence: (confidence_sum / frames.len() as f64) as f32,
    })
}

/// Tracks two fiducial luma patches and recovers planar similarity
/// `(delta_x, delta_y, scale, rotation_rad)` relative to the frame 0 anchor pair.
pub fn track_two_point_similarity_luma(
    frames: &[&[u8]],
    width: u32,
    height: u32,
    anchor_a: TrackPoint2D,
    anchor_b: TrackPoint2D,
    config: TrackerConfig,
) -> VfxResult<MotionTrackResult> {
    config.validate()?;
    validate_frames(frames, width, height)?;
    validate_point_in_bounds(anchor_a, width, height)?;
    validate_point_in_bounds(anchor_b, width, height)?;

    let ref_dx = f64::from(anchor_b.x) - f64::from(anchor_a.x);
    let ref_dy = f64::from(anchor_b.y) - f64::from(anchor_a.y);
    let ref_dist = ref_dx.hypot(ref_dy);
    if !ref_dist.is_finite() || ref_dist < 1e-3 {
        return Err(VfxError::InvalidMotionTrack {
            reason: "two-point tracker anchors must be distinct",
        });
    }
    let ref_angle = ref_dy.atan2(ref_dx);

    let track_a = track_single_point_luma(frames, width, height, anchor_a, config)?;
    let track_b = track_single_point_luma(frames, width, height, anchor_b, config)?;
    let anchor_mid = TrackPoint2D {
        x: (anchor_a.x + anchor_b.x) * 0.5,
        y: (anchor_a.y + anchor_b.y) * 0.5,
    };

    let mut out = Vec::with_capacity(frames.len());
    let mut occluded_count = 0_usize;
    let mut confidence_sum = 0.0_f64;
    let mut last_valid = TrackedFrameTransform {
        frame_index: 0,
        position: anchor_mid,
        delta_x: 0.0,
        delta_y: 0.0,
        scale: 1.0,
        rotation_rad: 0.0,
        confidence: track_a.frames[0].confidence.min(track_b.frames[0].confidence),
        occluded: false,
    };

    for i in 0..frames.len() {
        let (fa, fb) = (&track_a.frames[i], &track_b.frames[i]);
        let confidence = fa.confidence.min(fb.confidence);
        confidence_sum += f64::from(confidence);

        if fa.occluded || fb.occluded {
            occluded_count += 1;
            out.push(TrackedFrameTransform {
                frame_index: i as u64,
                confidence,
                occluded: true,
                ..last_valid
            });
            continue;
        }

        let mid = TrackPoint2D {
            x: (fa.position.x + fb.position.x) * 0.5,
            y: (fa.position.y + fb.position.y) * 0.5,
        };
        let cur_dx = f64::from(fb.position.x) - f64::from(fa.position.x);
        let cur_dy = f64::from(fb.position.y) - f64::from(fa.position.y);
        let cur_dist = cur_dx.hypot(cur_dy);
        let scale = if cur_dist > 1e-4 { (cur_dist / ref_dist) as f32 } else { last_valid.scale };
        let tf = TrackedFrameTransform {
            frame_index: i as u64,
            position: mid,
            delta_x: mid.x - anchor_mid.x,
            delta_y: mid.y - anchor_mid.y,
            scale,
            rotation_rad: wrap_angle_pi(cur_dy.atan2(cur_dx) - ref_angle) as f32,
            confidence,
            occluded: false,
        };
        last_valid = tf;
        out.push(tf);
    }

    Ok(MotionTrackResult {
        anchor: anchor_mid,
        frames: out,
        occluded_count,
        mean_confidence: (confidence_sum / frames.len() as f64) as f32,
    })
}

fn held_frame(frame_index: u64, pos: TrackPoint2D, anchor: TrackPoint2D, confidence: f32) -> TrackedFrameTransform {
    TrackedFrameTransform {
        frame_index,
        position: pos,
        delta_x: pos.x - anchor.x,
        delta_y: pos.y - anchor.y,
        scale: 1.0,
        rotation_rad: 0.0,
        confidence,
        occluded: true,
    }
}

struct ZeroMeanPatch {
    values: Vec<f64>,
    energy: f64,
}

impl ZeroMeanPatch {
    fn from_samples(samples: &[f64]) -> Self {
        let mean = samples.iter().sum::<f64>() / samples.len() as f64;
        let mut values = Vec::with_capacity(samples.len());
        let mut energy = 0.0_f64;
        for &s in samples {
            let v = s - mean;
            energy += v * v;
            values.push(v);
        }
        Self { values, energy }
    }
}

fn validate_frames(frames: &[&[u8]], width: u32, height: u32) -> VfxResult<()> {
    if width == 0 || height == 0 {
        return Err(VfxError::InvalidConfig { reason: "frame dimensions must be strictly positive" });
    }
    if frames.len() < 2 {
        return Err(VfxError::InvalidMotionTrack {
            reason: "at least 2 frames are required for motion tracking",
        });
    }
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .ok_or(VfxError::InvalidConfig { reason: "frame dimensions overflow buffer size" })?;
    if frames.iter().any(|f| f.len() != expected_len) {
        return Err(VfxError::InvalidMotionTrack {
            reason: "frame buffer length does not match width * height",
        });
    }
    Ok(())
}

fn validate_point_in_bounds(pt: TrackPoint2D, width: u32, height: u32) -> VfxResult<()> {
    if !pt.x.is_finite() || !pt.y.is_finite() {
        return Err(VfxError::InvalidMotionTrack {
            reason: "track anchor coordinates must be finite",
        });
    }
    if pt.x < 0.0 || pt.y < 0.0 || pt.x >= width as f32 || pt.y >= height as f32 {
        return Err(VfxError::InvalidMotionTrack {
            reason: "track anchor lies outside frame bounds",
        });
    }
    Ok(())
}

fn extract_patch(frame: &[u8], width: usize, height: usize, cx: i32, cy: i32, r: i32) -> Vec<f64> {
    let side = (2 * r + 1) as usize;
    let mut buf = vec![0.0_f64; side * side];
    fill_patch(frame, width, height, cx, cy, r, &mut buf);
    buf
}

fn fill_patch(frame: &[u8], width: usize, height: usize, cx: i32, cy: i32, r: i32, out: &mut [f64]) {
    let (max_x, max_y) = ((width - 1) as i32, (height - 1) as i32);
    let mut idx = 0;
    for dy in -r..=r {
        let row = (cy + dy).clamp(0, max_y) as usize * width;
        for dx in -r..=r {
            out[idx] = f64::from(frame[row + (cx + dx).clamp(0, max_x) as usize]);
            idx += 1;
        }
    }
}

fn compute_ncc(template: &ZeroMeanPatch, candidate: &[f64]) -> f64 {
    let mean = candidate.iter().sum::<f64>() / candidate.len() as f64;
    let (mut cov, mut cand_energy) = (0.0_f64, 0.0_f64);
    for (&t, &c) in template.values.iter().zip(candidate.iter()) {
        let dc = c - mean;
        cov += t * dc;
        cand_energy += dc * dc;
    }
    let denom = (template.energy * cand_energy).sqrt();
    if denom <= 1e-6 { 0.0 } else { cov / denom }
}

fn parabolic_peak_offset(left: f64, center: f64, right: f64) -> f64 {
    if !left.is_finite() || !center.is_finite() || !right.is_finite() {
        return 0.0;
    }
    let denom = left - 2.0 * center + right;
    if denom >= -1e-9 { 0.0 } else { ((left - right) / (2.0 * denom)).clamp(-0.5, 0.5) }
}

fn wrap_angle_pi(angle: f64) -> f64 {
    (angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
}
