// SPDX-License-Identifier: Apache-2.0
//! CineFocus: Temporally-stabilized physical rack-focus bokeh and 3x3 Sobel
//! depth-normal virtual relighting with exact `0-LSB` bypass and Naga-validated WGSL.

use serde::{Deserialize, Serialize};

use crate::cine_focus_math::{
    RING_OFFSETS, compute_physical_coc_px, eval_virtual_relight_linear, sobel_depth_normal,
    stabilize_depth_temporal,
};
use crate::color_wheels_math::{linear_to_srgb_f32, srgb_to_linear_f32};
use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL source for the CineFocus compute shader.
pub const CINE_FOCUS_WGSL: &str = include_str!("wgsl/cine_focus.wgsl");

/// Maximum supported width or height for CineFocus processing (`4096 px`).
pub const MAX_CINE_FOCUS_DIM: u32 = 4_096;

/// Mobile VRAM ceiling for CineFocus buffers (`32 MiB`, within the global `128 MiB` cap).
pub const MOBILE_CINE_FOCUS_VRAM_CAP_BYTES: usize = 32 * 1024 * 1024;

/// Specular BRDF model used for CineFocus virtual relighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CineFocusSpecularModel {
    /// Microfacet GGX Cook-Torrance specular lobe.
    Ggx,
    /// Classic Blinn-Phong specular lobe.
    BlinnPhong,
}

/// 16-byte aligned WGSL uniform block (`96` bytes total) matching `cine_focus.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CineFocusUniforms {
    /// Normalized focal plane depth in `[0.0, 1.0]`.
    pub focus_depth: f32,
    /// Aperture f-stop in `[0.7, 32.0]` (`>= 32.0` disables DoF blur).
    pub aperture_fstop: f32,
    /// Focal length in millimeters (`[12.0, 200.0]`).
    pub focal_length_mm: f32,
    /// Maximum Circle-of-Confusion radius in pixels (`[0.0, 24.0]`).
    pub max_coc_px: f32,
    /// Temporal EMA blending weight for new depth frames (`[0.05, 1.0]`).
    pub depth_ema_alpha: f32,
    /// Depth jump threshold triggering occlusion reset (`[0.01, 1.0]`).
    pub occlusion_thresh: f32,
    /// Maximum optical-flow vector magnitude in pixels (`[1.0, 64.0]`).
    pub max_flow_px: f32,
    /// Gain scaling Sobel depth gradients into surface normals (`[0.1, 20.0]`).
    pub depth_scale: f32,
    /// Key-light direction (`xyz` unit vector, `w = 0.0` GGX / `1.0` Blinn-Phong).
    pub light_dir: [f32; 4],
    /// Key-light linear RGB (`xyz`) and relight blend intensity (`w` in `[0.0, 2.0]`).
    pub light_color_intensity: [f32; 4],
    /// Surface roughness for GGX (`[0.05, 1.0]`).
    pub roughness: f32,
    /// Ambient light floor (`[0.0, 2.0]`).
    pub ambient_intensity: f32,
    /// Rim-light intensity (`[0.0, 2.0]`).
    pub rim_intensity: f32,
    /// Specular exponent for Blinn-Phong (`[1.0, 128.0]`).
    pub specular_power: f32,
    /// Bitmask: `1` bypass, `2` scene-cut reset, `4` has previous depth, `8` has flow.
    pub flags: u32,
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Explicit 16-byte alignment padding.
    pub _pad0: u32,
}

const _: () = assert!(std::mem::size_of::<CineFocusUniforms>() == 96);

/// High-level CineFocus configuration validated fail-closed before execution.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CineFocusConfig {
    /// Focal plane depth in `[0.0, 1.0]`.
    pub focus_depth: f32,
    /// Lens f-stop in `[0.7, 32.0]`.
    pub aperture_fstop: f32,
    /// Lens focal length in mm (`[12.0, 200.0]`).
    pub focal_length_mm: f32,
    /// Maximum CoC blur radius in pixels (`[0.0, 24.0]`).
    pub max_coc_px: f32,
    /// Temporal EMA weight (`[0.05, 1.0]`).
    pub depth_ema_alpha: f32,
    /// Occlusion gating depth threshold (`[0.01, 1.0]`).
    pub occlusion_thresh: f32,
    /// Max optical flow vector length in pixels (`[1.0, 64.0]`).
    pub max_flow_px: f32,
    /// Sobel depth-to-normal gradient scale (`[0.1, 20.0]`).
    pub depth_scale: f32,
    /// Directional key-light vector (`xyz`, must be non-zero).
    pub light_dir: [f32; 3],
    /// Specular BRDF model (`Ggx` or `BlinnPhong`).
    pub specular_model: CineFocusSpecularModel,
    /// Key-light linear RGB tint (non-negative finite values).
    pub light_color_rgb: [f32; 3],
    /// Relighting blend intensity (`[0.0, 2.0]`, `0.0` disables relighting).
    pub relight_intensity: f32,
    /// GGX roughness (`[0.05, 1.0]`).
    pub roughness: f32,
    /// Ambient light intensity (`[0.0, 2.0]`).
    pub ambient_intensity: f32,
    /// Rim-light intensity (`[0.0, 2.0]`).
    pub rim_intensity: f32,
    /// Blinn-Phong specular exponent (`[1.0, 128.0]`).
    pub specular_power: f32,
    /// Force exact `0-LSB` bypass.
    pub bypass: bool,
    /// Force temporal depth history reset (e.g. on detected hard scene cut).
    pub scene_cut_reset: bool,
}

impl Default for CineFocusConfig {
    fn default() -> Self {
        Self {
            focus_depth: 0.35,
            aperture_fstop: 2.0,
            focal_length_mm: 50.0,
            max_coc_px: 8.0,
            depth_ema_alpha: 0.35,
            occlusion_thresh: 0.12,
            max_flow_px: 24.0,
            depth_scale: 4.0,
            light_dir: [0.45, -0.35, 0.82],
            specular_model: CineFocusSpecularModel::Ggx,
            light_color_rgb: [1.0, 0.96, 0.90],
            relight_intensity: 0.45,
            roughness: 0.35,
            ambient_intensity: 0.65,
            rim_intensity: 0.25,
            specular_power: 32.0,
            bypass: false,
            scene_cut_reset: false,
        }
    }
}

impl CineFocusConfig {
    /// Validate all fields fail-closed and convert to a 96-byte WGSL uniform block.
    pub fn to_uniforms(
        &self,
        width: u32,
        height: u32,
        has_prev_depth: bool,
        has_flow: bool,
    ) -> ShaderResult<CineFocusUniforms> {
        if width == 0 || height == 0 || width > MAX_CINE_FOCUS_DIM || height > MAX_CINE_FOCUS_DIM {
            return Err(ShaderError::InvalidUniform {
                field: "dimensions",
                reason: "width and height must be in 1..=4096".to_string(),
            });
        }
        check_range("focus_depth", self.focus_depth, 0.0, 1.0)?;
        check_range("aperture_fstop", self.aperture_fstop, 0.7, 32.0)?;
        check_range("focal_length_mm", self.focal_length_mm, 12.0, 200.0)?;
        check_range("max_coc_px", self.max_coc_px, 0.0, 24.0)?;
        check_range("depth_ema_alpha", self.depth_ema_alpha, 0.05, 1.0)?;
        check_range("occlusion_thresh", self.occlusion_thresh, 0.01, 1.0)?;
        check_range("max_flow_px", self.max_flow_px, 1.0, 64.0)?;
        check_range("depth_scale", self.depth_scale, 0.1, 20.0)?;
        check_range("relight_intensity", self.relight_intensity, 0.0, 2.0)?;
        check_range("roughness", self.roughness, 0.05, 1.0)?;
        check_range("ambient_intensity", self.ambient_intensity, 0.0, 2.0)?;
        check_range("rim_intensity", self.rim_intensity, 0.0, 2.0)?;
        check_range("specular_power", self.specular_power, 1.0, 128.0)?;

        for ch in self.light_color_rgb {
            if !ch.is_finite() || !(0.0..=10.0).contains(&ch) {
                return Err(ShaderError::InvalidUniform {
                    field: "light_color_rgb",
                    reason: "must be finite and in 0.0..=10.0".to_string(),
                });
            }
        }
        let dir_len = (self.light_dir[0].powi(2)
            + self.light_dir[1].powi(2)
            + self.light_dir[2].powi(2))
        .sqrt();
        if !dir_len.is_finite() || dir_len <= 1e-6 {
            return Err(ShaderError::InvalidUniform {
                field: "light_dir",
                reason: "must be finite and non-zero".to_string(),
            });
        }
        let mut flags = 0u32;
        if self.bypass {
            flags |= 1;
        }
        if self.scene_cut_reset {
            flags |= 2;
        }
        if has_prev_depth {
            flags |= 4;
        }
        if has_flow {
            flags |= 8;
        }
        let spec_mode = match self.specular_model {
            CineFocusSpecularModel::Ggx => 0.0,
            CineFocusSpecularModel::BlinnPhong => 1.0,
        };
        Ok(CineFocusUniforms {
            focus_depth: self.focus_depth,
            aperture_fstop: self.aperture_fstop,
            focal_length_mm: self.focal_length_mm,
            max_coc_px: self.max_coc_px,
            depth_ema_alpha: self.depth_ema_alpha,
            occlusion_thresh: self.occlusion_thresh,
            max_flow_px: self.max_flow_px,
            depth_scale: self.depth_scale,
            light_dir: [
                self.light_dir[0] / dir_len,
                self.light_dir[1] / dir_len,
                self.light_dir[2] / dir_len,
                spec_mode,
            ],
            light_color_intensity: [
                self.light_color_rgb[0],
                self.light_color_rgb[1],
                self.light_color_rgb[2],
                self.relight_intensity,
            ],
            roughness: self.roughness,
            ambient_intensity: self.ambient_intensity,
            rim_intensity: self.rim_intensity,
            specular_power: self.specular_power,
            flags,
            width,
            height,
            _pad0: 0,
        })
    }

    /// Returns true when the configuration qualifies for an exact `0-LSB` bypass.
    #[inline]
    pub fn is_zero_lsb_bypass(&self) -> bool {
        self.bypass
            || ((self.aperture_fstop >= 32.0 || self.max_coc_px <= 0.0)
                && self.relight_intensity <= 0.0)
    }
}

/// Ping-pong temporal depth history carried across consecutive frames.
#[derive(Debug, Clone, Default)]
pub struct CineFocusState {
    width: u32,
    height: u32,
    prev_stabilized_depth: Vec<f32>,
    frame_index: u64,
}

impl CineFocusState {
    /// Create an empty cold-start temporal state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Clear temporal depth history (e.g. on timeline seek or hard scene cut).
    pub fn reset(&mut self) {
        self.prev_stabilized_depth.clear();
        self.width = 0;
        self.height = 0;
        self.frame_index = 0;
    }

    /// Last stabilized depth field, if dimensions match.
    pub fn prev_depth(&self, width: u32, height: u32) -> Option<&[f32]> {
        if self.width == width
            && self.height == height
            && self.prev_stabilized_depth.len() == (width as usize).saturating_mul(height as usize)
        {
            Some(&self.prev_stabilized_depth)
        } else {
            None
        }
    }
}

/// Execution telemetry returned by [`apply_cine_focus_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CineFocusReport {
    /// Output frame width.
    pub width: u32,
    /// Output frame height.
    pub height: u32,
    /// Whether the exact `0-LSB` bypass fast-path executed.
    pub bypassed_zero_lsb: bool,
    /// Number of pixels reset due to occlusion or scene-cut gating.
    pub occluded_pixels: usize,
    /// Mean absolute depth delta between raw input and stabilized depth.
    pub mean_depth_delta: f32,
    /// Mean Circle-of-Confusion radius in pixels across the frame.
    pub mean_coc_px: f32,
    /// Estimated GPU working-set VRAM in bytes (`13 B/px`).
    pub estimated_vram_bytes: usize,
}

/// Validate `cine_focus.wgsl` against Naga WebGPU baseline rules.
pub fn validate_cine_focus_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("cine_focus", CINE_FOCUS_WGSL)
}

/// Estimate CineFocus GPU working-set VRAM in bytes (`13 B/px`).
pub fn cine_focus_vram_bytes(width: u32, height: u32) -> usize {
    (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(13)
}

/// Run the CineFocus CPU reference oracle on an `RGBA8` frame and normalized depth map.
pub fn apply_cine_focus_rgba8(
    frame_rgba8: &[u8],
    depth_curr: &[f32],
    flow_px: Option<&[[f32; 2]]>,
    width: u32,
    height: u32,
    config: &CineFocusConfig,
    state: &mut CineFocusState,
) -> ShaderResult<(Vec<u8>, CineFocusReport)> {
    let prev_slice = state.prev_depth(width, height);
    let uniforms = config.to_uniforms(width, height, prev_slice.is_some(), flow_px.is_some())?;
    let w = width as usize;
    let h = height as usize;
    let pixel_count = w
        .checked_mul(h)
        .ok_or_else(|| ShaderError::InvalidBuffer { reason: "frame dimensions overflow".to_string() })?;
    let expected_rgba = pixel_count
        .checked_mul(4)
        .ok_or_else(|| ShaderError::InvalidBuffer { reason: "RGBA8 byte size overflow".to_string() })?;
    if frame_rgba8.len() != expected_rgba {
        return Err(ShaderError::InvalidBuffer { reason: format!("expected {expected_rgba} RGBA8 bytes, got {}", frame_rgba8.len()) });
    }
    if depth_curr.len() != pixel_count {
        return Err(ShaderError::InvalidBuffer { reason: format!("expected {pixel_count} depth floats, got {}", depth_curr.len()) });
    }
    if depth_curr.iter().any(|z| !z.is_finite()) {
        return Err(ShaderError::InvalidBuffer { reason: "depth map contains non-finite values".to_string() });
    }
    if let Some(flow) = flow_px {
        if flow.len() != pixel_count {
            return Err(ShaderError::InvalidBuffer { reason: format!("expected {pixel_count} flow vectors, got {}", flow.len()) });
        }
        if flow.iter().any(|mv| !mv[0].is_finite() || !mv[1].is_finite()) {
            return Err(ShaderError::InvalidBuffer { reason: "optical flow contains non-finite values".to_string() });
        }
    }

    let vram_bytes = cine_focus_vram_bytes(width, height);
    if config.is_zero_lsb_bypass() {
        let mut stab = vec![0.0_f32; pixel_count];
        let stats = stabilize_depth_temporal(
            depth_curr, prev_slice, flow_px, w, h, &uniforms, &mut stab,
        );
        state.width = width;
        state.height = height;
        state.prev_stabilized_depth = stab;
        state.frame_index = state.frame_index.saturating_add(1);
        return Ok((
            frame_rgba8.to_vec(),
            CineFocusReport {
                width,
                height,
                bypassed_zero_lsb: true,
                occluded_pixels: stats.occluded_pixels,
                mean_depth_delta: stats.mean_abs_delta,
                mean_coc_px: 0.0,
                estimated_vram_bytes: vram_bytes,
            },
        ));
    }

    let mut stab_depth = vec![0.0_f32; pixel_count];
    let stats = stabilize_depth_temporal(
        depth_curr,
        prev_slice,
        flow_px,
        w,
        h,
        &uniforms,
        &mut stab_depth,
    );

    let mut lin_rgb = vec![[0.0_f32; 3]; pixel_count];
    let mut coc_map = vec![0.0_f32; pixel_count];
    let mut coc_sum = 0.0_f64;
    for i in 0..pixel_count {
        let base = i * 4;
        lin_rgb[i] = [
            srgb_to_linear_f32(f32::from(frame_rgba8[base]) / 255.0),
            srgb_to_linear_f32(f32::from(frame_rgba8[base + 1]) / 255.0),
            srgb_to_linear_f32(f32::from(frame_rgba8[base + 2]) / 255.0),
        ];
        let coc = compute_physical_coc_px(stab_depth[i], &uniforms);
        coc_map[i] = coc;
        coc_sum += f64::from(coc);
    }

    let mut out = vec![0u8; expected_rgba];
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let z_p = stab_depth[idx];
            let coc_p = coc_map[idx];
            let mut accum = lin_rgb[idx];
            let mut w_sum = 1.0_f32;

            if coc_p > 0.25 {
                for off in RING_OFFSETS {
                    let nx = (x as isize + (off[0] * coc_p).round() as isize)
                        .clamp(0, w as isize - 1) as usize;
                    let ny = (y as isize + (off[1] * coc_p).round() as isize)
                        .clamp(0, h as isize - 1) as usize;
                    let nidx = ny * w + nx;
                    let z_q = stab_depth[nidx];
                    let coc_q = coc_map[nidx];
                    let mut w_q = 1.0_f32;
                    if z_q < z_p && coc_q < coc_p * 0.5 {
                        let dz = (z_p - z_q) * 4.0;
                        w_q = (-(dz * dz)).exp();
                    }
                    accum[0] += lin_rgb[nidx][0] * w_q;
                    accum[1] += lin_rgb[nidx][1] * w_q;
                    accum[2] += lin_rgb[nidx][2] * w_q;
                    w_sum += w_q;
                }
            }
            let inv_w = 1.0 / w_sum.max(1e-4);
            let bokeh_lin = [accum[0] * inv_w, accum[1] * inv_w, accum[2] * inv_w];
            let normal = sobel_depth_normal(&stab_depth, x, y, w, h, uniforms.depth_scale);
            let final_lin = eval_virtual_relight_linear(bokeh_lin, normal, &uniforms);

            let base = idx * 4;
            out[base] = (linear_to_srgb_f32(final_lin[0]).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[base + 1] =
                (linear_to_srgb_f32(final_lin[1]).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[base + 2] =
                (linear_to_srgb_f32(final_lin[2]).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[base + 3] = frame_rgba8[base + 3];
        }
    }

    state.width = width;
    state.height = height;
    state.prev_stabilized_depth = stab_depth;
    state.frame_index = state.frame_index.saturating_add(1);

    Ok((
        out,
        CineFocusReport {
            width,
            height,
            bypassed_zero_lsb: false,
            occluded_pixels: stats.occluded_pixels,
            mean_depth_delta: stats.mean_abs_delta,
            mean_coc_px: if pixel_count > 0 {
                (coc_sum / pixel_count as f64) as f32
            } else {
                0.0
            },
            estimated_vram_bytes: vram_bytes,
        },
    ))
}

fn check_range(field: &'static str, value: f32, min: f32, max: f32) -> ShaderResult<()> {
    if !value.is_finite() || value < min || value > max {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("must be finite and in {min}..={max}"),
        });
    }
    Ok(())
}
