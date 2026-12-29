// SPDX-License-Identifier: Apache-2.0

//! 2.5D parallax camera projection, near-plane culling, Circle-of-Confusion (CoC)
//! separable box blur for out-of-focus planes, back-to-front alpha-over compositing,
//! and WGSL shader validation.

use capstudio_shaders::validate_wgsl_source;
use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};

/// Maximum permitted output or layer dimension in pixels.
pub const MAX_PARALLAX_DIM: u32 = 4_096;

/// Minimum relative depth in front of the camera before a plane is culled.
pub const NEAR_PLANE_CULL_EPS: f32 = 0.05;

/// Maximum CoC blur radius in pixels for CPU reference compositing.
pub const MAX_COC_BLUR_RADIUS_PX: f32 = 12.0;

/// Embedded WGSL compute shader source for 2.5D parallax camera compositing.
pub const PARALLAX_25D_CAMERA_WGSL: &str = include_str!("wgsl/parallax_25d_camera.wgsl");

/// Virtual 2.5D parallax camera parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParallaxCamera25D {
    /// Horizontal camera translation offset in normalized frame units.
    pub offset_x: f32,
    /// Vertical camera translation offset in normalized frame units.
    pub offset_y: f32,
    /// Forward/backward camera dolly position along the Z axis.
    pub dolly_z: f32,
    /// Virtual lens focal length in millimeters (must be positive).
    pub focal_length_mm: f32,
    /// Distance to the in-focus plane along the Z axis (world space).
    pub focus_distance: f32,
    /// Aperture CoC blur scaling factor (`>= 0.0`, `0.0` disables depth-of-field blur).
    pub aperture_strength: f32,
}

impl Default for ParallaxCamera25D {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            dolly_z: 0.0,
            focal_length_mm: 50.0,
            focus_distance: 2.0,
            aperture_strength: 0.0,
        }
    }
}

impl ParallaxCamera25D {
    /// Validates that every camera parameter is finite and within physical bounds.
    pub fn validate(&self) -> RenderResult<()> {
        let fields = [
            ("offset_x", self.offset_x),
            ("offset_y", self.offset_y),
            ("dolly_z", self.dolly_z),
            ("focal_length_mm", self.focal_length_mm),
            ("focus_distance", self.focus_distance),
            ("aperture_strength", self.aperture_strength),
        ];
        for (name, val) in fields {
            if !val.is_finite() {
                return Err(RenderError::InvalidArgument(format!(
                    "camera parameter `{name}` must be finite, got {val}"
                )));
            }
        }
        if self.focal_length_mm <= 0.0 {
            return Err(RenderError::InvalidArgument(format!(
                "focal_length_mm must be positive, got {}",
                self.focal_length_mm
            )));
        }
        if self.aperture_strength < 0.0 {
            return Err(RenderError::InvalidArgument(format!(
                "aperture_strength must be non-negative, got {}",
                self.aperture_strength
            )));
        }
        Ok(())
    }
}

/// Geometry and depth specification for a single 2.5D parallax layer plane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParallaxLayerSpec {
    /// Stable identifier for diagnostics and error reporting.
    pub layer_id: String,
    /// World-space depth along the Z axis (larger values are farther from camera).
    pub z_depth: f32,
    /// Layer opacity multiplier in `0.0..=1.0`.
    pub opacity: f32,
    /// Source layer width in pixels (`1..=4096`).
    pub width: u32,
    /// Source layer height in pixels (`1..=4096`).
    pub height: u32,
}

impl ParallaxLayerSpec {
    /// Validates depth, opacity, dimensions, and backing `RGBA8` byte length.
    pub fn validate(&self, pixel_len: usize) -> RenderResult<()> {
        if !self.z_depth.is_finite() {
            return Err(RenderError::InvalidLayer {
                layer_id: self.layer_id.clone(),
                reason: format!("z_depth must be finite, got {}", self.z_depth),
            });
        }
        if !self.opacity.is_finite() || !(0.0..=1.0).contains(&self.opacity) {
            return Err(RenderError::InvalidLayer {
                layer_id: self.layer_id.clone(),
                reason: format!("opacity {} must be finite and within 0.0..=1.0", self.opacity),
            });
        }
        let expected = validate_dims(self.width, self.height)?;
        if pixel_len != expected {
            return Err(RenderError::InvalidLayer {
                layer_id: self.layer_id.clone(),
                reason: format!("RGBA8 byte length mismatch: got {pixel_len}, expected {expected}"),
            });
        }
        Ok(())
    }
}

/// Telemetry summary produced by [`composite_parallax_25d_rgba8`].
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ParallaxCompositeReport {
    /// Number of non-culled layers composited into the output buffer.
    pub layers_composited: usize,
    /// Maximum Circle-of-Confusion blur radius (in pixels) applied to any layer.
    pub max_blur_radius_px: f32,
    /// Deterministic FNV-1a checksum over the final composited `RGBA8` bytes.
    pub pixel_checksum: u64,
}

/// Validates [`PARALLAX_25D_CAMERA_WGSL`] using `capstudio_shaders` (`naga`).
pub fn validate_parallax_25d_wgsl() -> RenderResult<()> {
    validate_wgsl_source("parallax_25d_camera", PARALLAX_25D_CAMERA_WGSL).map_err(|err| {
        RenderError::ShaderValidation {
            shader: "parallax_25d_camera".to_string(),
            reason: err.to_string(),
        }
    })
}

/// Composites `RGBA8` layer planes in back-to-front Z order with perspective parallax
/// shift, near-plane culling (`z_depth <= dolly_z + 0.05`), and separable CoC box blur.
pub fn composite_parallax_25d_rgba8(
    layers: &[(&ParallaxLayerSpec, &[u8])],
    out_width: u32,
    out_height: u32,
    cam: &ParallaxCamera25D,
) -> RenderResult<(Vec<u8>, ParallaxCompositeReport)> {
    cam.validate()?;
    let out_len = validate_dims(out_width, out_height)?;
    for (spec, pixels) in layers {
        spec.validate(pixels.len())?;
    }

    let mut order: Vec<(&ParallaxLayerSpec, &[u8])> = layers
        .iter()
        .copied()
        .filter(|(spec, _)| spec.z_depth > cam.dolly_z + NEAR_PLANE_CULL_EPS)
        .collect();
    // Back-to-front: largest z_depth drawn first; preserve caller order on ties.
    order.sort_by(|a, b| b.0.z_depth.total_cmp(&a.0.z_depth));

    let ow = out_width as usize;
    let oh = out_height as usize;
    let mut accum = vec![0.0_f32; out_len];
    let mut layers_composited = 0_usize;
    let mut max_blur_radius_px = 0.0_f32;
    let proj_scale = cam.focal_length_mm / 50.0;

    for (spec, raw_pixels) in order {
        if spec.opacity == 0.0 {
            continue;
        }
        let z_rel = spec.z_depth - cam.dolly_z;
        let focus_rel = (cam.focus_distance - cam.dolly_z).max(NEAR_PLANE_CULL_EPS);
        let coc_px = if cam.aperture_strength > 0.0 {
            ((z_rel - focus_rel).abs() / z_rel * cam.aperture_strength * proj_scale)
                .clamp(0.0, MAX_COC_BLUR_RADIUS_PX)
        } else {
            0.0
        };
        if coc_px > max_blur_radius_px {
            max_blur_radius_px = coc_px;
        }

        let lw = spec.width as usize;
        let lh = spec.height as usize;
        let blur_radius = coc_px.round() as usize;
        let src_f32 = if blur_radius >= 1 {
            separable_box_blur_rgba(raw_pixels, lw, lh, blur_radius)
        } else {
            bytes_to_f32_rgba(raw_pixels)
        };

        let shift_x = cam.offset_x * (proj_scale / z_rel);
        let shift_y = cam.offset_y * (proj_scale / z_rel);
        let inv_ow = 1.0 / out_width as f32;
        let inv_oh = 1.0 / out_height as f32;

        for y in 0..oh {
            let v = (y as f32 + 0.5) * inv_oh - shift_y;
            if !(0.0..=1.0).contains(&v) {
                continue;
            }
            for x in 0..ow {
                let u = (x as f32 + 0.5) * inv_ow - shift_x;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let sampled = sample_bilinear_f32(&src_f32, lw, lh, u, v);
                let src_a = (sampled[3] * spec.opacity).clamp(0.0, 1.0);
                if src_a <= 1e-6 {
                    continue;
                }
                let idx = (y * ow + x) * 4;
                let dst_a = accum[idx + 3];
                let out_a = src_a + dst_a * (1.0 - src_a);
                if out_a > 1e-6 {
                    let inv_a = 1.0 / out_a;
                    for c in 0..3 {
                        accum[idx + c] =
                            (sampled[c] * src_a + accum[idx + c] * dst_a * (1.0 - src_a)) * inv_a;
                    }
                    accum[idx + 3] = out_a;
                }
            }
        }
        layers_composited += 1;
    }

    let mut out = Vec::with_capacity(out_len);
    for v in accum {
        out.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    let report = ParallaxCompositeReport {
        layers_composited,
        max_blur_radius_px,
        pixel_checksum: fnv1a_checksum(&out),
    };
    Ok((out, report))
}

fn validate_dims(width: u32, height: u32) -> RenderResult<usize> {
    if width == 0 || height == 0 {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: "dimensions must be non-zero".to_string(),
        });
    }
    if width > MAX_PARALLAX_DIM || height > MAX_PARALLAX_DIM {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: format!("dimensions exceed {MAX_PARALLAX_DIM}x{MAX_PARALLAX_DIM}"),
        });
    }
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| RenderError::InvalidDimensions {
            width,
            height,
            reason: "RGBA8 buffer length overflowed usize".to_string(),
        })
}

fn bytes_to_f32_rgba(bytes: &[u8]) -> Vec<f32> {
    let inv = 1.0 / 255.0;
    bytes.iter().map(|&b| f32::from(b) * inv).collect()
}

fn separable_box_blur_rgba(bytes: &[u8], width: usize, height: usize, radius: usize) -> Vec<f32> {
    let src = bytes_to_f32_rgba(bytes);
    if width == 0 || height == 0 || radius == 0 {
        return src;
    }
    let mut horiz = vec![0.0_f32; src.len()];
    let mut out = vec![0.0_f32; src.len()];
    let inv_k = 1.0 / (radius * 2 + 1) as f32;
    let max_x = width - 1;
    let max_y = height - 1;

    // Horizontal O(W*H) running-sum sliding window.
    for y in 0..height {
        let row = y * width;
        let mut sum = [0.0_f32; 4];
        for dx in 0..=(radius * 2) {
            let sx = dx.saturating_sub(radius).min(max_x);
            let idx = (row + sx) * 4;
            for c in 0..4 { sum[c] += src[idx + c]; }
        }
        for x in 0..width {
            let out_idx = (row + x) * 4;
            for c in 0..4 { horiz[out_idx + c] = sum[c] * inv_k; }
            let sub_idx = (row + x.saturating_sub(radius)) * 4;
            let add_idx = (row + (x + radius + 1).min(max_x)) * 4;
            for c in 0..4 { sum[c] += src[add_idx + c] - src[sub_idx + c]; }
        }
    }

    // Vertical O(W*H) running-sum sliding window.
    for x in 0..width {
        let mut sum = [0.0_f32; 4];
        for dy in 0..=(radius * 2) {
            let sy = dy.saturating_sub(radius).min(max_y);
            let idx = (sy * width + x) * 4;
            for c in 0..4 { sum[c] += horiz[idx + c]; }
        }
        for y in 0..height {
            let out_idx = (y * width + x) * 4;
            for c in 0..4 { out[out_idx + c] = sum[c] * inv_k; }
            let sub_idx = (y.saturating_sub(radius) * width + x) * 4;
            let add_idx = ((y + radius + 1).min(max_y) * width + x) * 4;
            for c in 0..4 { sum[c] += horiz[add_idx + c] - horiz[sub_idx + c]; }
        }
    }
    out
}

#[inline]
fn sample_bilinear_f32(buf: &[f32], width: usize, height: usize, u: f32, v: f32) -> [f32; 4] {
    let max_x = width.saturating_sub(1) as f32;
    let max_y = height.saturating_sub(1) as f32;
    let px = (u * width as f32 - 0.5).clamp(0.0, max_x);
    let py = (v * height as f32 - 0.5).clamp(0.0, max_y);
    let x0 = px.floor() as usize;
    let y0 = py.floor() as usize;
    let x1 = (x0 + 1).min(width.saturating_sub(1));
    let y1 = (y0 + 1).min(height.saturating_sub(1));
    let fx = px - x0 as f32;
    let fy = py - y0 as f32;

    let i00 = (y0 * width + x0) * 4;
    let i10 = (y0 * width + x1) * 4;
    let i01 = (y1 * width + x0) * 4;
    let i11 = (y1 * width + x1) * 4;

    let mut out = [0.0_f32; 4];
    for c in 0..4 {
        let top = buf[i00 + c] + (buf[i10 + c] - buf[i00 + c]) * fx;
        let bot = buf[i01 + c] + (buf[i11 + c] - buf[i01 + c]) * fx;
        out[c] = top + (bot - top) * fy;
    }
    out
}

#[inline]
fn fnv1a_checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
