// SPDX-License-Identifier: Apache-2.0
//! Pure-Rust CPU reference math for CineFocus: temporal depth stabilization with
//! optical-flow backward warping and occlusion gating, physical Circle-of-Confusion
//! (CoC) computation, 3x3 Sobel depth-normal reconstruction, and GGX / Blinn-Phong
//! linear-light virtual relighting.

use std::f32::consts::PI;

use crate::cine_focus::CineFocusUniforms;

/// 12-tap Golden-Angle Vogel disk gather offsets matching `cine_focus.wgsl`.
pub(crate) const RING_OFFSETS: [[f32; 2]; 12] = [
    [0.204124, 0.0],
    [-0.260699, 0.238822],
    [0.039904, -0.454688],
    [0.328595, 0.428593],
    [-0.603011, -0.106664],
    [0.571225, -0.363367],
    [-0.191064, 0.710747],
    [-0.364379, -0.70159],
    [0.790557, 0.28871],
    [-0.822442, 0.339492],
    [0.396472, -0.847237],
    [0.292982, 0.934074],
];

/// Temporal depth stabilization summary for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DepthStabStats {
    /// Stabilized depth field (`width * height`, normalized `[0.0, 1.0]`).
    pub occluded_pixels: usize,
    /// Mean absolute depth delta between raw input and stabilized output.
    pub mean_abs_delta: f32,
}

/// Stabilize `depth_curr` against `depth_prev` via optional optical-flow backward
/// warp, forward-backward occlusion gating, and EMA smoothing.
pub(crate) fn stabilize_depth_temporal(
    depth_curr: &[f32],
    depth_prev: Option<&[f32]>,
    flow_px: Option<&[[f32; 2]]>,
    width: usize,
    height: usize,
    uniforms: &CineFocusUniforms,
    out_depth: &mut [f32],
) -> DepthStabStats {
    let pixel_count = width * height;
    let scene_cut_reset = (uniforms.flags & 2) != 0;
    if scene_cut_reset || depth_prev.is_none() {
        for i in 0..pixel_count {
            out_depth[i] = depth_curr[i].clamp(0.0, 1.0);
        }
        return DepthStabStats {
            occluded_pixels: if scene_cut_reset { pixel_count } else { 0 },
            mean_abs_delta: 0.0,
        };
    }

    let prev = match depth_prev {
        Some(p) => p,
        None => return DepthStabStats {
            occluded_pixels: 0,
            mean_abs_delta: 0.0,
        },
    };
    let alpha = uniforms.depth_ema_alpha;
    let occ_thresh = uniforms.occlusion_thresh;
    let max_flow = uniforms.max_flow_px;

    let mut occluded_pixels = 0usize;
    let mut delta_sum = 0.0_f64;

    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            let z_curr = depth_curr[idx].clamp(0.0, 1.0);
            let (dx, dy) = match flow_px {
                Some(mv) => (
                    mv[idx][0].clamp(-max_flow, max_flow),
                    mv[idx][1].clamp(-max_flow, max_flow),
                ),
                None => (0.0, 0.0),
            };
            let px = x as f32 - dx;
            let py = y as f32 - dy;
            if px < 0.0 || py < 0.0 || px >= width as f32 || py >= height as f32 {
                out_depth[idx] = z_curr;
                occluded_pixels += 1;
                continue;
            }
            let ix = (px.round() as isize).clamp(0, width as isize - 1) as usize;
            let iy = (py.round() as isize).clamp(0, height as isize - 1) as usize;
            let z_prev = prev[iy * width + ix].clamp(0.0, 1.0);
            if (z_curr - z_prev).abs() > occ_thresh {
                out_depth[idx] = z_curr;
                occluded_pixels += 1;
            } else {
                let z_stab = z_prev * (1.0 - alpha) + z_curr * alpha;
                out_depth[idx] = z_stab;
                delta_sum += f64::from((z_stab - z_curr).abs());
            }
        }
    }

    let mean_abs_delta = if pixel_count > 0 {
        (delta_sum / pixel_count as f64) as f32
    } else {
        0.0
    };
    DepthStabStats {
        occluded_pixels,
        mean_abs_delta,
    }
}

/// Compute physical Circle-of-Confusion radius in pixels matching `cine_focus.wgsl`.
#[inline]
pub(crate) fn compute_physical_coc_px(z: f32, uniforms: &CineFocusUniforms) -> f32 {
    if uniforms.aperture_fstop >= 32.0 || uniforms.max_coc_px <= 0.0 {
        return 0.0;
    }
    let raw = ((z - uniforms.focus_depth).abs() * uniforms.focal_length_mm)
        / uniforms.aperture_fstop.max(0.7);
    (raw * 0.25).clamp(0.0, uniforms.max_coc_px)
}

#[inline]
fn sample_depth_clamped(depth: &[f32], x: isize, y: isize, w: usize, h: usize) -> f32 {
    let cx = x.clamp(0, w as isize - 1) as usize;
    let cy = y.clamp(0, h as isize - 1) as usize;
    depth[cy * w + cx]
}

/// Compute unit surface normal from 3x3 Sobel gradients of the stabilized depth field.
pub(crate) fn sobel_depth_normal(
    depth: &[f32],
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    depth_scale: f32,
) -> [f32; 3] {
    let xi = x as isize;
    let yi = y as isize;
    let z_tl = sample_depth_clamped(depth, xi - 1, yi - 1, w, h);
    let z_tc = sample_depth_clamped(depth, xi, yi - 1, w, h);
    let z_tr = sample_depth_clamped(depth, xi + 1, yi - 1, w, h);
    let z_ml = sample_depth_clamped(depth, xi - 1, yi, w, h);
    let z_mr = sample_depth_clamped(depth, xi + 1, yi, w, h);
    let z_bl = sample_depth_clamped(depth, xi - 1, yi + 1, w, h);
    let z_bc = sample_depth_clamped(depth, xi, yi + 1, w, h);
    let z_br = sample_depth_clamped(depth, xi + 1, yi + 1, w, h);

    let gx = (-z_tl + z_tr - 2.0 * z_ml + 2.0 * z_mr - z_bl + z_br) * 0.25 * depth_scale;
    let gy = (-z_tl - 2.0 * z_tc - z_tr + z_bl + 2.0 * z_bc + z_br) * 0.25 * depth_scale;
    normalize3([-gx, -gy, 1.0])
}

/// Evaluate linear-light directional key-light (GGX or Blinn-Phong) + rim-light rig.
pub(crate) fn eval_virtual_relight_linear(
    base_lin: [f32; 3],
    normal: [f32; 3],
    uniforms: &CineFocusUniforms,
) -> [f32; 3] {
    let relight_intensity = uniforms.light_color_intensity[3].clamp(0.0, 2.0);
    if relight_intensity <= 0.0 {
        return base_lin;
    }
    let v = [0.0_f32, 0.0, 1.0];
    let l = normalize3([
        uniforms.light_dir[0],
        uniforms.light_dir[1],
        uniforms.light_dir[2],
    ]);
    let h = normalize3([l[0] + v[0], l[1] + v[1], l[2] + v[2]]);

    let n_dot_l = dot3(normal, l).max(0.0);
    let n_dot_v = dot3(normal, v).clamp(1e-4, 1.0);
    let n_dot_h = dot3(normal, h).max(0.0);

    let spec = if uniforms.light_dir[3] < 0.5 {
        let alpha = uniforms.roughness * uniforms.roughness;
        let a2 = alpha * alpha;
        let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
        let d_term = a2 / (PI * denom * denom).max(1e-4);
        let k_term = (uniforms.roughness + 1.0) * (uniforms.roughness + 1.0) / 8.0;
        let g_l = n_dot_l / (n_dot_l * (1.0 - k_term) + k_term).max(1e-4);
        let g_v = n_dot_v / (n_dot_v * (1.0 - k_term) + k_term).max(1e-4);
        let h_dot_v = dot3(h, v).max(0.0);
        let f_term = 0.04 + 0.96 * (1.0 - h_dot_v).powi(5);
        (d_term * g_l * g_v * f_term) / (4.0 * n_dot_l * n_dot_v).max(1e-4)
    } else {
        n_dot_h.powf(uniforms.specular_power.max(1.0)) * 0.25
    };

    let rim = (1.0 - n_dot_v).powf(2.5) * uniforms.rim_intensity;
    let light_gain = n_dot_l + spec + rim;
    let mut out = [0.0_f32; 3];
    for c in 0..3 {
        let lit = base_lin[c]
            * (uniforms.ambient_intensity + uniforms.light_color_intensity[c] * light_gain);
        out[c] = base_lin[c] * (1.0 - relight_intensity) + lit * relight_intensity;
    }
    out
}

#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= 1e-6 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
