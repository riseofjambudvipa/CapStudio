// SPDX-License-Identifier: Apache-2.0

//! Core Telea (2004) Fast-Marching Method (FMM) data structures, ROI extraction,
//! 4-quadrant upwind Eikonal solver, and first-order Taylor gradient inpainting.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Pixel is outside the hole with trusted color values.
pub(crate) const FLAG_KNOWN: u8 = 0;
/// Pixel lies on the narrow marching band adjacent to `KNOWN`.
pub(crate) const FLAG_BAND: u8 = 1;
/// Pixel is inside the hole and not yet reached by the front.
pub(crate) const FLAG_INSIDE: u8 = 2;

const INF_T: f64 = 1.0e20;
const NEIGHBORS_4: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Tight padded bounding box enclosing the inpainting hole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RoiBounds {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl RoiBounds {
    #[inline]
    pub(crate) fn pixel_count(self) -> usize {
        (self.width as usize).saturating_mul(self.height as usize)
    }
}

/// Deterministic min-heap entry ordered by `(distance_t, y, x)`.
#[derive(Debug, Clone, Copy)]
struct HeapEntry {
    t: f64,
    y: usize,
    x: usize,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.t.to_bits() == other.t.to_bits() && self.y == other.y && self.x == other.x
    }
}

impl Eq for HeapEntry {}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed ordering turns std::collections::BinaryHeap into a deterministic min-heap.
        other
            .t
            .total_cmp(&self.t)
            .then_with(|| other.y.cmp(&self.y))
            .then_with(|| other.x.cmp(&self.x))
    }
}

/// Computes the raw masked pixel count and dilated ROI bounds for a canvas mask.
pub(crate) fn compute_roi_and_mask_stats(
    width: u32,
    height: u32,
    mask_alpha: &[f32],
    threshold: f32,
    dilate_px: u32,
    epsilon_radius: u32,
) -> (usize, Option<RoiBounds>) {
    let w = width as usize;
    let h = height as usize;
    let mut masked_count = 0_usize;
    let (mut min_x, mut min_y) = (w, h);
    let (mut max_x, mut max_y) = (0_usize, 0_usize);

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            if mask_alpha[row + x] >= threshold {
                masked_count += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    if masked_count == 0 {
        return (0, None);
    }

    let pad = (dilate_px as usize).saturating_add(epsilon_radius as usize).saturating_add(2);
    let x0 = min_x.saturating_sub(pad);
    let y0 = min_y.saturating_sub(pad);
    let x1 = max_x.saturating_add(pad).min(w - 1);
    let y1 = max_y.saturating_add(pad).min(h - 1);

    let roi = RoiBounds {
        x: x0 as u32,
        y: y0 as u32,
        width: (x1 - x0 + 1) as u32,
        height: (y1 - y0 + 1) as u32,
    };
    (masked_count, Some(roi))
}

/// Extracts a dilated binary mask within `roi` using separable square morphological dilation.
pub(crate) fn build_roi_mask_flags(
    canvas_w: usize,
    mask_alpha: &[f32],
    threshold: f32,
    dilate_px: usize,
    roi: RoiBounds,
) -> (Vec<u8>, usize) {
    let rw = roi.width as usize;
    let rh = roi.height as usize;
    let rx = roi.x as usize;
    let ry = roi.y as usize;

    let mut base = vec![false; rw * rh];
    for y in 0..rh {
        let src_row = (ry + y) * canvas_w + rx;
        let dst_row = y * rw;
        for x in 0..rw {
            base[dst_row + x] = mask_alpha[src_row + x] >= threshold;
        }
    }

    let dilated = if dilate_px == 0 {
        base
    } else {
        let mut horiz = vec![false; rw * rh];
        for y in 0..rh {
            let row = y * rw;
            for x in 0..rw {
                let x0 = x.saturating_sub(dilate_px);
                let x1 = (x + dilate_px).min(rw - 1);
                horiz[row + x] = base[row + x0..=row + x1].iter().any(|&v| v);
            }
        }
        let mut out = vec![false; rw * rh];
        for y in 0..rh {
            let y0 = y.saturating_sub(dilate_px);
            let y1 = (y + dilate_px).min(rh - 1);
            for x in 0..rw {
                let mut hit = false;
                for yy in y0..=y1 {
                    if horiz[yy * rw + x] {
                        hit = true;
                        break;
                    }
                }
                out[y * rw + x] = hit;
            }
        }
        out
    };

    let mut flags = vec![FLAG_KNOWN; rw * rh];
    let mut dilated_count = 0_usize;
    for (idx, &is_hole) in dilated.iter().enumerate() {
        if is_hole {
            flags[idx] = FLAG_INSIDE;
            dilated_count += 1;
        }
    }
    (flags, dilated_count)
}

/// Solves the 2D upwind Eikonal equation `|grad T| = 1` for one axis-aligned quadrant.
#[inline]
pub(crate) fn solve_eikonal_quadrant(t1: f64, f1: u8, t2: f64, f2: u8) -> f64 {
    let k1 = f1 == FLAG_KNOWN;
    let k2 = f2 == FLAG_KNOWN;
    if k1 && k2 {
        let r = (2.0 - (t1 - t2) * (t1 - t2)).sqrt();
        if r.is_finite() {
            let s = 0.5 * (t1 + t2 - r);
            if s >= t1 && s >= t2 {
                return s;
            }
            let s_hi = 0.5 * (t1 + t2 + r);
            if s_hi >= t1 && s_hi >= t2 {
                return s_hi;
            }
        }
        t1.min(t2) + 1.0
    } else if k1 {
        t1 + 1.0
    } else if k2 {
        t2 + 1.0
    } else {
        INF_T
    }
}

/// Evaluates the minimum upwind Eikonal arrival time across all 4 quadrants.
fn solve_eikonal_4quad(y: usize, x: usize, t_buf: &[f64], flags: &[u8], rw: usize, rh: usize) -> f64 {
    let sample = |yy: isize, xx: isize| -> (f64, u8) {
        if yy >= 0 && xx >= 0 && (yy as usize) < rh && (xx as usize) < rw {
            let i = (yy as usize) * rw + (xx as usize);
            (t_buf[i], flags[i])
        } else {
            (INF_T, FLAG_INSIDE)
        }
    };
    let yi = y as isize;
    let xi = x as isize;
    let (tw, fw) = sample(yi, xi - 1);
    let (te, fe) = sample(yi, xi + 1);
    let (tn, fn_) = sample(yi - 1, xi);
    let (ts, fs) = sample(yi + 1, xi);

    solve_eikonal_quadrant(tw, fw, tn, fn_)
        .min(solve_eikonal_quadrant(te, fe, tn, fn_))
        .min(solve_eikonal_quadrant(tw, fw, ts, fs))
        .min(solve_eikonal_quadrant(te, fe, ts, fs))
}

/// Computes central or one-sided spatial gradient `(dI/dx, dI/dy)` on `KNOWN` neighbors.
#[inline]
fn known_gradient_axis(
    val_prev: f64,
    ok_prev: bool,
    val_curr: f64,
    val_next: f64,
    ok_next: bool,
) -> f64 {
    match (ok_prev, ok_next) {
        (true, true) => 0.5 * (val_next - val_prev),
        (true, false) => val_curr - val_prev,
        (false, true) => val_next - val_curr,
        (false, false) => 0.0,
    }
}

/// Telea (2004) pixel reconstruction using `dir * dst * lev` weighting and first-order
/// Taylor gradient extrapolation over `KNOWN` pixels in the disk `B_eps(p)`.
fn inpaint_pixel(
    py: usize,
    px: usize,
    eps: isize,
    dims: (usize, usize),
    flags: &[u8],
    t_buf: &[f64],
    rgb: &mut [[f32; 3]],
) {
    let (rw, rh) = dims;
    let idx_p = py * rw + px;
    let t_p = t_buf[idx_p];
    let eps_sq = (eps * eps) as f64;

    // Approximate unit gradient of T at p using KNOWN/smaller-T neighbors.
    let grad_t = |y: isize, x: isize| -> (f64, bool) {
        if y >= 0 && x >= 0 && (y as usize) < rh && (x as usize) < rw {
            let i = (y as usize) * rw + (x as usize);
            (t_buf[i], flags[i] != FLAG_INSIDE)
        } else {
            (t_p, false)
        }
    };
    let (tw, okw) = grad_t(py as isize, px as isize - 1);
    let (te, oke) = grad_t(py as isize, px as isize + 1);
    let (tn, okn) = grad_t(py as isize - 1, px as isize);
    let (ts, oks) = grad_t(py as isize + 1, px as isize);
    let gtx = known_gradient_axis(tw, okw, t_p, te, oke);
    let gty = known_gradient_axis(tn, okn, t_p, ts, oks);
    let gt_len = (gtx * gtx + gty * gty).sqrt();
    let (nx, ny) = if gt_len > 1.0e-9 {
        (gtx / gt_len, gty / gt_len)
    } else {
        (0.0, 0.0)
    };

    let mut w_sum = 0.0_f64;
    let mut num = [0.0_f64; 3];
    let y0 = (py as isize - eps).max(0) as usize;
    let y1 = (py as isize + eps).min(rh as isize - 1) as usize;
    let x0 = (px as isize - eps).max(0) as usize;
    let x1 = (px as isize + eps).min(rw as isize - 1) as usize;

    for qy in y0..=y1 {
        let dy = py as f64 - qy as f64;
        for qx in x0..=x1 {
            let dx = px as f64 - qx as f64;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq < 1.0e-12 || dist_sq > eps_sq {
                continue;
            }
            let iq = qy * rw + qx;
            if flags[iq] != FLAG_KNOWN {
                continue;
            }
            let dist = dist_sq.sqrt();
            let dir = if gt_len > 1.0e-9 {
                ((dx * nx + dy * ny) / dist).abs().max(1.0e-6)
            } else {
                1.0
            };
            let dst = 1.0 / dist_sq;
            let lev = 1.0 / (1.0 + (t_p - t_buf[iq]).abs());
            let w = dir * dst * lev;

            let q_rgb = rgb[iq];
            let qx_i = qx as isize;
            let qy_i = qy as isize;
            let ok_l = qx > 0 && flags[iq - 1] == FLAG_KNOWN;
            let ok_r = qx_i + 1 < rw as isize && flags[iq + 1] == FLAG_KNOWN;
            let ok_u = qy > 0 && flags[iq - rw] == FLAG_KNOWN;
            let ok_d = qy_i + 1 < rh as isize && flags[iq + rw] == FLAG_KNOWN;

            for c in 0..3 {
                let qc = f64::from(q_rgb[c]);
                let gx = known_gradient_axis(
                    if ok_l { f64::from(rgb[iq - 1][c]) } else { qc },
                    ok_l,
                    qc,
                    if ok_r { f64::from(rgb[iq + 1][c]) } else { qc },
                    ok_r,
                );
                let gy = known_gradient_axis(
                    if ok_u { f64::from(rgb[iq - rw][c]) } else { qc },
                    ok_u,
                    qc,
                    if ok_d { f64::from(rgb[iq + rw][c]) } else { qc },
                    ok_d,
                );
                let est = (qc + gx * dx + gy * dy).clamp(0.0, 255.0);
                num[c] += w * est;
            }
            w_sum += w;
        }
    }

    if w_sum > 1.0e-12 {
        rgb[idx_p] = [
            (num[0] / w_sum).clamp(0.0, 255.0) as f32,
            (num[1] / w_sum).clamp(0.0, 255.0) as f32,
            (num[2] / w_sum).clamp(0.0, 255.0) as f32,
        ];
    }
}

/// Runs the Telea FMM inpainting loop on the given ROI buffers.
/// Returns `(inpainted_pixel_count, max_distance_t)`.
pub(crate) fn run_telea_fmm_roi(
    rw: usize,
    rh: usize,
    epsilon_radius: u32,
    flags: &mut [u8],
    rgb: &mut [[f32; 3]],
) -> (usize, f64) {
    let mut t_buf = vec![INF_T; rw * rh];
    for (idx, &f) in flags.iter().enumerate() {
        if f == FLAG_KNOWN {
            t_buf[idx] = 0.0;
        }
    }

    // Seed narrow BAND with INSIDE pixels adjacent to at least one KNOWN pixel.
    let mut heap = BinaryHeap::new();
    for y in 0..rh {
        for x in 0..rw {
            let idx = y * rw + x;
            if flags[idx] != FLAG_INSIDE {
                continue;
            }
            let touches_known = NEIGHBORS_4.iter().any(|&(dy, dx)| {
                let ny = y as isize + dy;
                let nx = x as isize + dx;
                ny >= 0
                    && nx >= 0
                    && (ny as usize) < rh
                    && (nx as usize) < rw
                    && flags[(ny as usize) * rw + (nx as usize)] == FLAG_KNOWN
            });
            if touches_known {
                flags[idx] = FLAG_BAND;
                t_buf[idx] = 1.0;
                heap.push(HeapEntry { t: 1.0, y, x });
            }
        }
    }

    let eps = epsilon_radius as isize;
    let mut inpainted_count = 0_usize;
    let mut max_t = 0.0_f64;

    while let Some(entry) = heap.pop() {
        let idx = entry.y * rw + entry.x;
        if flags[idx] != FLAG_BAND {
            continue;
        }
        inpaint_pixel(entry.y, entry.x, eps, (rw, rh), flags, &t_buf, rgb);
        flags[idx] = FLAG_KNOWN;
        inpainted_count += 1;
        if entry.t > max_t {
            max_t = entry.t;
        }

        for &(dy, dx) in &NEIGHBORS_4 {
            let ny = entry.y as isize + dy;
            let nx = entry.x as isize + dx;
            if ny < 0 || nx < 0 || (ny as usize) >= rh || (nx as usize) >= rw {
                continue;
            }
            let (nyu, nxu) = (ny as usize, nx as usize);
            let nidx = nyu * rw + nxu;
            if flags[nidx] != FLAG_KNOWN {
                let t_new = solve_eikonal_4quad(nyu, nxu, &t_buf, flags, rw, rh);
                if t_new < t_buf[nidx] || flags[nidx] == FLAG_INSIDE {
                    t_buf[nidx] = t_new;
                    flags[nidx] = FLAG_BAND;
                    heap.push(HeapEntry {
                        t: t_new,
                        y: nyu,
                        x: nxu,
                    });
                }
            }
        }
    }

    (inpainted_count, max_t)
}
