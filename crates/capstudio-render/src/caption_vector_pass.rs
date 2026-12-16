// SPDX-License-Identifier: Apache-2.0

//! Sparse-strip `RGBA8` vector caption pass integrated into `capstudio-render` framebuffers
//! and `CompositeGraphPlan` with 1:1 Preview == Export bit-exact parity.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};
use crate::graph::{
    BlendMode, CompositeGraphPlan, CompositorLayerSpec, LayerSource, PixelRect, RenderMode,
    SampleFilter,
};
use crate::oracle::{
    ParityReport, Rgba8Frame, render_textured_cpu_reference_frame, verify_preview_export_parity,
};

/// Sparse-strip `RGBA8` caption overlay buffer produced by `capstudio-text` and consumed by
/// `capstudio-render` for direct framebuffer or render-graph compositing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionStripInput {
    /// Unique identifier for this caption strip layer.
    pub strip_id: String,
    /// Destination X coordinate in target framebuffer pixels.
    pub x: u32,
    /// Destination Y coordinate in target framebuffer pixels.
    pub y: u32,
    /// Strip width in pixels.
    pub width: u32,
    /// Strip height in pixels.
    pub height: u32,
    /// Render z-order (higher draws above lower layers).
    pub z_index: i32,
    /// Strip opacity multiplier in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Compositing blend mode (typically [`BlendMode::Normal`]).
    pub blend_mode: BlendMode,
    /// Tightly packed straight `RGBA8` pixels (`width * height * 4` bytes).
    pub rgba_pixels: Vec<u8>,
}

impl CaptionStripInput {
    /// Validates strip identity, dimensions, opacity, and exact `RGBA8` byte length.
    pub fn validate(&self) -> RenderResult<()> {
        if self.strip_id.trim().is_empty() {
            return Err(RenderError::InvalidLayer {
                layer_id: "<empty>".into(),
                reason: "caption strip_id must not be empty".into(),
            });
        }
        if self.width == 0 || self.height == 0 {
            return Err(RenderError::InvalidDimensions {
                width: self.width,
                height: self.height,
                reason: "caption strip dimensions must be > 0".into(),
            });
        }
        if !self.opacity.is_finite() || !(0.0..=1.0).contains(&self.opacity) {
            return Err(RenderError::InvalidLayer {
                layer_id: self.strip_id.clone(),
                reason: format!("opacity {} must be in [0.0, 1.0]", self.opacity),
            });
        }
        let expected = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| RenderError::InvalidDimensions {
                width: self.width,
                height: self.height,
                reason: "caption strip byte size overflow".into(),
            })?;
        if self.rgba_pixels.len() != expected {
            return Err(RenderError::InvalidLayer {
                layer_id: self.strip_id.clone(),
                reason: format!("RGBA length {} != expected {expected}", self.rgba_pixels.len()),
            });
        }
        Ok(())
    }

    /// Converts this sparse-strip caption buffer into a pixel-exact [`CompositorLayerSpec`].
    pub fn to_compositor_layer(&self) -> RenderResult<CompositorLayerSpec> {
        self.validate()?;
        Ok(CompositorLayerSpec {
            layer_id: self.strip_id.clone(),
            z_index: self.z_index,
            opacity: self.opacity,
            blend_mode: self.blend_mode,
            source: LayerSource::RgbaTexture {
                width: self.width,
                height: self.height,
                pixels: self.rgba_pixels.clone(),
                filter: SampleFilter::Nearest,
            },
            bounds: PixelRect { x: self.x, y: self.y, width: self.width, height: self.height },
            visible: true,
        })
    }
}

/// Deterministic sparse-strip caption compositor pass for `capstudio-render`.
pub struct CaptionVectorPass;

impl CaptionVectorPass {
    /// Composites validated sparse-strip `RGBA8` caption strips directly into `frame` in z-order.
    pub fn composite_into_frame(
        frame: &mut Rgba8Frame,
        strips: &[CaptionStripInput],
    ) -> RenderResult<usize> {
        let expected = (frame.width as usize)
            .checked_mul(frame.height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| RenderError::InvalidDimensions {
                width: frame.width,
                height: frame.height,
                reason: "framebuffer size overflow".into(),
            })?;
        if frame.width == 0 || frame.height == 0 || frame.pixels.len() != expected {
            return Err(RenderError::InvalidDimensions {
                width: frame.width,
                height: frame.height,
                reason: "invalid target RGBA8 framebuffer".into(),
            });
        }
        for strip in strips {
            strip.validate()?;
        }

        let mut ordered: Vec<&CaptionStripInput> = strips.iter().collect();
        ordered.sort_by_key(|s| s.z_index);

        let mut blended_pixels = 0_usize;
        for strip in ordered {
            if strip.opacity <= 0.0 {
                continue;
            }
            let max_y = strip.height.min(frame.height.saturating_sub(strip.y));
            let max_x = strip.width.min(frame.width.saturating_sub(strip.x));
            for sy in 0..max_y {
                let dst_row = (strip.y + sy) as usize * frame.width as usize;
                let src_row = sy as usize * strip.width as usize;
                for sx in 0..max_x {
                    let si = (src_row + sx as usize) * 4;
                    let sa_raw = strip.rgba_pixels[si + 3];
                    if sa_raw == 0 {
                        continue;
                    }
                    let sa = (f32::from(sa_raw) / 255.0) * strip.opacity;
                    if sa <= 0.0 {
                        continue;
                    }
                    let di = (dst_row + (strip.x + sx) as usize) * 4;
                    let inv_a = 1.0 - sa;
                    let da = f32::from(frame.pixels[di + 3]) / 255.0;
                    for ch in 0..3 {
                        let sc = f32::from(strip.rgba_pixels[si + ch]) / 255.0;
                        let dc = f32::from(frame.pixels[di + ch]) / 255.0;
                        let mixed = match strip.blend_mode {
                            BlendMode::Normal => sc * sa + dc * inv_a,
                            BlendMode::Multiply => (sc * dc) * sa + dc * inv_a,
                            BlendMode::Screen => (1.0 - (1.0 - sc) * (1.0 - dc)) * sa + dc * inv_a,
                            BlendMode::Additive => (dc + sc * sa).min(1.0),
                        };
                        frame.pixels[di + ch] = (mixed.clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                    frame.pixels[di + 3] = ((sa + da * inv_a).clamp(0.0, 1.0) * 255.0).round() as u8;
                    blended_pixels += 1;
                }
            }
        }
        Ok(blended_pixels)
    }

    /// Appends validated sparse-strip caption layers to `base_plan` for unified Preview/Export.
    pub fn apply_to_graph_plan(
        base_plan: &CompositeGraphPlan,
        strips: &[CaptionStripInput],
    ) -> RenderResult<CompositeGraphPlan> {
        base_plan.validate()?;
        let mut plan = base_plan.clone();
        for strip in strips {
            plan.layers.push(strip.to_compositor_layer()?);
        }
        plan.validate()?;
        Ok(plan)
    }

    /// Verifies 1:1 bit-exact (`0`-delta) Preview == Export parity for a captioned render graph.
    pub fn verify_caption_preview_export_parity(
        base_plan: &CompositeGraphPlan,
        strips: &[CaptionStripInput],
    ) -> RenderResult<ParityReport> {
        let mut preview_plan = Self::apply_to_graph_plan(base_plan, strips)?;
        preview_plan.mode = RenderMode::Preview;
        let mut export_plan = preview_plan.clone();
        export_plan.mode = RenderMode::Export;

        let preview = render_textured_cpu_reference_frame(&preview_plan)?;
        let export = render_textured_cpu_reference_frame(&export_plan)?;
        verify_preview_export_parity(&preview, &export, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_strip(id: &str, x: u32, y: u32, rgba: [u8; 4], z_index: i32) -> CaptionStripInput {
        CaptionStripInput {
            strip_id: id.into(),
            x,
            y,
            width: 4,
            height: 4,
            z_index,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            rgba_pixels: rgba.repeat(16),
        }
    }

    #[test]
    fn caption_vector_pass_composites_framebuffer_and_achieves_bit_exact_parity() {
        let mut frame = Rgba8Frame {
            width: 16,
            height: 16,
            pixels: [20, 40, 60, 255].repeat(256),
        };
        let pill = sample_strip("caption_pill", 4, 4, [255, 220, 0, 200], 10);
        let badge = sample_strip("caption_emoji", 6, 6, [0, 255, 128, 255], 20);

        let blended = CaptionVectorPass::composite_into_frame(&mut frame, &[badge.clone(), pill.clone()])
            .expect("composite");
        assert_eq!(blended, 32);
        assert_eq!(frame.get_pixel(6, 6), Some([0, 255, 128, 255]));
        assert_eq!(frame.get_pixel(0, 0), Some([20, 40, 60, 255]));

        let base = CompositeGraphPlan {
            width: 16,
            height: 16,
            mode: RenderMode::Preview,
            background_rgba: [0.1, 0.2, 0.3, 1.0],
            layers: Vec::new(),
        };
        let report = CaptionVectorPass::verify_caption_preview_export_parity(&base, &[pill, badge])
            .expect("0-delta parity");
        assert_eq!(report.max_channel_delta, 0);
        assert_eq!(report.rmse, 0.0);
    }

    #[test]
    fn caption_vector_pass_rejects_invalid_strips_and_malformed_framebuffers() {
        let bad_len = CaptionStripInput {
            strip_id: "broken".into(),
            x: 0,
            y: 0,
            width: 4,
            height: 4,
            z_index: 1,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            rgba_pixels: vec![0; 8],
        };
        assert!(matches!(bad_len.validate(), Err(RenderError::InvalidLayer { .. })));

        let nan_opacity = CaptionStripInput { opacity: f32::NAN, rgba_pixels: vec![0; 64], ..bad_len };
        assert!(matches!(nan_opacity.validate(), Err(RenderError::InvalidLayer { .. })));

        let mut empty = Rgba8Frame { width: 0, height: 16, pixels: Vec::new() };
        assert!(matches!(
            CaptionVectorPass::composite_into_frame(&mut empty, &[]),
            Err(RenderError::InvalidDimensions { .. })
        ));
    }
}
