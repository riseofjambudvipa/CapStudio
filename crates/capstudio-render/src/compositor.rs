// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Real headless GPU/software compositor pass with `wgpu` VRAM budget enforcement,
//! textured `RGBA8` video layer compositing, TV-range BT.709 `YUV420p` planar color conversion
//! for MP4 encoders, and animated sequence rendering with bit-exact Preview == Export parity.

use serde::{Deserialize, Serialize};
use wgpu_types::MemoryHints;

use crate::budget::{GpuBudgetPolicy, RenderSurfaceTier};
use crate::error::{RenderError, RenderResult};
use crate::gpu_wgpu::WgpuHeadlessCompositor;
use crate::graph::{CompositeGraphPlan, RenderGraphPlan, RenderMode};
use crate::oracle::{
    Rgba8Frame, render_textured_cpu_reference_frame, verify_preview_export_parity,
};

/// Active compositor execution backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompositorBackend {
    /// Hardware `wgpu` adapter (Vulkan / Metal / DX12 / WebGPU).
    WgpuHardware,
    /// Deterministic headless software compositor pass for CI and fallback GPUs.
    HeadlessSoftware,
}

/// Planar TV-range BT.709 YUV 4:2:0 (`I420`) video frame ready for Zero-GPL video encoding.
///
/// Luma (`Y`) samples are clamped to studio-swing `[16, 235]` and chroma (`U/Cb`, `V/Cr`)
/// samples are clamped to `[16, 240]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Yuv420Frame {
    /// Frame width in pixels (must be even).
    pub width: u32,
    /// Frame height in pixels (must be even).
    pub height: u32,
    /// Luma (`Y`) plane (`width * height` bytes, TV-range `[16, 235]`).
    pub y_plane: Vec<u8>,
    /// Chroma-blue (`U/Cb`) plane (`(width/2) * (height/2)` bytes, TV-range `[16, 240]`).
    pub u_plane: Vec<u8>,
    /// Chroma-red (`V/Cr`) plane (`(width/2) * (height/2)` bytes, TV-range `[16, 240]`).
    pub v_plane: Vec<u8>,
}

impl Yuv420Frame {
    /// Flattens `Y + U + V` planes into a contiguous raw I420 byte buffer.
    #[must_use]
    pub fn to_contiguous_bytes(&self) -> Vec<u8> {
        let mut out =
            Vec::with_capacity(self.y_plane.len() + self.u_plane.len() + self.v_plane.len());
        out.extend_from_slice(&self.y_plane);
        out.extend_from_slice(&self.u_plane);
        out.extend_from_slice(&self.v_plane);
        out
    }
}

/// Output of a single compositor render pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositedPassOutput {
    /// Backend that executed the pass.
    pub backend: CompositorBackend,
    /// Rendered RGBA8 frame buffer.
    pub rgba_frame: Rgba8Frame,
    /// Estimated VRAM bytes reserved for this pass under `MemoryHints::MemoryUsage`.
    pub estimated_vram_bytes: u64,
}

/// Stateful compositor engine enforcing `wgpu` VRAM budgets and 1:1 preview/export parity.
#[derive(Debug, Clone)]
pub struct CompositorEngine {
    headless: WgpuHeadlessCompositor,
}

impl CompositorEngine {
    /// Creates a compositor engine for the given hardware tier with deterministic CI fallback.
    #[must_use]
    pub fn new(tier: RenderSurfaceTier, prefer_hardware_gpu: bool) -> Self {
        Self {
            headless: WgpuHeadlessCompositor::new(tier, prefer_hardware_gpu),
        }
    }

    /// Returns the active VRAM budget policy (`MemoryHints::MemoryUsage`).
    #[must_use]
    pub fn policy(&self) -> &GpuBudgetPolicy {
        self.headless.policy()
    }

    /// Returns the active compositor backend (`WgpuHardware` or `HeadlessSoftware`).
    #[must_use]
    pub fn backend(&self) -> CompositorBackend {
        self.headless.backend()
    }

    /// Executes a validated solid-layer compositor pass (falling back to headless software in CI).
    pub fn render_pass(&self, plan: &RenderGraphPlan) -> RenderResult<CompositedPassOutput> {
        plan.validate()?;
        let composite = CompositeGraphPlan::from(plan);
        self.render_textured_pass(&composite)
    }

    /// Executes a validated textured compositor pass supporting [`crate::graph::LayerSource::RgbaTexture`].
    pub fn render_textured_pass(
        &self,
        plan: &CompositeGraphPlan,
    ) -> RenderResult<CompositedPassOutput> {
        debug_assert_eq!(self.policy().memory_hints, MemoryHints::MemoryUsage);
        self.headless.composite_frame(plan)
    }

    /// Composites a textured frame and converts it directly to TV-range BT.709 `YUV420p`
    /// using the `wgpu` compute pipeline when active or the CPU reference fallback otherwise.
    pub fn render_pass_yuv420p(&self, plan: &CompositeGraphPlan) -> RenderResult<Yuv420Frame> {
        let output = self.render_textured_pass(plan)?;
        self.headless
            .convert_rgba8_to_yuv420p_bt709(&output.rgba_frame)
    }

    /// Renders a multi-frame solid-layer sequence and guarantees Preview == Export zero-delta parity.
    pub fn render_sequence(
        &self,
        plans: &[RenderGraphPlan],
        verify_parity: bool,
    ) -> RenderResult<Vec<CompositedPassOutput>> {
        let composite_plans: Vec<CompositeGraphPlan> =
            plans.iter().map(CompositeGraphPlan::from).collect();
        self.render_textured_sequence(&composite_plans, verify_parity)
    }

    /// Renders a multi-frame textured sequence and guarantees Preview == Export zero-delta parity.
    pub fn render_textured_sequence(
        &self,
        plans: &[CompositeGraphPlan],
        verify_parity: bool,
    ) -> RenderResult<Vec<CompositedPassOutput>> {
        if plans.is_empty() {
            return Err(RenderError::InvalidDimensions {
                width: 0,
                height: 0,
                reason: "render sequence must contain at least one frame plan".to_string(),
            });
        }
        let mut outputs = Vec::with_capacity(plans.len());
        for plan in plans {
            let rendered = self.render_textured_pass(plan)?;
            if verify_parity {
                let mut counterpart = plan.clone();
                counterpart.mode = match plan.mode {
                    RenderMode::Preview => RenderMode::Export,
                    RenderMode::Export => RenderMode::Preview,
                };
                let reference = render_textured_cpu_reference_frame(&counterpart)?;
                verify_preview_export_parity(&rendered.rgba_frame, &reference, 0)?;
            }
            outputs.push(rendered);
        }
        Ok(outputs)
    }
}

/// Converts an even-dimension `Rgba8Frame` to planar TV-range BT.709 `Yuv420Frame` (`I420`).
pub fn rgba8_to_yuv420p(frame: &Rgba8Frame) -> RenderResult<Yuv420Frame> {
    rgba8_to_yuv420p_bt709_tv(frame)
}

/// Deterministic CPU reference implementation of TV-range ITU-R BT.709 `RGBA8 -> YUV420p`.
///
/// Mirrors `wgsl/rgba_to_yuv420p_bt709.wgsl` exactly: `Y in [16, 235]`, `Cb/Cr in [16, 240]`.
pub fn rgba8_to_yuv420p_bt709_tv(frame: &Rgba8Frame) -> RenderResult<Yuv420Frame> {
    if frame.width == 0
        || frame.height == 0
        || !frame.width.is_multiple_of(2)
        || !frame.height.is_multiple_of(2)
    {
        return Err(RenderError::InvalidDimensions {
            width: frame.width,
            height: frame.height,
            reason: "YUV420p conversion requires non-zero even frame dimensions".to_string(),
        });
    }
    let w = frame.width as usize;
    let h = frame.height as usize;
    let pixel_count = w.checked_mul(h).ok_or_else(|| RenderError::InvalidDimensions {
        width: frame.width,
        height: frame.height,
        reason: "frame dimensions overflow pixel count".to_string(),
    })?;
    let expected_rgba = pixel_count
        .checked_mul(4)
        .ok_or_else(|| RenderError::InvalidDimensions {
            width: frame.width,
            height: frame.height,
            reason: "RGBA8 byte size overflow".to_string(),
        })?;
    if frame.pixels.len() != expected_rgba {
        return Err(RenderError::InvalidDimensions {
            width: frame.width,
            height: frame.height,
            reason: format!(
                "RGBA8 buffer length {} does not match {}x{}x4 ({expected_rgba})",
                frame.pixels.len(),
                w,
                h
            ),
        });
    }

    let mut y_plane = vec![16_u8; w * h];
    let mut u_plane = vec![128_u8; (w / 2) * (h / 2)];
    let mut v_plane = vec![128_u8; (w / 2) * (h / 2)];

    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let r = f32::from(frame.pixels[idx]) / 255.0;
            let g = f32::from(frame.pixels[idx + 1]) / 255.0;
            let b = f32::from(frame.pixels[idx + 2]) / 255.0;
            let y_norm = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let y_tv = (16.0 + 219.0 * y_norm).round().clamp(16.0, 235.0);
            y_plane[y * w + x] = y_tv as u8;
        }
    }

    for by in 0..(h / 2) {
        for bx in 0..(w / 2) {
            let mut r_sum = 0.0_f32;
            let mut g_sum = 0.0_f32;
            let mut b_sum = 0.0_f32;
            for dy in 0..2 {
                for dx in 0..2 {
                    let idx = ((by * 2 + dy) * w + (bx * 2 + dx)) * 4;
                    r_sum += f32::from(frame.pixels[idx]) / 255.0;
                    g_sum += f32::from(frame.pixels[idx + 1]) / 255.0;
                    b_sum += f32::from(frame.pixels[idx + 2]) / 255.0;
                }
            }
            let r = r_sum * 0.25;
            let g = g_sum * 0.25;
            let b = b_sum * 0.25;
            let cb_norm = -0.114_572_1 * r - 0.385_427_9 * g + 0.5 * b;
            let cr_norm = 0.5 * r - 0.454_152_9 * g - 0.045_847_1 * b;
            let cb_tv = (128.0 + 224.0 * cb_norm).round().clamp(16.0, 240.0);
            let cr_tv = (128.0 + 224.0 * cr_norm).round().clamp(16.0, 240.0);
            let c_idx = by * (w / 2) + bx;
            u_plane[c_idx] = cb_tv as u8;
            v_plane[c_idx] = cr_tv as u8;
        }
    }

    Ok(Yuv420Frame {
        width: frame.width,
        height: frame.height,
        y_plane,
        u_plane,
        v_plane,
    })
}

/// Converts a planar TV-range BT.709 `Yuv420Frame` (`I420`) back to `Rgba8Frame` for scrub preview.
pub fn yuv420p_to_rgba8(yuv: &Yuv420Frame) -> RenderResult<Rgba8Frame> {
    if yuv.width == 0
        || yuv.height == 0
        || !yuv.width.is_multiple_of(2)
        || !yuv.height.is_multiple_of(2)
    {
        return Err(RenderError::InvalidDimensions {
            width: yuv.width,
            height: yuv.height,
            reason: "YUV420p frame dimensions must be non-zero even integers".to_string(),
        });
    }
    let w = yuv.width as usize;
    let h = yuv.height as usize;
    let expected_y = w.checked_mul(h).ok_or_else(|| RenderError::InvalidDimensions {
        width: yuv.width,
        height: yuv.height,
        reason: "YUV420p dimensions overflow pixel count".to_string(),
    })?;
    let expected_rgba = expected_y
        .checked_mul(4)
        .ok_or_else(|| RenderError::InvalidDimensions {
            width: yuv.width,
            height: yuv.height,
            reason: "RGBA8 output byte size overflow".to_string(),
        })?;
    let expected_c = (w / 2) * (h / 2);
    if yuv.y_plane.len() != expected_y
        || yuv.u_plane.len() != expected_c
        || yuv.v_plane.len() != expected_c
    {
        return Err(RenderError::InvalidDimensions {
            width: yuv.width,
            height: yuv.height,
            reason: "YUV420p plane buffer sizes do not match width x height".to_string(),
        });
    }

    let mut pixels = vec![0_u8; expected_rgba];
    for y in 0..h {
        for x in 0..w {
            let y_n = (f32::from(yuv.y_plane[y * w + x]) - 16.0) / 219.0;
            let c_idx = (y / 2) * (w / 2) + (x / 2);
            let cb_n = (f32::from(yuv.u_plane[c_idx]) - 128.0) / 224.0;
            let cr_n = (f32::from(yuv.v_plane[c_idx]) - 128.0) / 224.0;

            let r = (y_n + 1.5748 * cr_n).clamp(0.0, 1.0);
            let g = (y_n - 0.187_324 * cb_n - 0.468_124 * cr_n).clamp(0.0, 1.0);
            let b = (y_n + 1.8556 * cb_n).clamp(0.0, 1.0);

            let out_idx = (y * w + x) * 4;
            pixels[out_idx] = (r * 255.0).round() as u8;
            pixels[out_idx + 1] = (g * 255.0).round() as u8;
            pixels[out_idx + 2] = (b * 255.0).round() as u8;
            pixels[out_idx + 3] = 255;
        }
    }

    Ok(Rgba8Frame {
        width: yuv.width,
        height: yuv.height,
        pixels,
    })
}
