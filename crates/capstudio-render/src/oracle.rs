// SPDX-License-Identifier: Apache-2.0

//! Deterministic CPU reference compositor oracle for verifying 1:1 Preview == Export parity
//! across both solid-fill layers and textured `RGBA8` video layers (`LayerSource::RgbaTexture`).

use crate::compositor::Yuv420Frame;
use crate::error::{RenderError, RenderResult};
use crate::graph::{BlendMode, CompositeGraphPlan, LayerSource, RenderGraphPlan, SampleFilter};

/// Tightly packed `RGBA8` (`u8`) rendered frame buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgba8Frame {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Row-major tightly packed `[r, g, b, a]` bytes (`width * height * 4`).
    pub pixels: Vec<u8>,
}

impl Rgba8Frame {
    /// Returns the `[r, g, b, a]` pixel at `(x, y)` if inside bounds.
    #[must_use]
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = ((y as usize * self.width as usize) + x as usize) * 4;
        Some([
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ])
    }
}

/// Summary metrics returned by [`verify_preview_export_parity`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParityReport {
    /// Total pixels compared.
    pub pixel_count: usize,
    /// Maximum absolute per-channel difference observed (`0..=255`).
    pub max_channel_delta: u8,
    /// Root-mean-square error across all RGBA channels.
    pub rmse: f64,
}

/// Plane-by-plane parity metrics returned by [`verify_yuv420p_parity`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YuvParityReport {
    /// Maximum absolute luma (`Y`) difference (`0..=255`).
    pub y_max_delta: u8,
    /// Maximum absolute chroma-blue (`U/Cb`) difference (`0..=255`).
    pub u_max_delta: u8,
    /// Maximum absolute chroma-red (`V/Cr`) difference (`0..=255`).
    pub v_max_delta: u8,
    /// Maximum absolute difference across all three planes.
    pub max_plane_delta: u8,
}

/// Renders a solid-layer [`RenderGraphPlan`] deterministically on CPU as the reference oracle.
pub fn render_cpu_reference_frame(plan: &RenderGraphPlan) -> RenderResult<Rgba8Frame> {
    plan.validate()?;
    let composite = CompositeGraphPlan::from(plan);
    render_textured_cpu_reference_frame(&composite)
}

/// Renders a multi-layer [`CompositeGraphPlan`] (supporting [`LayerSource::RgbaTexture`] with
/// nearest/bilinear sampling and Porter-Duff `src-over` blending) deterministically on CPU.
pub fn render_textured_cpu_reference_frame(plan: &CompositeGraphPlan) -> RenderResult<Rgba8Frame> {
    plan.validate()?;

    let pixel_count = (plan.width as usize)
        .checked_mul(plan.height as usize)
        .ok_or_else(|| RenderError::InvalidDimensions {
            width: plan.width,
            height: plan.height,
            reason: "pixel count overflow".to_string(),
        })?;

    let mut linear_buf = vec![plan.background_rgba; pixel_count];

    for layer in plan.ordered_visible_layers() {
        if layer.bounds.width == 0 || layer.bounds.height == 0 {
            continue;
        }
        let x_start = layer.bounds.x.min(plan.width);
        let y_start = layer.bounds.y.min(plan.height);
        let x_end = layer.bounds.x.saturating_add(layer.bounds.width).min(plan.width);
        let y_end = layer.bounds.y.saturating_add(layer.bounds.height).min(plan.height);

        match &layer.source {
            LayerSource::SolidColor { rgba } => {
                let src_alpha = (rgba[3] * layer.opacity).clamp(0.0, 1.0);
                if src_alpha <= 0.0 {
                    continue;
                }
                for y in y_start..y_end {
                    let row_offset = y as usize * plan.width as usize;
                    for x in x_start..x_end {
                        let dst = &mut linear_buf[row_offset + x as usize];
                        *dst = blend_linear_pixel(*dst, *rgba, src_alpha, layer.blend_mode);
                    }
                }
            }
            LayerSource::RgbaTexture {
                width,
                height,
                pixels,
                filter,
            } => {
                let dst_w = layer.bounds.width as f32;
                let dst_h = layer.bounds.height as f32;
                for y in y_start..y_end {
                    let v = ((y - layer.bounds.y) as f32 + 0.5) / dst_h;
                    let row_offset = y as usize * plan.width as usize;
                    for x in x_start..x_end {
                        let u = ((x - layer.bounds.x) as f32 + 0.5) / dst_w;
                        let sampled = sample_rgba_texture(*width, *height, pixels, u, v, *filter);
                        let src_alpha = (sampled[3] * layer.opacity).clamp(0.0, 1.0);
                        if src_alpha <= 0.0 {
                            continue;
                        }
                        let dst = &mut linear_buf[row_offset + x as usize];
                        *dst = blend_linear_pixel(*dst, sampled, src_alpha, layer.blend_mode);
                    }
                }
            }
        }
    }

    let mut pixels = Vec::with_capacity(pixel_count * 4);
    for px in linear_buf {
        for ch in px {
            pixels.push((ch.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    }

    Ok(Rgba8Frame {
        width: plan.width,
        height: plan.height,
        pixels,
    })
}

/// Samples a tightly packed `RGBA8` texture at normalized `(u, v)` in `[0.0, 1.0]`.
#[must_use]
pub fn sample_rgba_texture(
    src_w: u32,
    src_h: u32,
    pixels: &[u8],
    u: f32,
    v: f32,
    filter: SampleFilter,
) -> [f32; 4] {
    let w = src_w as usize;
    let h = src_h as usize;
    let max_x = (w - 1) as f32;
    let max_y = (h - 1) as f32;

    match filter {
        SampleFilter::Nearest => {
            let sx = (u.clamp(0.0, 1.0) * src_w as f32).floor().clamp(0.0, max_x) as usize;
            let sy = (v.clamp(0.0, 1.0) * src_h as f32).floor().clamp(0.0, max_y) as usize;
            read_texel(pixels, w, sx, sy)
        }
        SampleFilter::Bilinear => {
            let fx = (u.clamp(0.0, 1.0) * src_w as f32 - 0.5).clamp(0.0, max_x);
            let fy = (v.clamp(0.0, 1.0) * src_h as f32 - 0.5).clamp(0.0, max_y);
            let x0 = fx.floor() as usize;
            let y0 = fy.floor() as usize;
            let x1 = (x0 + 1).min(w - 1);
            let y1 = (y0 + 1).min(h - 1);
            let tx = fx - x0 as f32;
            let ty = fy - y0 as f32;

            let c00 = read_texel(pixels, w, x0, y0);
            let c10 = read_texel(pixels, w, x1, y0);
            let c01 = read_texel(pixels, w, x0, y1);
            let c11 = read_texel(pixels, w, x1, y1);

            let mut out = [0.0_f32; 4];
            for ch in 0..4 {
                let top = c00[ch] + (c10[ch] - c00[ch]) * tx;
                let bot = c01[ch] + (c11[ch] - c01[ch]) * tx;
                out[ch] = top + (bot - top) * ty;
            }
            out
        }
    }
}

/// Verifies that `preview` and `export` RGBA8 frames match within `max_allowed_delta` per channel.
pub fn verify_preview_export_parity(
    preview: &Rgba8Frame,
    export: &Rgba8Frame,
    max_allowed_delta: u8,
) -> RenderResult<ParityReport> {
    if preview.width != export.width || preview.height != export.height {
        return Err(RenderError::InvalidDimensions {
            width: export.width,
            height: export.height,
            reason: format!(
                "export dimensions {}x{} differ from preview {}x{}",
                export.width, export.height, preview.width, preview.height
            ),
        });
    }

    let mut max_delta: u8 = 0;
    let mut sum_sq: f64 = 0.0;
    for (&p, &e) in preview.pixels.iter().zip(export.pixels.iter()) {
        let delta = p.abs_diff(e);
        max_delta = max_delta.max(delta);
        sum_sq += f64::from(delta) * f64::from(delta);
    }

    if max_delta > max_allowed_delta {
        return Err(RenderError::ParityMismatch {
            actual_delta: max_delta,
            max_delta: max_allowed_delta,
        });
    }

    let channel_count = preview.pixels.len().max(1) as f64;
    Ok(ParityReport {
        pixel_count: (preview.width as usize) * (preview.height as usize),
        max_channel_delta: max_delta,
        rmse: (sum_sq / channel_count).sqrt(),
    })
}

/// Verifies that two `Yuv420Frame` buffers match within `max_allowed_delta` on Y, U, and V planes.
pub fn verify_yuv420p_parity(
    reference: &Yuv420Frame,
    candidate: &Yuv420Frame,
    max_allowed_delta: u8,
) -> RenderResult<YuvParityReport> {
    if reference.width != candidate.width || reference.height != candidate.height {
        return Err(RenderError::InvalidDimensions {
            width: candidate.width,
            height: candidate.height,
            reason: format!(
                "candidate YUV dimensions {}x{} differ from reference {}x{}",
                candidate.width, candidate.height, reference.width, reference.height
            ),
        });
    }

    let y_max_delta = max_plane_abs_diff(&reference.y_plane, &candidate.y_plane);
    let u_max_delta = max_plane_abs_diff(&reference.u_plane, &candidate.u_plane);
    let v_max_delta = max_plane_abs_diff(&reference.v_plane, &candidate.v_plane);
    let max_plane_delta = y_max_delta.max(u_max_delta).max(v_max_delta);

    if max_plane_delta > max_allowed_delta {
        return Err(RenderError::ParityMismatch {
            actual_delta: max_plane_delta,
            max_delta: max_allowed_delta,
        });
    }

    Ok(YuvParityReport {
        y_max_delta,
        u_max_delta,
        v_max_delta,
        max_plane_delta,
    })
}

fn read_texel(pixels: &[u8], width: usize, x: usize, y: usize) -> [f32; 4] {
    let idx = (y * width + x) * 4;
    [
        f32::from(pixels[idx]) / 255.0,
        f32::from(pixels[idx + 1]) / 255.0,
        f32::from(pixels[idx + 2]) / 255.0,
        f32::from(pixels[idx + 3]) / 255.0,
    ]
}

fn max_plane_abs_diff(a: &[u8], b: &[u8]) -> u8 {
    a.iter()
        .zip(b.iter())
        .map(|(&lhs, &rhs)| lhs.abs_diff(rhs))
        .max()
        .unwrap_or(0)
}

fn blend_linear_pixel(
    dst: [f32; 4],
    src_rgba: [f32; 4],
    src_alpha: f32,
    mode: BlendMode,
) -> [f32; 4] {
    let mut out = [0.0_f32; 4];
    for c in 0..3 {
        let blended = match mode {
            BlendMode::Normal => src_rgba[c] * src_alpha + dst[c] * (1.0 - src_alpha),
            BlendMode::Multiply => {
                let mult = src_rgba[c] * dst[c];
                mult * src_alpha + dst[c] * (1.0 - src_alpha)
            }
            BlendMode::Screen => {
                let scr = 1.0 - (1.0 - src_rgba[c]) * (1.0 - dst[c]);
                scr * src_alpha + dst[c] * (1.0 - src_alpha)
            }
            BlendMode::Additive => (dst[c] + src_rgba[c] * src_alpha).min(1.0),
        };
        out[c] = blended.clamp(0.0, 1.0);
    }
    out[3] = (src_alpha + dst[3] * (1.0 - src_alpha)).clamp(0.0, 1.0);
    out
}
