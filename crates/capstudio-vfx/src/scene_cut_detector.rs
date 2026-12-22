// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust smart scene-cut and shot-boundary detector.
//!
//! Combines normalized luma histogram chi-square distance, 3x3 Sobel binary
//! Edge-Change Ratio (ECR), 1-to-N frame camera flash suppression, and a
//! refractory `min_shot_frames` window on RGBA8 frame buffers.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};

const SOBEL_EDGE_THRESHOLD: f32 = 80.0;
const HIST_EPS: f32 = 1e-6;

/// Classification of a detected shot-boundary candidate event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SceneCutKind {
    /// Abrupt cut between visually distinct shots.
    HardCut,
    /// Brief bright/dark spike (e.g. camera flash) that returned to the prior shot.
    FlashIgnored,
    /// Sustained gradual transition (e.g. cross-dissolve or fade).
    GradualTransition,
}

/// Configuration parameters for `detect_scene_cuts_luma_rgba8`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SceneCutConfig {
    /// Number of bins used for normalized luma histograms (default `64`).
    pub histogram_bins: usize,
    /// Chi-square histogram distance threshold for hard cuts (default `0.45`).
    pub chi_square_threshold: f32,
    /// Binary Sobel Edge-Change Ratio threshold for hard cuts (default `0.35`).
    pub edge_change_threshold: f32,
    /// Minimum number of frames between accepted non-ignored cuts (default `12`).
    pub min_shot_frames: u32,
    /// Lookahead window in frames for suppressing brief camera flashes (default `2`).
    pub flash_suppress_window: u32,
}

impl Default for SceneCutConfig {
    fn default() -> Self {
        Self {
            histogram_bins: 64,
            chi_square_threshold: 0.45,
            edge_change_threshold: 0.35,
            min_shot_frames: 12,
            flash_suppress_window: 2,
        }
    }
}

impl SceneCutConfig {
    /// Validates all thresholds and window parameters, failing closed on NaN/Inf or out-of-range values.
    pub fn validate(&self) -> VfxResult<()> {
        if !(4..=256).contains(&self.histogram_bins) {
            return Err(VfxError::InvalidConfig {
                reason: "histogram_bins must be in 4..=256",
            });
        }
        if !self.chi_square_threshold.is_finite()
            || self.chi_square_threshold <= 0.0
            || self.chi_square_threshold > 2.0
        {
            return Err(VfxError::InvalidConfig {
                reason: "chi_square_threshold must be finite and in (0.0, 2.0]",
            });
        }
        if !self.edge_change_threshold.is_finite()
            || self.edge_change_threshold <= 0.0
            || self.edge_change_threshold > 1.0
        {
            return Err(VfxError::InvalidConfig {
                reason: "edge_change_threshold must be finite and in (0.0, 1.0]",
            });
        }
        if self.min_shot_frames == 0 {
            return Err(VfxError::InvalidConfig {
                reason: "min_shot_frames must be at least 1",
            });
        }
        if self.flash_suppress_window > 10 {
            return Err(VfxError::InvalidConfig {
                reason: "flash_suppress_window must be in 0..=10",
            });
        }
        Ok(())
    }
}

/// Detected scene-cut, flash, or gradual-transition event at a specific frame index.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SceneCutEvent {
    /// Zero-based index of the frame where the transition occurs.
    pub frame_index: u32,
    /// Symmetric normalized histogram chi-square distance vs the previous frame.
    pub chi_square_score: f32,
    /// Binary Sobel Edge-Change Ratio vs the previous frame in `[0.0, 1.0]`.
    pub edge_change_ratio: f32,
    /// Combined confidence score in `[0.0, 1.0]`.
    pub confidence: f32,
    /// Event classification.
    pub kind: SceneCutKind,
}

/// Detects hard cuts, suppressed camera flashes, and gradual transitions across RGBA8 frames.
///
/// Each frame must be tightly packed row-major RGBA8 with exact length `width * height * 4`.
pub fn detect_scene_cuts_luma_rgba8(
    frames: &[&[u8]],
    width: u32,
    height: u32,
    cfg: &SceneCutConfig,
) -> VfxResult<Vec<SceneCutEvent>> {
    cfg.validate()?;
    validate_rgba8_frames(frames, width, height)?;

    if frames.len() < 2 {
        return Ok(Vec::new());
    }

    let w = width as usize;
    let h = height as usize;
    let n_frames = frames.len();

    let mut hists: Vec<Vec<f32>> = Vec::with_capacity(n_frames);
    let mut edge_maps: Vec<Vec<u8>> = Vec::with_capacity(n_frames);
    let mut luma_buf = vec![0.0_f32; w * h];

    for frame in frames {
        compute_luma_plane(frame, &mut luma_buf);
        hists.push(compute_luma_histogram(&luma_buf, cfg.histogram_bins));
        edge_maps.push(compute_sobel_binary_edges(&luma_buf, w, h));
    }

    let mut events = Vec::new();
    let mut last_cut_frame: Option<u32> = None;
    let mut suppress_until: usize = 0;
    let mut gradual_streak: u32 = 0;

    let gradual_chi_floor = cfg.chi_square_threshold * 0.08;
    let gradual_ecr_floor = cfg.edge_change_threshold * 0.25;

    for i in 1..n_frames {
        if i <= suppress_until {
            gradual_streak = 0;
            continue;
        }

        let chi2 = histogram_chi_square(&hists[i - 1], &hists[i]);
        let ecr = edge_change_ratio(&edge_maps[i - 1], &edge_maps[i], w, h);
        let confidence = combined_confidence(chi2, ecr, cfg);

        let is_hard_candidate =
            chi2 >= cfg.chi_square_threshold || ecr >= cfg.edge_change_threshold;

        if is_hard_candidate {
            gradual_streak = 0;

            if let Some(return_idx) = find_flash_return_frame(
                i,
                &hists,
                &edge_maps,
                w,
                h,
                cfg,
            ) {
                events.push(SceneCutEvent {
                    frame_index: i as u32,
                    chi_square_score: chi2,
                    edge_change_ratio: ecr,
                    confidence,
                    kind: SceneCutKind::FlashIgnored,
                });
                suppress_until = return_idx;
                continue;
            }

            let refractory_ok = last_cut_frame
                .is_none_or(|prev| (i as u32).saturating_sub(prev) >= cfg.min_shot_frames);
            if refractory_ok {
                events.push(SceneCutEvent {
                    frame_index: i as u32,
                    chi_square_score: chi2,
                    edge_change_ratio: ecr,
                    confidence,
                    kind: SceneCutKind::HardCut,
                });
                last_cut_frame = Some(i as u32);
            }
            continue;
        }

        let is_gradual_delta = chi2 >= gradual_chi_floor || ecr >= gradual_ecr_floor;
        if is_gradual_delta {
            gradual_streak = gradual_streak.saturating_add(1);
            let refractory_ok = last_cut_frame
                .is_none_or(|prev| (i as u32).saturating_sub(prev) >= cfg.min_shot_frames);
            if gradual_streak >= 2 && refractory_ok {
                events.push(SceneCutEvent {
                    frame_index: i as u32,
                    chi_square_score: chi2,
                    edge_change_ratio: ecr,
                    confidence,
                    kind: SceneCutKind::GradualTransition,
                });
                last_cut_frame = Some(i as u32);
                gradual_streak = 0;
            }
        } else {
            gradual_streak = 0;
        }
    }

    Ok(events)
}

fn find_flash_return_frame(
    cut_idx: usize,
    hists: &[Vec<f32>],
    edge_maps: &[Vec<u8>],
    w: usize,
    h: usize,
    cfg: &SceneCutConfig,
) -> Option<usize> {
    if cfg.flash_suppress_window == 0 || cut_idx == 0 {
        return None;
    }
    let max_lookahead = cut_idx
        .saturating_add(cfg.flash_suppress_window as usize)
        .min(hists.len().saturating_sub(1));
    let chi_match_limit = cfg.chi_square_threshold * 0.5;
    let ecr_match_limit = cfg.edge_change_threshold * 0.5;

    for j in (cut_idx + 1)..=max_lookahead {
        let chi_ret = histogram_chi_square(&hists[cut_idx - 1], &hists[j]);
        let ecr_ret = edge_change_ratio(&edge_maps[cut_idx - 1], &edge_maps[j], w, h);
        if chi_ret < chi_match_limit && ecr_ret < ecr_match_limit {
            return Some(j);
        }
    }
    None
}

fn validate_rgba8_frames(frames: &[&[u8]], width: u32, height: u32) -> VfxResult<()> {
    if width == 0 || height == 0 {
        return Err(VfxError::InvalidConfig {
            reason: "frame dimensions must be strictly positive",
        });
    }
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or(VfxError::InvalidConfig {
            reason: "frame dimensions overflow RGBA8 buffer size",
        })?;
    if frames.iter().any(|f| f.len() != expected_len) {
        return Err(VfxError::InvalidConfig {
            reason: "frame buffer length does not match width * height * 4",
        });
    }
    Ok(())
}

fn compute_luma_plane(rgba: &[u8], out: &mut [f32]) {
    let (pixels, _) = rgba.as_chunks::<4>();
    for (dst, px) in out.iter_mut().zip(pixels) {
        *dst = 0.2126 * f32::from(px[0]) + 0.7152 * f32::from(px[1]) + 0.0722 * f32::from(px[2]);
    }
}

fn compute_luma_histogram(luma: &[f32], bins: usize) -> Vec<f32> {
    let mut hist = vec![0.0_f32; bins];
    if luma.is_empty() {
        return hist;
    }
    let scale = bins as f32 / 256.0;
    for &y in luma {
        let idx = ((y.clamp(0.0, 255.999) * scale) as usize).min(bins - 1);
        hist[idx] += 1.0;
    }
    let inv_total = 1.0 / (luma.len() as f32);
    for h in &mut hist {
        *h *= inv_total;
    }
    hist
}

fn histogram_chi_square(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = 0.0_f32;
    for (&ha, &hb) in a.iter().zip(b.iter()) {
        let denom = ha + hb + HIST_EPS;
        let diff = ha - hb;
        sum += (diff * diff) / denom;
    }
    (0.5 * sum).clamp(0.0, 1.0)
}

fn compute_sobel_binary_edges(luma: &[f32], w: usize, h: usize) -> Vec<u8> {
    let mut edges = vec![0_u8; w * h];
    if w < 3 || h < 3 {
        return edges;
    }
    for y in 1..(h - 1) {
        let r0 = (y - 1) * w;
        let r1 = y * w;
        let r2 = (y + 1) * w;
        for x in 1..(w - 1) {
            let tl = luma[r0 + x - 1];
            let tc = luma[r0 + x];
            let tr = luma[r0 + x + 1];
            let ml = luma[r1 + x - 1];
            let mr = luma[r1 + x + 1];
            let bl = luma[r2 + x - 1];
            let bc = luma[r2 + x];
            let br = luma[r2 + x + 1];

            let gx = -tl + tr - 2.0 * ml + 2.0 * mr - bl + br;
            let gy = -tl - 2.0 * tc - tr + bl + 2.0 * bc + br;
            if gx.abs() + gy.abs() >= SOBEL_EDGE_THRESHOLD {
                edges[r1 + x] = 1;
            }
        }
    }
    edges
}

fn is_dilated_edge(map: &[u8], w: usize, h: usize, x: usize, y: usize) -> bool {
    let x0 = x.saturating_sub(1);
    let x1 = (x + 1).min(w - 1);
    let y0 = y.saturating_sub(1);
    let y1 = (y + 1).min(h - 1);
    for yy in y0..=y1 {
        let row = yy * w;
        for xx in x0..=x1 {
            if map[row + xx] != 0 {
                return true;
            }
        }
    }
    false
}

fn edge_change_ratio(prev: &[u8], curr: &[u8], w: usize, h: usize) -> f32 {
    let mut prev_count = 0_u32;
    let mut curr_count = 0_u32;
    let mut entering = 0_u32;
    let mut exiting = 0_u32;

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let p = prev[row + x] != 0;
            let c = curr[row + x] != 0;
            if p {
                prev_count += 1;
                if !is_dilated_edge(curr, w, h, x, y) {
                    exiting += 1;
                }
            }
            if c {
                curr_count += 1;
                if !is_dilated_edge(prev, w, h, x, y) {
                    entering += 1;
                }
            }
        }
    }

    if prev_count == 0 && curr_count == 0 {
        return 0.0;
    }
    let enter_ratio = if curr_count == 0 {
        0.0
    } else {
        entering as f32 / curr_count as f32
    };
    let exit_ratio = if prev_count == 0 {
        0.0
    } else {
        exiting as f32 / prev_count as f32
    };
    enter_ratio.max(exit_ratio).clamp(0.0, 1.0)
}

fn combined_confidence(chi2: f32, ecr: f32, cfg: &SceneCutConfig) -> f32 {
    let c_norm = (chi2 / cfg.chi_square_threshold).clamp(0.0, 1.0);
    let e_norm = (ecr / cfg.edge_change_threshold).clamp(0.0, 1.0);
    (0.6 * c_norm + 0.4 * e_norm).clamp(0.0, 1.0)
}
