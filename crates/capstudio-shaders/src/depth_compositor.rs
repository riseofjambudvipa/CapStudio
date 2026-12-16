// SPDX-License-Identifier: Apache-2.0

//! Milestone 13.2: 3-layer WGSL depth-behind-subject compositor (`BG` ->
//! `vello_gpu` giant captions -> despilled foreground portrait matte) with
//! `naga` static validation and bit-exact CPU reference parity.

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Uniform parameters for the 3-layer depth-behind-subject WGSL pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepthCompositeUniforms {
    /// Center threshold `[0.05, 0.95]` for foreground matte alpha separation.
    pub matte_threshold: f32,
    /// Half-width feather `[0.0, 0.45]` around `matte_threshold` for soft hair edges.
    pub edge_feather: f32,
    /// Edge spill suppression `[0.0, 1.0]` attenuating background fringe on hair edges.
    pub spill_suppress: f32,
    /// Opacity multiplier `[0.0, 1.0]` for the middle `vello_gpu` caption layer.
    pub caption_opacity: f32,
}

impl Default for DepthCompositeUniforms {
    fn default() -> Self {
        Self {
            matte_threshold: 0.5,
            edge_feather: 0.12,
            spill_suppress: 0.25,
            caption_opacity: 1.0,
        }
    }
}

impl DepthCompositeUniforms {
    /// Validates all uniform bounds fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.matte_threshold.is_finite() || !(0.05..=0.95).contains(&self.matte_threshold) {
            return Err(ShaderError::InvalidUniform {
                field: "matte_threshold",
                reason: "must be finite and within [0.05, 0.95]".to_string(),
            });
        }
        if !self.edge_feather.is_finite() || !(0.0..=0.45).contains(&self.edge_feather) {
            return Err(ShaderError::InvalidUniform {
                field: "edge_feather",
                reason: "must be finite and within [0.0, 0.45]".to_string(),
            });
        }
        if !self.spill_suppress.is_finite() || !(0.0..=1.0).contains(&self.spill_suppress) {
            return Err(ShaderError::InvalidUniform {
                field: "spill_suppress",
                reason: "must be finite and within [0.0, 1.0]".to_string(),
            });
        }
        if !self.caption_opacity.is_finite() || !(0.0..=1.0).contains(&self.caption_opacity) {
            return Err(ShaderError::InvalidUniform {
                field: "caption_opacity",
                reason: "must be finite and within [0.0, 1.0]".to_string(),
            });
        }
        Ok(())
    }
}

/// Mobile-safe 3-layer WGSL compute shader compositing `BG` -> `vello_gpu`
/// giant captions -> despilled foreground subject matte (`8x8` workgroup).
pub const DEPTH_BEHIND_SUBJECT_WGSL: &str = r#"
struct DepthUniforms {
    matte_threshold: f32,
    edge_feather: f32,
    spill_suppress: f32,
    caption_opacity: f32,
};

@group(0) @binding(0) var bg_tex: texture_2d<f32>;
@group(0) @binding(1) var caption_tex: texture_2d<f32>;
@group(0) @binding(2) var fg_tex: texture_2d<f32>;
@group(0) @binding(3) var matte_tex: texture_2d<f32>;
@group(0) @binding(4) var out_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(5) var<uniform> params: DepthUniforms;

fn smooth_matte(raw_alpha: f32, threshold: f32, feather: f32) -> f32 {
    let lo = clamp(threshold - feather, 0.0, 1.0);
    let hi = clamp(threshold + feather, 0.0, 1.0);
    if (hi <= lo) {
        return select(0.0, 1.0, raw_alpha >= threshold);
    }
    let t = clamp((raw_alpha - lo) / (hi - lo), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let bg = textureLoad(bg_tex, coord, 0);
    let cap = textureLoad(caption_tex, coord, 0);
    let fg = textureLoad(fg_tex, coord, 0);
    let raw_m = textureLoad(matte_tex, coord, 0).r;

    let cap_a = clamp(cap.a * params.caption_opacity, 0.0, 1.0);
    let mid_rgb = bg.rgb * (1.0 - cap_a) + cap.rgb * cap_a;

    let fg_a = smooth_matte(raw_m, params.matte_threshold, params.edge_feather);
    let edge_band = 4.0 * fg_a * (1.0 - fg_a);
    let luma = dot(fg.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let fg_clean = mix(fg.rgb, vec3<f32>(luma), edge_band * params.spill_suppress);

    let out_rgb = mid_rgb * (1.0 - fg_a) + fg_clean * fg_a;
    textureStore(out_tex, coord, vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
"#;

/// Statically parses and validates `DEPTH_BEHIND_SUBJECT_WGSL` using `naga`.
pub fn validate_depth_compositor_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("depth_behind_subject", DEPTH_BEHIND_SUBJECT_WGSL)
}

fn smooth_matte_cpu(raw_alpha: f32, threshold: f32, feather: f32) -> f32 {
    let lo = (threshold - feather).clamp(0.0, 1.0);
    let hi = (threshold + feather).clamp(0.0, 1.0);
    if hi <= lo {
        return if raw_alpha >= threshold { 1.0 } else { 0.0 };
    }
    let t = ((raw_alpha - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Deterministic CPU reference implementation of the 3-layer depth compositor
/// (`BG` -> `vello_gpu` giant caption -> despilled foreground matte) matching
/// `DEPTH_BEHIND_SUBJECT_WGSL` for 1:1 preview==export parity.
pub fn composite_depth_behind_subject_rgba8(
    bg_rgba: &[u8],
    caption_rgba: &[u8],
    fg_rgba: &[u8],
    matte_r8: &[u8],
    uniforms: &DepthCompositeUniforms,
) -> ShaderResult<Vec<u8>> {
    uniforms.validate()?;
    if matte_r8.is_empty() {
        return Err(ShaderError::InvalidUniform {
            field: "matte_r8",
            reason: "matte buffer cannot be empty".to_string(),
        });
    }
    let expected_rgba = matte_r8.len().saturating_mul(4);
    if bg_rgba.len() != expected_rgba
        || caption_rgba.len() != expected_rgba
        || fg_rgba.len() != expected_rgba
    {
        return Err(ShaderError::InvalidUniform {
            field: "rgba_buffers",
            reason: format!(
                "all RGBA buffers must have exact length {} (4x matte pixels)",
                expected_rgba
            ),
        });
    }

    let mut out = vec![0_u8; expected_rgba];
    for (idx, &m_u8) in matte_r8.iter().enumerate() {
        let base = idx * 4;
        let bg = [
            f32::from(bg_rgba[base]) / 255.0,
            f32::from(bg_rgba[base + 1]) / 255.0,
            f32::from(bg_rgba[base + 2]) / 255.0,
        ];
        let cap = [
            f32::from(caption_rgba[base]) / 255.0,
            f32::from(caption_rgba[base + 1]) / 255.0,
            f32::from(caption_rgba[base + 2]) / 255.0,
        ];
        let cap_a = (f32::from(caption_rgba[base + 3]) / 255.0 * uniforms.caption_opacity)
            .clamp(0.0, 1.0);
        let mid = [
            bg[0] * (1.0 - cap_a) + cap[0] * cap_a,
            bg[1] * (1.0 - cap_a) + cap[1] * cap_a,
            bg[2] * (1.0 - cap_a) + cap[2] * cap_a,
        ];

        let fg = [
            f32::from(fg_rgba[base]) / 255.0,
            f32::from(fg_rgba[base + 1]) / 255.0,
            f32::from(fg_rgba[base + 2]) / 255.0,
        ];
        let fg_a = smooth_matte_cpu(
            f32::from(m_u8) / 255.0,
            uniforms.matte_threshold,
            uniforms.edge_feather,
        );
        let edge_band = 4.0 * fg_a * (1.0 - fg_a);
        let luma = fg[0] * 0.2126 + fg[1] * 0.7152 + fg[2] * 0.0722;
        let mix_w = edge_band * uniforms.spill_suppress;

        for c in 0..3 {
            let fg_clean = fg[c] * (1.0 - mix_w) + luma * mix_w;
            let blended = (mid[c] * (1.0 - fg_a) + fg_clean * fg_a).clamp(0.0, 1.0);
            out[base + c] = (blended * 255.0).round() as u8;
        }
        out[base + 3] = 255;
    }
    Ok(out)
}
