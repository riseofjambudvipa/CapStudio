// SPDX-License-Identifier: Apache-2.0

//! Milestone 31.1: Foreground Color Decontamination, Background Light-Wrap &
//! Depth-Aware Bokeh Blur WGSL pass with `naga` validation and linear-light CPU oracle.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Maximum supported image dimension for CPU oracle / FFI probes.
pub const MAX_BG_DEPTH_FX_DIM: usize = 4096;

/// Embedded WGSL source for Milestone 31.1 background/depth/light-wrap pass.
pub const BACKGROUND_DEPTH_FX_WGSL: &str = include_str!("wgsl/background_depth_fx.wgsl");

/// 48-byte `#[repr(C)]` uniform block for [`BACKGROUND_DEPTH_FX_WGSL`].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BgDepthFxUniforms {
    /// Foreground edge spill decontamination strength `[0.0, 1.0]`.
    pub decontam_strength: f32,
    /// Background light-wrap intensity onto foreground edges `[0.0, 1.0]`.
    pub light_wrap_strength: f32,
    /// Sampling radius in pixels for light-wrap `[1.0, 16.0]`.
    pub light_wrap_radius_px: f32,
    /// Maximum background bokeh blur radius in pixels `[0.0, 24.0]`.
    pub bokeh_radius_px: f32,
    /// Normalized focal plane depth `[0.0, 1.0]` (zero CoC at this depth).
    pub focus_depth: f32,
    /// Depth-of-field transition range `[0.01, 1.0]`.
    pub dof_range: f32,
    /// Matte center threshold `[0.05, 0.95]`.
    pub matte_threshold: f32,
    /// Matte edge feather half-width `[0.0, 0.45]`.
    pub matte_feather: f32,
    /// Optional sky/background red tint multiplier `[0.0, 2.0]`.
    pub sky_tint_r: f32,
    /// Optional sky/background green tint multiplier `[0.0, 2.0]`.
    pub sky_tint_g: f32,
    /// Optional sky/background blue tint multiplier `[0.0, 2.0]`.
    pub sky_tint_b: f32,
    /// Sky/background tint blend amount `[0.0, 1.0]`.
    pub sky_blend: f32,
}

impl Default for BgDepthFxUniforms {
    fn default() -> Self {
        Self {
            decontam_strength: 0.35,
            light_wrap_strength: 0.25,
            light_wrap_radius_px: 3.0,
            bokeh_radius_px: 6.0,
            focus_depth: 0.2,
            dof_range: 0.35,
            matte_threshold: 0.5,
            matte_feather: 0.12,
            sky_tint_r: 1.0,
            sky_tint_g: 1.0,
            sky_tint_b: 1.0,
            sky_blend: 0.0,
        }
    }
}

impl BgDepthFxUniforms {
    /// Validates all uniform fields fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        let check = |field: &'static str, v: f32, lo: f32, hi: f32| -> ShaderResult<()> {
            if !v.is_finite() || !(lo..=hi).contains(&v) {
                return Err(ShaderError::InvalidUniform {
                    field,
                    reason: format!("must be finite and within [{lo}, {hi}]"),
                });
            }
            Ok(())
        };
        check("decontam_strength", self.decontam_strength, 0.0, 1.0)?;
        check("light_wrap_strength", self.light_wrap_strength, 0.0, 1.0)?;
        check("light_wrap_radius_px", self.light_wrap_radius_px, 1.0, 16.0)?;
        check("bokeh_radius_px", self.bokeh_radius_px, 0.0, 24.0)?;
        check("focus_depth", self.focus_depth, 0.0, 1.0)?;
        check("dof_range", self.dof_range, 0.01, 1.0)?;
        check("matte_threshold", self.matte_threshold, 0.05, 0.95)?;
        check("matte_feather", self.matte_feather, 0.0, 0.45)?;
        check("sky_tint_r", self.sky_tint_r, 0.0, 2.0)?;
        check("sky_tint_g", self.sky_tint_g, 0.0, 2.0)?;
        check("sky_tint_b", self.sky_tint_b, 0.0, 2.0)?;
        check("sky_blend", self.sky_blend, 0.0, 1.0)?;
        Ok(())
    }
}

/// Telemetry report emitted by [`apply_background_depth_fx_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BgDepthFxReport {
    /// Frame width in pixels.
    pub width: usize,
    /// Frame height in pixels.
    pub height: usize,
    /// Count of semi-transparent edge-band pixels receiving decontamination/light-wrap.
    pub edge_pixels: usize,
    /// Mean Circle-of-Confusion radius (pixels) across background pixels.
    pub mean_bg_coc_px: f32,
}

/// Validates [`BACKGROUND_DEPTH_FX_WGSL`] statically with `naga`.
pub fn validate_background_depth_fx_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("background_depth_fx", BACKGROUND_DEPTH_FX_WGSL)
}

#[inline]
fn srgb_to_linear_ch(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb_ch(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

#[inline]
fn read_linear_rgb(rgba: &[u8], w: usize, x: isize, y: isize, h: usize) -> [f32; 3] {
    let cx = x.clamp(0, w as isize - 1) as usize;
    let cy = y.clamp(0, h as isize - 1) as usize;
    let idx = (cy * w + cx) * 4;
    [
        srgb_to_linear_ch(f32::from(rgba[idx]) / 255.0),
        srgb_to_linear_ch(f32::from(rgba[idx + 1]) / 255.0),
        srgb_to_linear_ch(f32::from(rgba[idx + 2]) / 255.0),
    ]
}

#[inline]
fn smooth_matte(raw_alpha: f32, threshold: f32, feather: f32) -> f32 {
    let lo = (threshold - feather).clamp(0.0, 1.0);
    let hi = (threshold + feather).clamp(0.0, 1.0);
    if hi <= lo {
        return if raw_alpha >= threshold { 1.0 } else { 0.0 };
    }
    let t = ((raw_alpha - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Deterministic linear-light CPU reference oracle matching [`BACKGROUND_DEPTH_FX_WGSL`].
pub fn apply_background_depth_fx_rgba8(
    fg_rgba: &[u8],
    bg_rgba: &[u8],
    matte_r8: &[u8],
    depth_r8: &[u8],
    width: usize,
    height: usize,
    uniforms: &BgDepthFxUniforms,
) -> ShaderResult<(Vec<u8>, BgDepthFxReport)> {
    uniforms.validate()?;
    if width == 0 || height == 0 || width > MAX_BG_DEPTH_FX_DIM || height > MAX_BG_DEPTH_FX_DIM {
        return Err(ShaderError::InvalidUniform {
            field: "dimensions",
            reason: format!("width and height must be in 1..={MAX_BG_DEPTH_FX_DIM}"),
        });
    }
    let pixels = width.saturating_mul(height);
    let expected_rgba = pixels.saturating_mul(4);
    if fg_rgba.len() != expected_rgba
        || bg_rgba.len() != expected_rgba
        || matte_r8.len() != pixels
        || depth_r8.len() != pixels
    {
        return Err(ShaderError::InvalidUniform {
            field: "buffers",
            reason: "fg/bg RGBA must be 4*W*H and matte/depth R8 must be W*H".to_string(),
        });
    }

    let mut out = vec![0_u8; expected_rgba];
    let mut edge_pixels = 0usize;
    let mut bg_coc_sum = 0.0_f64;
    let mut bg_count = 0usize;
    let wrap_r = uniforms.light_wrap_radius_px.round().max(1.0) as isize;
    let sky_tint = [uniforms.sky_tint_r, uniforms.sky_tint_g, uniforms.sky_tint_b];

    for y in 0..height {
        let yi = y as isize;
        for x in 0..width {
            let xi = x as isize;
            let p_idx = y * width + x;
            let base = p_idx * 4;

            let fg_lin = read_linear_rgb(fg_rgba, width, xi, yi, height);
            let raw_m = f32::from(matte_r8[p_idx]) / 255.0;
            let depth = f32::from(depth_r8[p_idx]) / 255.0;

            let fg_a = smooth_matte(raw_m, uniforms.matte_threshold, uniforms.matte_feather);
            let edge_band = 4.0 * fg_a * (1.0 - fg_a);
            if edge_band > 0.05 {
                edge_pixels += 1;
            }

            let coc = ((depth - uniforms.focus_depth).abs() / uniforms.dof_range.max(0.01))
                .clamp(0.0, 1.0)
                * uniforms.bokeh_radius_px;
            if fg_a < 0.5 {
                bg_coc_sum += f64::from(coc);
                bg_count += 1;
            }

            // Depth-aware background bokeh blur (8-tap ring weighted by background mask).
            let mut bg_lin = read_linear_rgb(bg_rgba, width, xi, yi, height);
            if coc > 0.25 {
                let r = (coc.round() as isize).max(1);
                let r_in = ((coc * 0.5).floor() as isize).max(1);
                let r_hi = ((coc * 0.85).round() as isize).max(1);
                let offsets = [
                    (r_in, 0), (-r_in, 0), (0, r_in), (0, -r_in),
                    (r, r_in), (-r, -r_in), (-r_in, r_hi), (r_in, -r_hi),
                ];
                let mut acc = bg_lin;
                let mut wsum = 1.0_f32;
                for (dx, dy) in offsets {
                    let sx = (xi + dx).clamp(0, width as isize - 1) as usize;
                    let sy = (yi + dy).clamp(0, height as isize - 1) as usize;
                    let sm = f32::from(matte_r8[sy * width + sx]) / 255.0;
                    let bg_w = (1.0 - sm).max(0.05);
                    let sample = read_linear_rgb(bg_rgba, width, sx as isize, sy as isize, height);
                    for c in 0..3 {
                        acc[c] += sample[c] * bg_w;
                    }
                    wsum += bg_w;
                }
                for c in 0..3 {
                    bg_lin[c] = acc[c] / wsum;
                }
            }

            // Optional sky/background tint blend.
            for c in 0..3 {
                let tinted = (bg_lin[c] * sky_tint[c]).clamp(0.0, 1.0);
                bg_lin[c] = bg_lin[c] * (1.0 - uniforms.sky_blend) + tinted * uniforms.sky_blend;
            }

            // Foreground edge spill decontamination.
            let luma = fg_lin[0] * 0.2126 + fg_lin[1] * 0.7152 + fg_lin[2] * 0.0722;
            let decontam_w = edge_band * uniforms.decontam_strength;
            let mut fg_clean = [0.0_f32; 3];
            for c in 0..3 {
                fg_clean[c] = fg_lin[c] * (1.0 - decontam_w) + luma * decontam_w;
            }

            // 5-tap background light-wrap onto foreground edge band.
            let c0 = read_linear_rgb(bg_rgba, width, xi, yi, height);
            let c1 = read_linear_rgb(bg_rgba, width, xi + wrap_r, yi, height);
            let c2 = read_linear_rgb(bg_rgba, width, xi - wrap_r, yi, height);
            let c3 = read_linear_rgb(bg_rgba, width, xi, yi + wrap_r, height);
            let c4 = read_linear_rgb(bg_rgba, width, xi, yi - wrap_r, height);
            let wrap_amt = edge_band * uniforms.light_wrap_strength;
            for c in 0..3 {
                let bg_wrap = (c0[c] + c1[c] + c2[c] + c3[c] + c4[c]) * 0.2;
                let fg_wrapped = (fg_clean[c] + bg_wrap * wrap_amt * (1.0 - fg_clean[c])).clamp(0.0, 1.0);
                let out_lin = bg_lin[c] * (1.0 - fg_a) + fg_wrapped * fg_a;
                out[base + c] = (linear_to_srgb_ch(out_lin) * 255.0).round().clamp(0.0, 255.0) as u8;
            }
            out[base + 3] = 255;
        }
    }

    let mean_bg_coc_px = if bg_count > 0 {
        (bg_coc_sum / bg_count as f64) as f32
    } else {
        0.0
    };
    Ok((
        out,
        BgDepthFxReport {
            width,
            height,
            edge_pixels,
            mean_bg_coc_px,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgsl_validates_in_naga_and_uniforms_are_48_bytes() {
        validate_background_depth_fx_wgsl().expect("naga validation");
        assert_eq!(std::mem::size_of::<BgDepthFxUniforms>(), 48);
    }

    #[test]
    fn depth_bokeh_light_wrap_and_decontam_behave_physically() {
        let (w, h) = (16, 16);
        let n = w * h;
        let mut fg = vec![0_u8; n * 4];
        let mut bg = vec![0_u8; n * 4];
        let mut matte = vec![0_u8; n];
        let mut depth = vec![240_u8; n];

        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                // High-frequency checkerboard background so bokeh visibly reduces variance.
                let checker = if (x + y) % 2 == 0 { 240_u8 } else { 20_u8 };
                bg[i * 4..i * 4 + 4].copy_from_slice(&[checker, checker, checker, 255]);
                // Saturated green-fringe foreground on right half with semi-transparent edge at x == 8.
                fg[i * 4..i * 4 + 4].copy_from_slice(&[20, 210, 20, 255]);
                if x > 8 {
                    matte[i] = 255;
                    depth[i] = 50;
                } else if x == 8 {
                    matte[i] = 128;
                    depth[i] = 50;
                }
            }
        }

        let u_fx = BgDepthFxUniforms {
            decontam_strength: 0.8,
            light_wrap_strength: 0.7,
            bokeh_radius_px: 4.0,
            focus_depth: 0.2,
            dof_range: 0.3,
            ..BgDepthFxUniforms::default()
        };
        let (out_fx, rep) =
            apply_background_depth_fx_rgba8(&fg, &bg, &matte, &depth, w, h, &u_fx)
                .expect("fx pass");
        assert!(rep.edge_pixels >= h);
        assert!(rep.mean_bg_coc_px > 2.5);

        // Background checkerboard contrast should be softened by bokeh blur.
        let p0 = i32::from(out_fx[(4 * w + 2) * 4]);
        let p1 = i32::from(out_fx[(4 * w + 3) * 4]);
        assert!((p0 - p1).abs() < 120, "bokeh must soften high-freq checkerboard");

        // Edge pixel (x=8) with decontam + light-wrap should have higher red/blue vs raw green spill.
        let edge_idx = (4 * w + 8) * 4;
        assert!(out_fx[edge_idx] > 40);
    }

    #[test]
    fn invalid_uniforms_and_buffers_fail_closed() {
        let bad = BgDepthFxUniforms {
            bokeh_radius_px: 99.0,
            ..BgDepthFxUniforms::default()
        };
        assert!(bad.validate().is_err());
        assert!(apply_background_depth_fx_rgba8(&[], &[], &[], &[], 4, 4, &BgDepthFxUniforms::default()).is_err());
    }
}
