// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Clean-Room Apache-2.0 Temporal Magic Erase rasterizer, propagation & compositor.

use crate::error::{VfxError, VfxResult};
use crate::telea_inpaint::{MAX_INPAINT_DIM, TeleaInpaintConfig, inpaint_telea_rgba8};

pub use crate::magic_erase_types::{
    MAX_MAGIC_ERASE_BOXES, MAX_MAGIC_ERASE_FEATHER_PX, MAX_MAGIC_ERASE_NEIGHBORS,
    MAX_MAGIC_ERASE_STROKES, MAX_STROKE_POINTS, MagicEraseBox, MagicEraseConfig, MagicEraseMetrics,
    MagicEraseResult, MagicEraseStroke, TemporalNeighborFrame,
};

/// Rasterizes brush strokes and box masks onto an optional base alpha mask.
pub fn rasterize_magic_erase_mask(
    width: u32,
    height: u32,
    base_mask: Option<&[f32]>,
    strokes: &[MagicEraseStroke],
    boxes: &[MagicEraseBox],
) -> VfxResult<Vec<f32>> {
    validate_dims(width, height)?;
    crate::magic_erase_types::validate_strokes_and_boxes(strokes, boxes)?;
    let n = (width as usize).saturating_mul(height as usize);
    let mut mask = match base_mask {
        Some(m) => {
            if m.len() != n {
                return Err(VfxError::InvalidConfig {
                    reason: "base_mask length mismatch",
                });
            }
            m.iter()
                .map(|&v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 })
                .collect::<Vec<f32>>()
        }
        None => vec![0.0_f32; n],
    };

    let wf = width as f32;
    let hf = height as f32;
    let min_dim = wf.min(hf);

    for b in boxes {
        let x0 = (b.x.clamp(0.0, 1.0) * wf).floor() as usize;
        let y0 = (b.y.clamp(0.0, 1.0) * hf).floor() as usize;
        let x1 = ((b.x + b.width).clamp(0.0, 1.0) * wf).ceil() as usize;
        let y1 = ((b.y + b.height).clamp(0.0, 1.0) * hf).ceil() as usize;
        for y in y0..y1.min(height as usize) {
            let row = y * (width as usize);
            for x in x0..x1.min(width as usize) {
                mask[row + x] = 1.0;
            }
        }
    }

    for stroke in strokes {
        let r_px = (stroke.radius_norm * min_dim).max(1.0);
        let r_sq = r_px * r_px;
        let val = if stroke.is_eraser { 0.0_f32 } else { 1.0_f32 };
        let segs = stroke.points.len().saturating_sub(1).max(1);
        for seg_idx in 0..segs {
            let p0 = stroke.points[seg_idx];
            let p1 = stroke.points[(seg_idx + 1).min(stroke.points.len() - 1)];
            let (ax, ay) = (p0[0] * wf, p0[1] * hf);
            let (bx, by) = (p1[0] * wf, p1[1] * hf);
            let min_x = ((ax.min(bx) - r_px).floor().max(0.0)) as usize;
            let max_x = ((ax.max(bx) + r_px).ceil().min(wf - 1.0)) as usize;
            let min_y = ((ay.min(by) - r_px).floor().max(0.0)) as usize;
            let max_y = ((ay.max(by) + r_px).ceil().min(hf - 1.0)) as usize;
            for y in min_y..=max_y {
                let py = y as f32 + 0.5;
                let row = y * (width as usize);
                for x in min_x..=max_x {
                    let px = x as f32 + 0.5;
                    if dist_sq_point_segment(px, py, ax, ay, bx, by) <= r_sq {
                        mask[row + x] = val;
                    }
                }
            }
        }
    }
    Ok(mask)
}

/// Executes Temporal Magic Erase on a target RGBA8 frame using optional neighbor frames
/// for temporal background patch propagation and Telea FMM for residual spatial holes.
pub fn run_temporal_magic_erase_rgba8(
    width: u32,
    height: u32,
    target_rgba: &[u8],
    base_mask: Option<&[f32]>,
    neighbors: &[TemporalNeighborFrame<'_>],
    config: &MagicEraseConfig,
) -> VfxResult<MagicEraseResult> {
    validate_dims(width, height)?;
    config.validate()?;
    let n = (width as usize).saturating_mul(height as usize);
    let expected_rgba = n.saturating_mul(4);
    if target_rgba.len() != expected_rgba {
        return Err(VfxError::InvalidConfig {
            reason: "target_rgba length does not match width * height * 4",
        });
    }
    if neighbors.len() > MAX_MAGIC_ERASE_NEIGHBORS {
        return Err(VfxError::InvalidConfig {
            reason: "too many neighbor frames (max 8)",
        });
    }
    for nb in neighbors {
        if nb.rgba.len() != expected_rgba || nb.mask_alpha.len() != n {
            return Err(VfxError::InvalidConfig {
                reason: "neighbor frame buffer length mismatch",
            });
        }
    }

    let mask = rasterize_magic_erase_mask(
        width,
        height,
        base_mask,
        &config.strokes,
        &config.boxes,
    )?;
    let total_masked = mask.iter().filter(|&&v| v >= 0.5).count();
    if total_masked == 0 {
        return Ok(MagicEraseResult {
            rgba: target_rgba.to_vec(),
            effective_mask: mask,
            metrics: MagicEraseMetrics {
                width,
                height,
                total_masked_pixels: 0,
                temporal_filled_pixels: 0,
                spatial_fallback_pixels: 0,
                neighbors_considered: neighbors.len(),
                neighbors_used: 0,
                neighbors_rejected_scene_cut: 0,
                mean_collar_gain: 1.0,
                identity_bypass: true,
            },
        });
    }

    let collar_indices = collect_collar_indices(width as usize, height as usize, &mask, config.collar_px as usize);
    let mut accum_rgb = vec![[0.0_f64; 3]; n];
    let mut accum_w = vec![0.0_f64; n];
    let mut neighbors_used = 0_usize;
    let mut neighbors_rejected = 0_usize;
    let mut gain_sum = 0.0_f64;
    let mut gain_count = 0_usize;

    for nb in neighbors {
        let mad = compute_collar_mad(target_rgba, nb.rgba, &collar_indices, nb.mask_alpha);
        if mad > config.scene_cut_mad_threshold {
            neighbors_rejected += 1;
            continue;
        }
        let (gain, bias) = compute_collar_affine(target_rgba, nb.rgba, &collar_indices, nb.mask_alpha);
        let dt = nb.frame_delta as f64;
        let w_time = (-(dt * dt) / (2.0 * (config.temporal_sigma as f64).powi(2))).exp();
        let w_photo = (-(mad as f64 * 255.0) / 32.0).exp();
        let base_w = (w_time * w_photo).max(1e-4);
        let mut contributed = false;

        for idx in 0..n {
            if mask[idx] < 0.5 || nb.mask_alpha[idx] >= 0.25 {
                continue;
            }
            let px_w = base_w * (1.0 - nb.mask_alpha[idx].clamp(0.0, 1.0) as f64);
            let off = idx * 4;
            for c in 0..3 {
                let corrected = (gain[c] * nb.rgba[off + c] as f64 + bias[c]).clamp(0.0, 255.0);
                accum_rgb[idx][c] += corrected * px_w;
            }
            accum_w[idx] += px_w;
            contributed = true;
        }
        if contributed {
            neighbors_used += 1;
            gain_sum += (gain[0] + gain[1] + gain[2]) / 3.0;
            gain_count += 1;
        }
    }

    let mut working = target_rgba.to_vec();
    let mut residual_mask = vec![0.0_f32; n];
    let mut temporal_filled = 0_usize;
    let mut residual_count = 0_usize;

    for idx in 0..n {
        if mask[idx] < 0.5 {
            continue;
        }
        if accum_w[idx] > 1e-6 {
            let off = idx * 4;
            for c in 0..3 {
                working[off + c] = (accum_rgb[idx][c] / accum_w[idx]).round().clamp(0.0, 255.0) as u8;
            }
            temporal_filled += 1;
        } else {
            residual_mask[idx] = 1.0;
            residual_count += 1;
        }
    }

    let mut filled = working;
    if residual_count > 0 {
        let telea_cfg = TeleaInpaintConfig {
            epsilon_radius: config.telea_radius,
            mask_threshold: 0.5,
            mask_dilate_px: config.dilate_px,
        };
        let telea_res = inpaint_telea_rgba8(&filled, width, height, &residual_mask, &telea_cfg)?;
        filled = telea_res.rgba;
    }

    let out_rgba = if config.feather_px > 0 {
        feather_composite(width as usize, height as usize, target_rgba, &filled, &mask, config.feather_px as usize)
    } else {
        filled
    };

    let mean_gain = if gain_count > 0 {
        (gain_sum / gain_count as f64) as f32
    } else {
        1.0
    };

    Ok(MagicEraseResult {
        rgba: out_rgba,
        effective_mask: mask,
        metrics: MagicEraseMetrics {
            width,
            height,
            total_masked_pixels: total_masked,
            temporal_filled_pixels: temporal_filled,
            spatial_fallback_pixels: residual_count,
            neighbors_considered: neighbors.len(),
            neighbors_used,
            neighbors_rejected_scene_cut: neighbors_rejected,
            mean_collar_gain: mean_gain,
            identity_bypass: false,
        },
    })
}

fn validate_dims(width: u32, height: u32) -> VfxResult<()> {
    if width == 0 || height == 0 || width > MAX_INPAINT_DIM || height > MAX_INPAINT_DIM {
        return Err(VfxError::InvalidConfig {
            reason: "magic erase dimensions must be in 1..=8192",
        });
    }
    Ok(())
}

fn dist_sq_point_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let len_sq = abx * abx + aby * aby;
    if len_sq <= 1e-6 {
        let dx = px - ax;
        let dy = py - ay;
        return dx * dx + dy * dy;
    }
    let t = (((px - ax) * abx + (py - ay) * aby) / len_sq).clamp(0.0, 1.0);
    let cx = ax + t * abx;
    let cy = ay + t * aby;
    let dx = px - cx;
    let dy = py - cy;
    dx * dx + dy * dy
}

fn collect_collar_indices(w: usize, h: usize, mask: &[f32], collar_px: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let r = collar_px as isize;
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            if mask[row + x] >= 0.5 {
                continue;
            }
            let mut near = false;
            'probe: for dy in -r..=r {
                let ny = y as isize + dy;
                if ny < 0 || ny >= h as isize {
                    continue;
                }
                let nrow = (ny as usize) * w;
                for dx in -r..=r {
                    let nx = x as isize + dx;
                    if nx < 0 || nx >= w as isize {
                        continue;
                    }
                    if mask[nrow + nx as usize] >= 0.5 {
                        near = true;
                        break 'probe;
                    }
                }
            }
            if near {
                out.push(row + x);
            }
        }
    }
    out
}

fn compute_collar_mad(target: &[u8], nb: &[u8], collar: &[usize], nb_mask: &[f32]) -> f32 {
    let mut sum = 0.0_f64;
    let mut count = 0_usize;
    for &idx in collar {
        if nb_mask[idx] >= 0.25 {
            continue;
        }
        let off = idx * 4;
        for c in 0..3 {
            sum += (target[off + c] as f64 - nb[off + c] as f64).abs() / 255.0;
        }
        count += 3;
    }
    if count == 0 {
        0.0
    } else {
        (sum / count as f64) as f32
    }
}

fn compute_collar_affine(
    target: &[u8],
    nb: &[u8],
    collar: &[usize],
    nb_mask: &[f32],
) -> ([f64; 3], [f64; 3]) {
    let mut mean_t = [0.0_f64; 3];
    let mut mean_n = [0.0_f64; 3];
    let mut count = 0_usize;
    for &idx in collar {
        if nb_mask[idx] >= 0.25 {
            continue;
        }
        let off = idx * 4;
        for c in 0..3 {
            mean_t[c] += target[off + c] as f64;
            mean_n[c] += nb[off + c] as f64;
        }
        count += 1;
    }
    if count < 4 {
        return ([1.0; 3], [0.0; 3]);
    }
    let inv = 1.0 / count as f64;
    for c in 0..3 {
        mean_t[c] *= inv;
        mean_n[c] *= inv;
    }
    let mut var_t = [0.0_f64; 3];
    let mut var_n = [0.0_f64; 3];
    for &idx in collar {
        if nb_mask[idx] >= 0.25 {
            continue;
        }
        let off = idx * 4;
        for c in 0..3 {
            let dt = target[off + c] as f64 - mean_t[c];
            let dn = nb[off + c] as f64 - mean_n[c];
            var_t[c] += dt * dt;
            var_n[c] += dn * dn;
        }
    }
    let mut gain = [1.0_f64; 3];
    let mut bias = [0.0_f64; 3];
    for c in 0..3 {
        let std_n = (var_n[c] * inv).sqrt();
        let std_t = (var_t[c] * inv).sqrt();
        gain[c] = if std_n > 2.0 {
            (std_t / std_n).clamp(0.7, 1.4)
        } else {
            1.0
        };
        bias[c] = (mean_t[c] - gain[c] * mean_n[c]).clamp(-48.0, 48.0);
    }
    (gain, bias)
}

fn feather_composite(
    w: usize,
    h: usize,
    orig: &[u8],
    filled: &[u8],
    mask: &[f32],
    radius: usize,
) -> Vec<u8> {
    let mut out = orig.to_vec();
    let r = radius as isize;
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut sum = 0.0_f32;
            let mut cnt = 0_u32;
            for dy in -r..=r {
                let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                let nrow = ny * w;
                for dx in -r..=r {
                    let nx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                    sum += mask[nrow + nx];
                    cnt += 1;
                }
            }
            let alpha = if mask[row + x] >= 0.5 { 1.0 } else { (sum / cnt as f32).clamp(0.0, 1.0) };
            let off = (row + x) * 4;
            for c in 0..3 {
                let v = orig[off + c] as f32 * (1.0 - alpha) + filled[off + c] as f32 * alpha;
                out[off + c] = v.round().clamp(0.0, 255.0) as u8;
            }
            out[off + 3] = orig[off + 3];
        }
    }
    out
}
