// SPDX-License-Identifier: Apache-2.0

//! Brown-Conrady radial (`k1, k2, k3`) + tangential (`p1, p2`) lens distortion /
//! undistortion CPU oracle, Gauss-Newton inverse solver, binary-search
//! `auto_crop_black_borders` FOV zoom solver, and `naga`-validated WGSL shader.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::lens_distortion_math::{
    border_is_in_bounds, check_range, forward_distort_f32, forward_distort_unchecked,
    inverse_undistort_checked, inverse_undistort_f32, map_norm_for_mode,
    measure_probe_roundtrip_error, sample_bilinear_rgba8,
};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL compute shader for Brown-Conrady lens distortion/undistortion.
pub const LENS_DISTORTION_WGSL: &str = include_str!("wgsl/lens_distortion.wgsl");

/// Maximum supported image dimension (width or height) in pixels.
pub const MAX_LENS_DISTORTION_DIM: u32 = 8192;
/// Maximum absolute radial distortion coefficient (`k1`, `k2`, `k3`).
pub const MAX_RADIAL_COEFF: f64 = 1.5;
/// Maximum absolute tangential distortion coefficient (`p1`, `p2`).
pub const MAX_TANGENTIAL_COEFF: f64 = 0.5;
/// Minimum valid normalized focal scale (`fx`, `fy`).
pub const MIN_FOCAL_SCALE: f64 = 0.1;
/// Maximum valid normalized focal scale (`fx`, `fy`).
pub const MAX_FOCAL_SCALE: f64 = 10.0;
/// Minimum valid principal point coordinate (`cx`, `cy`).
pub const MIN_PRINCIPAL_POINT: f64 = 0.1;
/// Maximum valid principal point coordinate (`cx`, `cy`).
pub const MAX_PRINCIPAL_POINT: f64 = 0.9;
/// Minimum manual zoom factor.
pub const MIN_LENS_ZOOM: f64 = 0.25;
/// Maximum manual or auto-crop zoom factor.
pub const MAX_LENS_ZOOM: f64 = 4.0;
/// Maximum Gauss-Newton iterations for inverse undistortion.
pub const MAX_UNDISTORT_ITERATIONS: usize = 24;
/// Convergence tolerance for inverse undistortion normalized coordinates.
pub const UNDISTORT_CONVERGENCE_TOL: f64 = 1e-7;

/// Operating mode for the Brown-Conrady lens warp pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LensDistortionMode {
    /// Remove lens distortion from a distorted source image.
    #[default]
    Undistort,
    /// Apply lens distortion to a rectilinear source image.
    Distort,
}

/// Out-of-bounds sampling policy when mapped coordinates fall outside `[0, 1]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LensBorderMode {
    /// Fill out-of-bounds pixels with opaque black `(0, 0, 0, 255)`.
    #[default]
    Black,
    /// Clamp out-of-bounds coordinates to the nearest edge pixel.
    ClampEdge,
}

/// Brown-Conrady camera distortion model parameters and warp options.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LensDistortionParams {
    /// Primary radial distortion coefficient (`k1`; negative = barrel, positive = pincushion).
    pub k1: f64,
    /// Secondary radial distortion coefficient (`k2`).
    pub k2: f64,
    /// Tertiary radial distortion coefficient (`k3`).
    pub k3: f64,
    /// First tangential (decentering) distortion coefficient (`p1`).
    pub p1: f64,
    /// Second tangential (decentering) distortion coefficient (`p2`).
    pub p2: f64,
    /// Horizontal normalized focal scale (default `0.5` maps `[0, 1]` UV to `[-1, 1]`).
    pub fx: f64,
    /// Vertical normalized focal scale (default `0.5` maps `[0, 1]` UV to `[-1, 1]`).
    pub fy: f64,
    /// Horizontal normalized optical center in `[0.1, 0.9]` (default `0.5`).
    pub cx: f64,
    /// Vertical normalized optical center in `[0.1, 0.9]` (default `0.5`).
    pub cy: f64,
    /// Manual FOV zoom multiplier in `[0.25, 4.0]` (default `1.0`).
    pub zoom: f64,
    /// Undistort (rectify) or distort (synthesize) mode.
    pub mode: LensDistortionMode,
    /// Sampling policy for pixels outside the source frame.
    pub border_mode: LensBorderMode,
    /// Automatically solve minimum zoom to eliminate out-of-bounds black borders.
    pub auto_crop_black_borders: bool,
}

impl Default for LensDistortionParams {
    fn default() -> Self {
        Self {
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            p1: 0.0,
            p2: 0.0,
            fx: 0.5,
            fy: 0.5,
            cx: 0.5,
            cy: 0.5,
            zoom: 1.0,
            mode: LensDistortionMode::Undistort,
            border_mode: LensBorderMode::Black,
            auto_crop_black_borders: false,
        }
    }
}

impl LensDistortionParams {
    /// Validates all Brown-Conrady parameters, failing closed on NaN, ±Inf, or out-of-bounds values.
    pub fn validate(&self) -> ShaderResult<()> {
        check_range("k1", self.k1, -MAX_RADIAL_COEFF, MAX_RADIAL_COEFF)?;
        check_range("k2", self.k2, -MAX_RADIAL_COEFF, MAX_RADIAL_COEFF)?;
        check_range("k3", self.k3, -MAX_RADIAL_COEFF, MAX_RADIAL_COEFF)?;
        check_range("p1", self.p1, -MAX_TANGENTIAL_COEFF, MAX_TANGENTIAL_COEFF)?;
        check_range("p2", self.p2, -MAX_TANGENTIAL_COEFF, MAX_TANGENTIAL_COEFF)?;
        check_range("fx", self.fx, MIN_FOCAL_SCALE, MAX_FOCAL_SCALE)?;
        check_range("fy", self.fy, MIN_FOCAL_SCALE, MAX_FOCAL_SCALE)?;
        check_range("cx", self.cx, MIN_PRINCIPAL_POINT, MAX_PRINCIPAL_POINT)?;
        check_range("cy", self.cy, MIN_PRINCIPAL_POINT, MAX_PRINCIPAL_POINT)?;
        check_range("zoom", self.zoom, MIN_LENS_ZOOM, MAX_LENS_ZOOM)?;
        Ok(())
    }

    /// Converts validated parameters into WGSL-compatible `f32`/`u32` uniform fields.
    pub fn to_wgsl_uniforms(&self, effective_zoom: f64) -> LensDistortionWgslUniforms {
        LensDistortionWgslUniforms {
            k1: self.k1 as f32,
            k2: self.k2 as f32,
            k3: self.k3 as f32,
            p1: self.p1 as f32,
            p2: self.p2 as f32,
            fx: self.fx as f32,
            fy: self.fy as f32,
            cx: self.cx as f32,
            cy: self.cy as f32,
            zoom: effective_zoom as f32,
            mode: match self.mode {
                LensDistortionMode::Undistort => 0,
                LensDistortionMode::Distort => 1,
            },
            border_mode: match self.border_mode {
                LensBorderMode::Black => 0,
                LensBorderMode::ClampEdge => 1,
            },
        }
    }
}

/// Packed `f32`/`u32` uniform layout matching `LensDistortionUniforms` in WGSL.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LensDistortionWgslUniforms {
    /// Radial `k1`.
    pub k1: f32,
    /// Radial `k2`.
    pub k2: f32,
    /// Radial `k3`.
    pub k3: f32,
    /// Tangential `p1`.
    pub p1: f32,
    /// Tangential `p2`.
    pub p2: f32,
    /// Horizontal focal scale.
    pub fx: f32,
    /// Vertical focal scale.
    pub fy: f32,
    /// Horizontal optical center.
    pub cx: f32,
    /// Vertical optical center.
    pub cy: f32,
    /// Effective zoom multiplier.
    pub zoom: f32,
    /// `0` = Undistort, `1` = Distort.
    pub mode: u32,
    /// `0` = Black border, `1` = ClampEdge.
    pub border_mode: u32,
}

/// Diagnostics and metrics returned by a Brown-Conrady lens warp pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LensDistortionReport {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Operating mode executed.
    pub mode: LensDistortionMode,
    /// Effective zoom factor applied (manual or auto-crop solved).
    pub effective_zoom: f64,
    /// Maximum roundtrip coordinate residual measured at representative sensor points.
    pub max_roundtrip_error: f64,
    /// Count of output pixels whose source coordinates fell outside `[0, 1]`.
    pub out_of_bounds_pixels: u64,
    /// Fraction of output pixels sourced from within `[0, 1]` (`0.0..=1.0`).
    pub valid_pixel_ratio: f64,
    /// Whether `auto_crop_black_borders` was active.
    pub auto_crop_applied: bool,
}

/// Validates the embedded `lens_distortion.wgsl` compute shader through `naga`.
pub fn validate_lens_distortion_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("lens_distortion", LENS_DISTORTION_WGSL)
}

/// Applies the forward Brown-Conrady distortion model to normalized coordinates `(x, y)`.
pub fn brown_conrady_distort_norm(
    xy: [f64; 2],
    params: &LensDistortionParams,
) -> ShaderResult<[f64; 2]> {
    params.validate()?;
    if !xy[0].is_finite() || !xy[1].is_finite() {
        return Err(ShaderError::InvalidUniform {
            field: "xy",
            reason: "normalized coordinates must be finite".to_string(),
        });
    }
    Ok(forward_distort_unchecked(xy, params))
}

/// Inverts the Brown-Conrady distortion model via 2D Gauss-Newton iteration.
///
/// Fails closed if the Jacobian becomes singular, iterates diverge, or residual exceeds `1e-4`.
pub fn brown_conrady_undistort_norm(
    xy_distorted: [f64; 2],
    params: &LensDistortionParams,
) -> ShaderResult<[f64; 2]> {
    params.validate()?;
    if !xy_distorted[0].is_finite() || !xy_distorted[1].is_finite() {
        return Err(ShaderError::InvalidUniform {
            field: "xy_distorted",
            reason: "distorted coordinates must be finite".to_string(),
        });
    }
    inverse_undistort_checked(xy_distorted, params)
}

/// Solves the minimum FOV zoom multiplier (`>= params.zoom`) so all output frame border
/// samples map strictly inside `[0.0, 1.0] x [0.0, 1.0]` with no black borders.
pub fn solve_auto_crop_zoom(params: &LensDistortionParams) -> ShaderResult<f64> {
    params.validate()?;
    let min_z = params.zoom.max(1.0);
    if border_is_in_bounds(params, min_z)? {
        return Ok(min_z);
    }
    if !border_is_in_bounds(params, MAX_LENS_ZOOM)? {
        return Ok(MAX_LENS_ZOOM);
    }

    let mut lo = min_z;
    let mut hi = MAX_LENS_ZOOM;
    for _ in 0..32 {
        let mid = 0.5 * (lo + hi);
        if border_is_in_bounds(params, mid)? {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok((hi + 1e-4).min(MAX_LENS_ZOOM))
}

/// Executes the Brown-Conrady lens warp on an RGBA8 image buffer with bilinear resampling.
pub fn apply_lens_distortion_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    params: &LensDistortionParams,
) -> ShaderResult<(Vec<u8>, LensDistortionReport)> {
    params.validate()?;
    let expected_len = validate_rgba_dims(rgba, width, height)?;

    let effective_zoom = if params.auto_crop_black_borders {
        solve_auto_crop_zoom(params)?
    } else {
        params.zoom
    };

    let mut out = vec![0u8; expected_len];
    let mut out_of_bounds_pixels = 0u64;
    let wf = f64::from(width);
    let hf = f64::from(height);
    let inv_zoom = 1.0 / effective_zoom;

    for py in 0..height {
        let v = (f64::from(py) + 0.5) / hf;
        let ny = ((v - params.cy) / params.fy) * inv_zoom;
        for px in 0..width {
            let u = (f64::from(px) + 0.5) / wf;
            let nx = ((u - params.cx) / params.fx) * inv_zoom;
            let mapped = map_norm_for_mode([nx, ny], params)?;
            let su = mapped[0] * params.fx + params.cx;
            let sv = mapped[1] * params.fy + params.cy;
            let in_bounds = (0.0..=1.0).contains(&su) && (0.0..=1.0).contains(&sv);
            if !in_bounds {
                out_of_bounds_pixels += 1;
            }
            let pixel = if !in_bounds && params.border_mode == LensBorderMode::Black {
                [0, 0, 0, 255]
            } else {
                sample_bilinear_rgba8(rgba, width, height, su.clamp(0.0, 1.0), sv.clamp(0.0, 1.0))
            };
            let idx = ((py as usize) * (width as usize) + (px as usize)) * 4;
            out[idx..idx + 4].copy_from_slice(&pixel);
        }
    }

    let max_roundtrip_error = measure_probe_roundtrip_error(params)?;
    let total_pixels = u64::from(width) * u64::from(height);
    let valid_pixel_ratio =
        (total_pixels.saturating_sub(out_of_bounds_pixels)) as f64 / (total_pixels as f64);

    let report = LensDistortionReport {
        width,
        height,
        mode: params.mode,
        effective_zoom,
        max_roundtrip_error,
        out_of_bounds_pixels,
        valid_pixel_ratio,
        auto_crop_applied: params.auto_crop_black_borders,
    };
    Ok((out, report))
}

/// CPU `f32` parity evaluator mirroring `lens_distortion.wgsl` arithmetic for `<= 1` LSB checks.
pub fn apply_lens_distortion_wgsl_parity_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    params: &LensDistortionParams,
) -> ShaderResult<Vec<u8>> {
    params.validate()?;
    let expected_len = validate_rgba_dims(rgba, width, height)?;
    let effective_zoom = if params.auto_crop_black_borders {
        solve_auto_crop_zoom(params)?
    } else {
        params.zoom
    };
    let u = params.to_wgsl_uniforms(effective_zoom);

    let mut out = vec![0u8; expected_len];
    let inv_zoom = 1.0_f32 / u.zoom.max(0.25);
    for py in 0..height {
        let vf = (py as f32 + 0.5) / height as f32;
        for px in 0..width {
            let uf = (px as f32 + 0.5) / width as f32;
            let nx = ((uf - u.cx) / u.fx.max(0.1)) * inv_zoom;
            let ny = ((vf - u.cy) / u.fy.max(0.1)) * inv_zoom;
            let mapped = if u.mode == 0 {
                forward_distort_f32([nx, ny], &u)
            } else {
                inverse_undistort_f32([nx, ny], &u)
            };
            let su = mapped[0] * u.fx + u.cx;
            let sv = mapped[1] * u.fy + u.cy;
            let in_bounds = (0.0..=1.0).contains(&su) && (0.0..=1.0).contains(&sv);
            let pixel = if !in_bounds && u.border_mode == 0 {
                [0, 0, 0, 255]
            } else {
                sample_bilinear_rgba8(
                    rgba,
                    width,
                    height,
                    f64::from(su.clamp(0.0, 1.0)),
                    f64::from(sv.clamp(0.0, 1.0)),
                )
            };
            let idx = ((py as usize) * (width as usize) + (px as usize)) * 4;
            out[idx..idx + 4].copy_from_slice(&pixel);
        }
    }
    Ok(out)
}

fn validate_rgba_dims(rgba: &[u8], width: u32, height: u32) -> ShaderResult<usize> {
    if width == 0 || height == 0 || width > MAX_LENS_DISTORTION_DIM || height > MAX_LENS_DISTORTION_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("dimensions {width}x{height} out of range 1..={MAX_LENS_DISTORTION_DIM}"),
        });
    }
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "pixel buffer byte size overflow".to_string(),
        })?;
    if rgba.len() != expected_len {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("expected {expected_len} RGBA8 bytes, got {}", rgba.len()),
        });
    }
    Ok(expected_len)
}
