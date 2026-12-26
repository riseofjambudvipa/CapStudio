// SPDX-License-Identifier: Apache-2.0

//! Internal multi-level Gaussian pyramid and Horn-Schunck Jacobi optical-flow solver
//! plus bilinear pixel sampling primitives for [`crate::optical_flow`].

use crate::optical_flow::OpticalFlowConfig;

pub(crate) fn rgba8_to_luma_f32(rgba8: &[u8]) -> Vec<f32> {
    let (chunks, _) = rgba8.as_chunks::<4>();
    let mut out = Vec::with_capacity(chunks.len());
    for px in chunks {
        let r = px[0] as f32 / 255.0;
        let g = px[1] as f32 / 255.0;
        let b = px[2] as f32 / 255.0;
        out.push(0.2126 * r + 0.7152 * g + 0.0722 * b);
    }
    out
}

pub(crate) fn build_gaussian_pyramid(
    base: Vec<f32>,
    w: usize,
    h: usize,
    max_levels: u32,
) -> Vec<(Vec<f32>, usize, usize)> {
    let mut levels = vec![(base, w, h)];
    while (levels.len() as u32) < max_levels {
        let Some((prev, pw, ph)) = levels.last() else {
            break;
        };
        if *pw < 8 || *ph < 8 {
            break;
        }
        let next = downsample_gaussian_2x(prev, *pw, *ph);
        levels.push(next);
    }
    levels
}

fn downsample_gaussian_2x(src: &[f32], w: usize, h: usize) -> (Vec<f32>, usize, usize) {
    let mut tmp = vec![0.0_f32; w * h];
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(w - 1);
            tmp[row + x] = 0.25 * src[row + xm] + 0.5 * src[row + x] + 0.25 * src[row + xp];
        }
    }
    let nw = (w / 2).max(1);
    let nh = (h / 2).max(1);
    let mut out = vec![0.0_f32; nw * nh];
    for ny in 0..nh {
        let sy = (ny * 2).min(h - 1);
        let ym = sy.saturating_sub(1);
        let yp = (sy + 1).min(h - 1);
        for nx in 0..nw {
            let sx = (nx * 2).min(w - 1);
            out[ny * nw + nx] =
                0.25 * tmp[ym * w + sx] + 0.5 * tmp[sy * w + sx] + 0.25 * tmp[yp * w + sx];
        }
    }
    (out, nw, nh)
}

pub(crate) fn upsample_flow_2x(
    src: &[[f32; 2]],
    sw: usize,
    sh: usize,
    dw: usize,
    dh: usize,
) -> Vec<[f32; 2]> {
    let mut out = vec![[0.0_f32, 0.0_f32]; dw * dh];
    let sx_scale = sw as f32 / dw.max(1) as f32;
    let sy_scale = sh as f32 / dh.max(1) as f32;
    for y in 0..dh {
        let fy = ((y as f32 + 0.5) * sy_scale - 0.5).clamp(0.0, (sh.saturating_sub(1)) as f32);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(sh - 1);
        let wy = fy - y0 as f32;
        for x in 0..dw {
            let fx = ((x as f32 + 0.5) * sx_scale - 0.5).clamp(0.0, (sw.saturating_sub(1)) as f32);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(sw - 1);
            let wx = fx - x0 as f32;

            let f00 = src[y0 * sw + x0];
            let f10 = src[y0 * sw + x1];
            let f01 = src[y1 * sw + x0];
            let f11 = src[y1 * sw + x1];
            let u = ((f00[0] * (1.0 - wx) + f10[0] * wx) * (1.0 - wy)
                + (f01[0] * (1.0 - wx) + f11[0] * wx) * wy)
                * 2.0;
            let v = ((f00[1] * (1.0 - wx) + f10[1] * wx) * (1.0 - wy)
                + (f01[1] * (1.0 - wx) + f11[1] * wx) * wy)
                * 2.0;
            out[y * dw + x] = [u, v];
        }
    }
    out
}

pub(crate) fn refine_horn_schunck_level(
    luma_a: &[f32],
    luma_b: &[f32],
    w: usize,
    h: usize,
    flow: &mut [[f32; 2]],
    config: OpticalFlowConfig,
) {
    let n = w * h;
    let mut warped_b = vec![0.0_f32; n];
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let [u, v] = flow[idx];
            warped_b[idx] = sample_bilinear_luma(luma_b, w, h, x as f32 + u, y as f32 + v);
        }
    }

    let mut ix = vec![0.0_f32; n];
    let mut iy = vec![0.0_f32; n];
    let mut it = vec![0.0_f32; n];
    for y in 0..h {
        let ym = y.saturating_sub(1);
        let yp = (y + 1).min(h - 1);
        for x in 0..w {
            let xm = x.saturating_sub(1);
            let xp = (x + 1).min(w - 1);
            let idx = y * w + x;
            let a_dx = 0.5 * (luma_a[y * w + xp] - luma_a[y * w + xm]);
            let b_dx = 0.5 * (warped_b[y * w + xp] - warped_b[y * w + xm]);
            let a_dy = 0.5 * (luma_a[yp * w + x] - luma_a[ym * w + x]);
            let b_dy = 0.5 * (warped_b[yp * w + x] - warped_b[ym * w + x]);
            ix[idx] = 0.5 * (a_dx + b_dx);
            iy[idx] = 0.5 * (a_dy + b_dy);
            it[idx] = warped_b[idx] - luma_a[idx];
        }
    }

    let alpha_scaled = (config.alpha * 0.02).max(0.01);
    let alpha_sq = alpha_scaled * alpha_scaled;
    let mut du = vec![0.0_f32; n];
    let mut dv = vec![0.0_f32; n];
    let mut next_du = vec![0.0_f32; n];
    let mut next_dv = vec![0.0_f32; n];

    for _ in 0..config.iterations {
        for y in 0..h {
            let ym = y.saturating_sub(1);
            let yp = (y + 1).min(h - 1);
            for x in 0..w {
                let xm = x.saturating_sub(1);
                let xp = (x + 1).min(w - 1);
                let idx = y * w + x;
                let u_avg = (du[y * w + xm] + du[y * w + xp] + du[ym * w + x] + du[yp * w + x])
                    / 6.0
                    + (du[ym * w + xm] + du[ym * w + xp] + du[yp * w + xm] + du[yp * w + xp])
                        / 12.0;
                let v_avg = (dv[y * w + xm] + dv[y * w + xp] + dv[ym * w + x] + dv[yp * w + x])
                    / 6.0
                    + (dv[ym * w + xm] + dv[ym * w + xp] + dv[yp * w + xm] + dv[yp * w + xp])
                        / 12.0;

                let gx = ix[idx];
                let gy = iy[idx];
                let denom = alpha_sq + gx * gx + gy * gy;
                let factor = (gx * u_avg + gy * v_avg + it[idx]) / denom;
                next_du[idx] = u_avg - gx * factor;
                next_dv[idx] = v_avg - gy * factor;
            }
        }
        std::mem::swap(&mut du, &mut next_du);
        std::mem::swap(&mut dv, &mut next_dv);
    }

    let bound = config.max_flow_px;
    for idx in 0..n {
        flow[idx][0] = (flow[idx][0] + du[idx]).clamp(-bound, bound);
        flow[idx][1] = (flow[idx][1] + dv[idx]).clamp(-bound, bound);
    }
}

fn sample_bilinear_luma(img: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 {
    let cx = x.clamp(0.0, (w - 1) as f32);
    let cy = y.clamp(0.0, (h - 1) as f32);
    let x0 = cx.floor() as usize;
    let y0 = cy.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let wx = cx - x0 as f32;
    let wy = cy - y0 as f32;
    let top = img[y0 * w + x0] * (1.0 - wx) + img[y0 * w + x1] * wx;
    let bot = img[y1 * w + x0] * (1.0 - wx) + img[y1 * w + x1] * wx;
    top * (1.0 - wy) + bot * wy
}

pub(crate) fn sample_bilinear_rgba(rgba8: &[u8], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let cx = x.clamp(0.0, (w - 1) as f32);
    let cy = y.clamp(0.0, (h - 1) as f32);
    let x0 = cx.floor() as usize;
    let y0 = cy.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let wx = cx - x0 as f32;
    let wy = cy - y0 as f32;
    let c00 = read_rgba_f32(rgba8, (y0 * w + x0) * 4);
    let c10 = read_rgba_f32(rgba8, (y0 * w + x1) * 4);
    let c01 = read_rgba_f32(rgba8, (y1 * w + x0) * 4);
    let c11 = read_rgba_f32(rgba8, (y1 * w + x1) * 4);
    let top = mix_rgba(c00, c10, wx);
    let bot = mix_rgba(c01, c11, wx);
    mix_rgba(top, bot, wy)
}

pub(crate) fn read_rgba_f32(rgba8: &[u8], base: usize) -> [f32; 4] {
    [
        rgba8[base] as f32 / 255.0,
        rgba8[base + 1] as f32 / 255.0,
        rgba8[base + 2] as f32 / 255.0,
        rgba8[base + 3] as f32 / 255.0,
    ]
}

pub(crate) fn mix_rgba(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let inv = 1.0 - t;
    [
        a[0] * inv + b[0] * t,
        a[1] * inv + b[1] * t,
        a[2] * inv + b[2] * t,
        a[3] * inv + b[3] * t,
    ]
}

pub(crate) fn luma_rgb(rgba: [f32; 4]) -> f32 {
    0.2126 * rgba[0] + 0.7152 * rgba[1] + 0.0722 * rgba[2]
}

pub(crate) fn f32_to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}
