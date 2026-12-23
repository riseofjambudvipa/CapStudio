// SPDX-License-Identifier: Apache-2.0

//! Linear-time `O(N)` integral-image box filtering, separable monotonic-deque
//! morphology, and scalar/RGB Guided Image Filter kernels (He, Sun & Tang).

use std::collections::VecDeque;

/// Computes the exact 2D box mean over a `(2*radius + 1) x (2*radius + 1)` window
/// clipped to image borders in `O(width * height)` time using an `f64` summed-area table.
///
/// The runtime is strictly independent of `radius`.
pub(crate) fn box_mean_f64(src: &[f64], width: usize, height: usize, radius: usize) -> Vec<f64> {
    let stride = width + 1;
    let mut sat = vec![0.0_f64; stride * (height + 1)];

    for y in 0..height {
        let mut row_acc = 0.0_f64;
        let src_row = y * width;
        let cur_row = (y + 1) * stride;
        let prev_row = y * stride;
        for x in 0..width {
            row_acc += src[src_row + x];
            sat[cur_row + x + 1] = sat[prev_row + x + 1] + row_acc;
        }
    }

    let mut out = vec![0.0_f64; width * height];
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius).min(height - 1);
        let r0 = y0 * stride;
        let r1 = (y1 + 1) * stride;
        let h_count = (y1 - y0 + 1) as f64;
        let out_row = y * width;

        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius).min(width - 1);
            let area = h_count * ((x1 - x0 + 1) as f64);
            let sum = sat[r1 + x1 + 1] - sat[r0 + x1 + 1] - sat[r1 + x0] + sat[r0 + x0];
            out[out_row + x] = sum / area;
        }
    }

    out
}

/// Applies a separable 1D sliding-window minimum (erode) or maximum (dilate)
/// across rows then columns in strict `O(width * height)` time via a monotonic deque.
pub(crate) fn separable_morph_f32(
    src: &[f32],
    width: usize,
    height: usize,
    radius: usize,
    is_dilate: bool,
) -> Vec<f32> {
    if radius == 0 || width == 0 || height == 0 {
        return src.to_vec();
    }

    let mut horiz = vec![0.0_f32; width * height];
    let mut deque: VecDeque<usize> = VecDeque::with_capacity(radius * 2 + 2);

    for y in 0..height {
        let row = &src[y * width..(y + 1) * width];
        let dst = &mut horiz[y * width..(y + 1) * width];
        sliding_extrema_1d(row, dst, radius, is_dilate, &mut deque);
    }

    let mut out = vec![0.0_f32; width * height];
    let mut col_in = vec![0.0_f32; height];
    let mut col_out = vec![0.0_f32; height];
    for x in 0..width {
        for y in 0..height {
            col_in[y] = horiz[y * width + x];
        }
        sliding_extrema_1d(&col_in, &mut col_out, radius, is_dilate, &mut deque);
        for y in 0..height {
            out[y * width + x] = col_out[y];
        }
    }

    out
}

fn sliding_extrema_1d(
    src: &[f32],
    dst: &mut [f32],
    radius: usize,
    is_max: bool,
    deque: &mut VecDeque<usize>,
) {
    let n = src.len();
    deque.clear();

    let push_idx = |idx: usize, dq: &mut VecDeque<usize>| {
        let val = src[idx];
        while let Some(&back) = dq.back() {
            let pop = if is_max {
                src[back] <= val
            } else {
                src[back] >= val
            };
            if pop {
                dq.pop_back();
            } else {
                break;
            }
        }
        dq.push_back(idx);
    };

    let initial_end = radius.min(n - 1);
    for idx in 0..=initial_end {
        push_idx(idx, deque);
    }

    for (center, slot) in dst.iter_mut().enumerate().take(n) {
        let left = center.saturating_sub(radius);
        while let Some(&front) = deque.front() {
            if front < left {
                deque.pop_front();
            } else {
                break;
            }
        }
        if let Some(&front) = deque.front() {
            *slot = src[front];
        }
        let next_right = center + radius + 1;
        if next_right < n {
            push_idx(next_right, deque);
        }
    }
}

/// Scalar (1-channel luma) `O(N)` Guided Image Filter kernel.
pub(crate) fn guided_filter_scalar(
    guide: &[f64],
    p: &[f64],
    w: usize,
    h: usize,
    radius: usize,
    eps: f64,
) -> Vec<f32> {
    let n = w * h;
    let mean_i = box_mean_f64(guide, w, h, radius);
    let mean_p = box_mean_f64(p, w, h, radius);

    let mut ii = Vec::with_capacity(n);
    let mut ip = Vec::with_capacity(n);
    for idx in 0..n {
        let g = guide[idx];
        ii.push(g * g);
        ip.push(g * p[idx]);
    }
    let corr_i = box_mean_f64(&ii, w, h, radius);
    let corr_ip = box_mean_f64(&ip, w, h, radius);

    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    for idx in 0..n {
        let var_i = (corr_i[idx] - mean_i[idx] * mean_i[idx]).max(0.0);
        let cov_ip = corr_ip[idx] - mean_i[idx] * mean_p[idx];
        let ak = cov_ip / (var_i + eps);
        a.push(ak);
        b.push(mean_p[idx] - ak * mean_i[idx]);
    }

    let mean_a = box_mean_f64(&a, w, h, radius);
    let mean_b = box_mean_f64(&b, w, h, radius);

    let mut out = Vec::with_capacity(n);
    for idx in 0..n {
        let q = (mean_a[idx] * guide[idx] + mean_b[idx]).clamp(0.0, 1.0);
        out.push(q as f32);
    }
    out
}

/// 3-channel RGB covariance `O(N)` Guided Image Filter kernel (He, Sun & Tang, Eq. 19).
pub(crate) fn guided_filter_rgb(
    rgb: [&[f64]; 3],
    p: &[f64],
    w: usize,
    h: usize,
    radius: usize,
    eps: f64,
) -> Vec<f32> {
    let [r_ch, g_ch, b_ch] = rgb;
    let n = w * h;
    let mean_r = box_mean_f64(r_ch, w, h, radius);
    let mean_g = box_mean_f64(g_ch, w, h, radius);
    let mean_b = box_mean_f64(b_ch, w, h, radius);
    let mean_p = box_mean_f64(p, w, h, radius);

    let mul = |u: &[f64], v: &[f64]| -> Vec<f64> {
        u.iter().zip(v.iter()).map(|(a, b)| a * b).collect()
    };

    let corr_rr = box_mean_f64(&mul(r_ch, r_ch), w, h, radius);
    let corr_rg = box_mean_f64(&mul(r_ch, g_ch), w, h, radius);
    let corr_rb = box_mean_f64(&mul(r_ch, b_ch), w, h, radius);
    let corr_gg = box_mean_f64(&mul(g_ch, g_ch), w, h, radius);
    let corr_gb = box_mean_f64(&mul(g_ch, b_ch), w, h, radius);
    let corr_bb = box_mean_f64(&mul(b_ch, b_ch), w, h, radius);

    let corr_rp = box_mean_f64(&mul(r_ch, p), w, h, radius);
    let corr_gp = box_mean_f64(&mul(g_ch, p), w, h, radius);
    let corr_bp = box_mean_f64(&mul(b_ch, p), w, h, radius);

    let mut a_r = Vec::with_capacity(n);
    let mut a_g = Vec::with_capacity(n);
    let mut a_b = Vec::with_capacity(n);
    let mut b_term = Vec::with_capacity(n);

    for idx in 0..n {
        let mr = mean_r[idx];
        let mg = mean_g[idx];
        let mb = mean_b[idx];
        let mp = mean_p[idx];

        let sym = [
            (corr_rr[idx] - mr * mr).max(0.0) + eps,
            corr_rg[idx] - mr * mg,
            corr_rb[idx] - mr * mb,
            (corr_gg[idx] - mg * mg).max(0.0) + eps,
            corr_gb[idx] - mg * mb,
            (corr_bb[idx] - mb * mb).max(0.0) + eps,
        ];
        let cov = [
            corr_rp[idx] - mr * mp,
            corr_gp[idx] - mg * mp,
            corr_bp[idx] - mb * mp,
        ];

        let (kr, kg, kb) = solve_sym3x3_rgb(sym, cov);
        a_r.push(kr);
        a_g.push(kg);
        a_b.push(kb);
        b_term.push(mp - kr * mr - kg * mg - kb * mb);
    }

    let mean_ar = box_mean_f64(&a_r, w, h, radius);
    let mean_ag = box_mean_f64(&a_g, w, h, radius);
    let mean_ab = box_mean_f64(&a_b, w, h, radius);
    let mean_bt = box_mean_f64(&b_term, w, h, radius);

    let mut out = Vec::with_capacity(n);
    for idx in 0..n {
        let q = (mean_ar[idx] * r_ch[idx]
            + mean_ag[idx] * g_ch[idx]
            + mean_ab[idx] * b_ch[idx]
            + mean_bt[idx])
            .clamp(0.0, 1.0);
        out.push(q as f32);
    }
    out
}

/// Solves `(Sigma + eps * I) * a = cov` for symmetric 3x3 `sym = [v_rr, v_rg, v_rb, v_gg, v_gb, v_bb]`.
fn solve_sym3x3_rgb(sym: [f64; 6], cov: [f64; 3]) -> (f64, f64, f64) {
    let [v_rr, v_rg, v_rb, v_gg, v_gb, v_bb] = sym;
    let [cov_r, cov_g, cov_b] = cov;

    let c_rr = v_gg * v_bb - v_gb * v_gb;
    let c_rg = -(v_rg * v_bb - v_gb * v_rb);
    let c_rb = v_rg * v_gb - v_gg * v_rb;
    let c_gg = v_rr * v_bb - v_rb * v_rb;
    let c_gb = -(v_rr * v_gb - v_rg * v_rb);
    let c_bb = v_rr * v_gg - v_rg * v_rg;

    let det = v_rr * c_rr + v_rg * c_rg + v_rb * c_rb;
    if !det.is_finite() || det.abs() <= 1e-18 {
        return (0.0, 0.0, 0.0);
    }

    let inv_det = 1.0 / det;
    let a_r = (c_rr * cov_r + c_rg * cov_g + c_rb * cov_b) * inv_det;
    let a_g = (c_rg * cov_r + c_gg * cov_g + c_gb * cov_b) * inv_det;
    let a_b = (c_rb * cov_r + c_gb * cov_g + c_bb * cov_b) * inv_det;
    (a_r, a_g, a_b)
}
