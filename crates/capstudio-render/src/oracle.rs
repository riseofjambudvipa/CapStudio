// SPDX-License-Identifier: Apache-2.0

//! Deterministic CPU reference compositor oracle for verifying 1:1 Preview == Export parity.

use crate::error::{RenderError, RenderResult};
use crate::graph::{BlendMode, RenderGraphPlan};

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

/// Renders `plan` deterministically on CPU as the mathematical reference oracle for GPU shaders.
pub fn render_cpu_reference_frame(plan: &RenderGraphPlan) -> RenderResult<Rgba8Frame> {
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
        let x_start = layer.bounds.x.min(plan.width);
        let y_start = layer.bounds.y.min(plan.height);
        let x_end = layer.bounds.x.saturating_add(layer.bounds.width).min(plan.width);
        let y_end = layer.bounds.y.saturating_add(layer.bounds.height).min(plan.height);

        let src_alpha = (layer.fill_rgba[3] * layer.opacity).clamp(0.0, 1.0);
        if src_alpha <= 0.0 {
            continue;
        }

        for y in y_start..y_end {
            let row_offset = y as usize * plan.width as usize;
            for x in x_start..x_end {
                let dst = &mut linear_buf[row_offset + x as usize];
                *dst = blend_linear_pixel(*dst, layer.fill_rgba, src_alpha, layer.blend_mode);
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

/// Verifies that `preview` and `export` frames match within `max_allowed_delta` per channel.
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
