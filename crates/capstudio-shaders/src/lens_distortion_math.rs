// SPDX-License-Identifier: Apache-2.0

//! Low-level Brown-Conrady `f64`/`f32` distortion math, Gauss-Newton inverse
//! solver helpers, border sampling, and bilinear RGBA8 resampling.

use crate::error::{ShaderError, ShaderResult};
use crate::lens_distortion::{
    LensDistortionMode, LensDistortionParams, LensDistortionWgslUniforms,
    MAX_UNDISTORT_ITERATIONS, UNDISTORT_CONVERGENCE_TOL,
};

pub(crate) fn check_range(field: &'static str, value: f64, min: f64, max: f64) -> ShaderResult<()> {
    if !value.is_finite() || value < min || value > max {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("must be finite and in [{min}, {max}], got {value}"),
        });
    }
    Ok(())
}

#[inline]
pub(crate) fn forward_distort_unchecked(xy: [f64; 2], params: &LensDistortionParams) -> [f64; 2] {
    let x = xy[0];
    let y = xy[1];
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let radial = 1.0 + params.k1 * r2 + params.k2 * r4 + params.k3 * r6;
    let two_xy = 2.0 * x * y;
    let xd = x * radial + params.p1 * two_xy + params.p2 * (r2 + 2.0 * x * x);
    let yd = y * radial + params.p1 * (r2 + 2.0 * y * y) + params.p2 * two_xy;
    [xd, yd]
}

pub(crate) fn inverse_undistort_checked(
    xy_distorted: [f64; 2],
    params: &LensDistortionParams,
) -> ShaderResult<[f64; 2]> {
    let mut x = xy_distorted[0];
    let mut y = xy_distorted[1];

    for _ in 0..MAX_UNDISTORT_ITERATIONS {
        let r2 = x * x + y * y;
        if !r2.is_finite() || r2 > 64.0 {
            return Err(ShaderError::InvalidUniform {
                field: "k1/k2/k3",
                reason: "undistort solver diverged for supplied distortion coefficients".to_string(),
            });
        }
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let radial = 1.0 + params.k1 * r2 + params.k2 * r4 + params.k3 * r6;
        if !radial.is_finite() || radial <= 0.05 {
            return Err(ShaderError::InvalidUniform {
                field: "k1/k2/k3",
                reason: "non-invertible barrel fold-over encountered during undistort".to_string(),
            });
        }
        let drad_dr2 = params.k1 + 2.0 * params.k2 * r2 + 3.0 * params.k3 * r4;
        let two_xy = 2.0 * x * y;

        let fx_val = x * radial + params.p1 * two_xy + params.p2 * (r2 + 2.0 * x * x) - xy_distorted[0];
        let fy_val = y * radial + params.p1 * (r2 + 2.0 * y * y) + params.p2 * two_xy - xy_distorted[1];

        if fx_val * fx_val + fy_val * fy_val <= UNDISTORT_CONVERGENCE_TOL * UNDISTORT_CONVERGENCE_TOL {
            return Ok([x, y]);
        }

        let j00 = radial + 2.0 * x * x * drad_dr2 + 2.0 * params.p1 * y + 6.0 * params.p2 * x;
        let j01 = 2.0 * x * y * drad_dr2 + 2.0 * params.p1 * x + 2.0 * params.p2 * y;
        let j11 = radial + 2.0 * y * y * drad_dr2 + 6.0 * params.p1 * y + 2.0 * params.p2 * x;

        let det = j00 * j11 - j01 * j01;
        if !det.is_finite() || det <= 1e-10 {
            return Err(ShaderError::InvalidUniform {
                field: "k1/k2/k3",
                reason: "singular or orientation-reversing Jacobian during Brown-Conrady inversion"
                    .to_string(),
            });
        }

        let inv_det = 1.0 / det;
        x -= (j11 * fx_val - j01 * fy_val) * inv_det;
        y -= (-j01 * fx_val + j00 * fy_val) * inv_det;
    }

    let r2 = x * x + y * y;
    let radial = 1.0 + params.k1 * r2 + params.k2 * r2 * r2 + params.k3 * r2 * r2 * r2;
    let check = forward_distort_unchecked([x, y], params);
    let err = ((check[0] - xy_distorted[0]).powi(2) + (check[1] - xy_distorted[1]).powi(2)).sqrt();
    if !err.is_finite() || err > 1e-4 || !radial.is_finite() || radial <= 0.05 {
        return Err(ShaderError::InvalidUniform {
            field: "k1/k2/k3",
            reason: format!("Brown-Conrady undistort failed to converge (residual={err:.3e})"),
        });
    }
    Ok([x, y])
}

pub(crate) fn map_norm_for_mode(
    norm: [f64; 2],
    params: &LensDistortionParams,
) -> ShaderResult<[f64; 2]> {
    match params.mode {
        LensDistortionMode::Undistort => Ok(forward_distort_unchecked(norm, params)),
        LensDistortionMode::Distort => inverse_undistort_checked(norm, params),
    }
}

pub(crate) fn border_is_in_bounds(params: &LensDistortionParams, zoom: f64) -> ShaderResult<bool> {
    const SAMPLES_PER_EDGE: usize = 48;
    let inv_zoom = 1.0 / zoom;
    for i in 0..=SAMPLES_PER_EDGE {
        let t = (i as f64) / (SAMPLES_PER_EDGE as f64);
        let edges = [[t, 0.0], [t, 1.0], [0.0, t], [1.0, t]];
        for [u, v] in edges {
            let nx = ((u - params.cx) / params.fx) * inv_zoom;
            let ny = ((v - params.cy) / params.fy) * inv_zoom;
            let Ok(mapped) = map_norm_for_mode([nx, ny], params) else {
                return Ok(false);
            };
            let su = mapped[0] * params.fx + params.cx;
            let sv = mapped[1] * params.fy + params.cy;
            if !(0.0..=1.0).contains(&su) || !(0.0..=1.0).contains(&sv) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

pub(crate) fn measure_probe_roundtrip_error(params: &LensDistortionParams) -> ShaderResult<f64> {
    const PROBES: [[f64; 2]; 5] = [
        [0.0, 0.0],
        [0.35, 0.25],
        [-0.4, 0.3],
        [0.5, -0.45],
        [-0.55, -0.5],
    ];
    let mut max_err = 0.0_f64;
    for p in PROBES {
        let d = forward_distort_unchecked(p, params);
        let u = inverse_undistort_checked(d, params)?;
        let err = ((u[0] - p[0]).powi(2) + (u[1] - p[1]).powi(2)).sqrt();
        if err > max_err {
            max_err = err;
        }
    }
    Ok(max_err)
}

pub(crate) fn sample_bilinear_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    u: f64,
    v: f64,
) -> [u8; 4] {
    let w = width as usize;
    let h = height as usize;
    let max_xf = (w.saturating_sub(1)) as f64;
    let max_yf = (h.saturating_sub(1)) as f64;
    let px = (u * (w as f64) - 0.5).clamp(0.0, max_xf);
    let py = (v * (h as f64) - 0.5).clamp(0.0, max_yf);

    let x0 = (px.floor() as usize).min(w - 1);
    let y0 = (py.floor() as usize).min(h - 1);
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);

    let fx = (px - px.floor()).clamp(0.0, 1.0);
    let fy = (py - py.floor()).clamp(0.0, 1.0);

    let i00 = (y0 * w + x0) * 4;
    let i10 = (y0 * w + x1) * 4;
    let i01 = (y1 * w + x0) * 4;
    let i11 = (y1 * w + x1) * 4;

    let mut out = [0u8; 4];
    for c in 0..4 {
        let c00 = f64::from(rgba[i00 + c]);
        let c10 = f64::from(rgba[i10 + c]);
        let c01 = f64::from(rgba[i01 + c]);
        let c11 = f64::from(rgba[i11 + c]);
        let top = c00 + (c10 - c00) * fx;
        let bot = c01 + (c11 - c01) * fx;
        out[c] = (top + (bot - top) * fy).round().clamp(0.0, 255.0) as u8;
    }
    out
}

#[inline]
pub(crate) fn forward_distort_f32(xy: [f32; 2], u: &LensDistortionWgslUniforms) -> [f32; 2] {
    let x = xy[0];
    let y = xy[1];
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let radial = 1.0 + u.k1 * r2 + u.k2 * r4 + u.k3 * r6;
    let two_xy = 2.0 * x * y;
    [
        x * radial + u.p1 * two_xy + u.p2 * (r2 + 2.0 * x * x),
        y * radial + u.p1 * (r2 + 2.0 * y * y) + u.p2 * two_xy,
    ]
}

pub(crate) fn inverse_undistort_f32(target: [f32; 2], u: &LensDistortionWgslUniforms) -> [f32; 2] {
    let mut x = target[0];
    let mut y = target[1];
    for _ in 0..12 {
        let r2 = x * x + y * y;
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let radial = 1.0 + u.k1 * r2 + u.k2 * r4 + u.k3 * r6;
        let drad_dr2 = u.k1 + 2.0 * u.k2 * r2 + 3.0 * u.k3 * r4;
        let two_xy = 2.0 * x * y;
        let fx_val = x * radial + u.p1 * two_xy + u.p2 * (r2 + 2.0 * x * x) - target[0];
        let fy_val = y * radial + u.p1 * (r2 + 2.0 * y * y) + u.p2 * two_xy - target[1];
        if fx_val * fx_val + fy_val * fy_val < 1e-12 {
            break;
        }
        let j00 = radial + 2.0 * x * x * drad_dr2 + 2.0 * u.p1 * y + 6.0 * u.p2 * x;
        let j01 = 2.0 * x * y * drad_dr2 + 2.0 * u.p1 * x + 2.0 * u.p2 * y;
        let j11 = radial + 2.0 * y * y * drad_dr2 + 6.0 * u.p1 * y + 2.0 * u.p2 * x;
        let det = j00 * j11 - j01 * j01;
        if det <= 1e-10 || radial <= 0.05 {
            break;
        }
        let inv_det = 1.0 / det;
        x -= (j11 * fx_val - j01 * fy_val) * inv_det;
        y -= (-j01 * fx_val + j00 * fy_val) * inv_det;
    }
    [x, y]
}
