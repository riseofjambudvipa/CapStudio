// SPDX-License-Identifier: Apache-2.0

//! Unified 1:1 GPU Preview = Export render graph specification supporting solid fills
//! and textured `RGBA8` video layers (`LayerSource::RgbaTexture`).

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};

/// Execution target for a [`RenderGraphPlan`] or [`CompositeGraphPlan`].
/// Both modes evaluate identical math & layer order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderMode {
    /// Interactive viewport preview.
    Preview,
    /// Offline deterministic final export.
    Export,
}

/// Supported linear-light compositing blend modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    /// Standard Porter-Duff `source-over` alpha compositing.
    Normal,
    /// Per-channel linear multiplication (`src * dst`).
    Multiply,
    /// Per-channel screen blend (`1 - (1 - src) * (1 - dst)`).
    Screen,
    /// Linear additive glow (`min(1, dst + src * alpha)`).
    Additive,
}

/// Texture resampling filter used when compositing [`LayerSource::RgbaTexture`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SampleFilter {
    /// Nearest-neighbor texel lookup (crisp pixel edges).
    Nearest,
    /// Bilinear 2x2 texel interpolation (smooth video scaling).
    #[default]
    Bilinear,
}

/// Axis-aligned pixel rectangle inside the render canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelRect {
    /// Inclusive left X coordinate in pixels.
    pub x: u32,
    /// Inclusive top Y coordinate in pixels.
    pub y: u32,
    /// Rectangle width in pixels.
    pub width: u32,
    /// Rectangle height in pixels.
    pub height: u32,
}

/// Visual pixel source for a composited layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LayerSource {
    /// Uniform linear RGBA color `[r, g, b, a]` in `[0.0, 1.0]`.
    SolidColor {
        /// Linear RGBA color components in `[0.0, 1.0]`.
        rgba: [f32; 4],
    },
    /// Tightly packed `RGBA8` video/image texture sampled into the layer's destination `bounds`.
    RgbaTexture {
        /// Source texture width in pixels (must be > 0).
        width: u32,
        /// Source texture height in pixels (must be > 0).
        height: u32,
        /// Row-major tightly packed `[r, g, b, a]` bytes (`width * height * 4`).
        pixels: Vec<u8>,
        /// Resampling filter applied when scaling source texture into `bounds`.
        filter: SampleFilter,
    },
}

impl LayerSource {
    /// Validates source invariants for `layer_id`.
    pub fn validate(&self, layer_id: &str) -> RenderResult<()> {
        match self {
            Self::SolidColor { rgba } => {
                for c in *rgba {
                    if !c.is_finite() || !(0.0..=1.0).contains(&c) {
                        return Err(RenderError::InvalidLayer {
                            layer_id: layer_id.to_string(),
                            reason: "solid color components must be finite and within [0.0, 1.0]"
                                .to_string(),
                        });
                    }
                }
            }
            Self::RgbaTexture {
                width,
                height,
                pixels,
                ..
            } => {
                if *width == 0 || *height == 0 {
                    return Err(RenderError::InvalidLayer {
                        layer_id: layer_id.to_string(),
                        reason: format!(
                            "RgbaTexture dimensions {width}x{height} must be greater than zero"
                        ),
                    });
                }
                let expected = (*width as usize)
                    .checked_mul(*height as usize)
                    .and_then(|px| px.checked_mul(4))
                    .ok_or_else(|| RenderError::InvalidLayer {
                        layer_id: layer_id.to_string(),
                        reason: "RgbaTexture byte length overflow".to_string(),
                    })?;
                if pixels.len() != expected {
                    return Err(RenderError::InvalidLayer {
                        layer_id: layer_id.to_string(),
                        reason: format!(
                            "RgbaTexture buffer length {} does not match {}x{}x4 ({expected})",
                            pixels.len(),
                            width,
                            height
                        ),
                    });
                }
            }
        }
        Ok(())
    }
}

/// A single solid-fill composited visual layer inside a [`RenderGraphPlan`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderLayerSpec {
    /// Stable unique layer identifier (used for deterministic tie-breaking).
    pub layer_id: String,
    /// Stacking order (lower renders behind higher).
    pub z_index: i32,
    /// Layer opacity in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Compositing blend mode.
    pub blend_mode: BlendMode,
    /// Linear RGBA color `[r, g, b, a]` in `[0.0, 1.0]`.
    pub fill_rgba: [f32; 4],
    /// Pixel placement rectangle on canvas.
    pub bounds: PixelRect,
    /// Visibility toggle.
    pub visible: bool,
}

impl RenderLayerSpec {
    /// Validates layer invariants before graph compilation.
    pub fn validate(&self) -> RenderResult<()> {
        if self.layer_id.trim().is_empty() {
            return Err(RenderError::InvalidLayer {
                layer_id: self.layer_id.clone(),
                reason: "layer_id must not be empty".to_string(),
            });
        }
        if !self.opacity.is_finite() || !(0.0..=1.0).contains(&self.opacity) {
            return Err(RenderError::InvalidLayer {
                layer_id: self.layer_id.clone(),
                reason: format!("opacity {} must be finite and within [0.0, 1.0]", self.opacity),
            });
        }
        for c in self.fill_rgba {
            if !c.is_finite() || !(0.0..=1.0).contains(&c) {
                return Err(RenderError::InvalidLayer {
                    layer_id: self.layer_id.clone(),
                    reason: "fill_rgba components must be finite and within [0.0, 1.0]".to_string(),
                });
            }
        }
        Ok(())
    }
}

/// A generalized composited visual layer supporting both solid colors and `RgbaTexture` video frames.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompositorLayerSpec {
    /// Stable unique layer identifier (used for deterministic tie-breaking).
    pub layer_id: String,
    /// Stacking order (lower renders behind higher).
    pub z_index: i32,
    /// Layer opacity in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Compositing blend mode.
    pub blend_mode: BlendMode,
    /// Visual pixel source (solid fill or textured RGBA8 frame).
    pub source: LayerSource,
    /// Destination pixel placement rectangle on canvas.
    pub bounds: PixelRect,
    /// Visibility toggle.
    pub visible: bool,
}

impl CompositorLayerSpec {
    /// Validates layer metadata and [`LayerSource`] invariants.
    pub fn validate(&self) -> RenderResult<()> {
        if self.layer_id.trim().is_empty() {
            return Err(RenderError::InvalidLayer {
                layer_id: self.layer_id.clone(),
                reason: "layer_id must not be empty".to_string(),
            });
        }
        if !self.opacity.is_finite() || !(0.0..=1.0).contains(&self.opacity) {
            return Err(RenderError::InvalidLayer {
                layer_id: self.layer_id.clone(),
                reason: format!("opacity {} must be finite and within [0.0, 1.0]", self.opacity),
            });
        }
        self.source.validate(&self.layer_id)
    }
}

impl From<&RenderLayerSpec> for CompositorLayerSpec {
    fn from(layer: &RenderLayerSpec) -> Self {
        Self {
            layer_id: layer.layer_id.clone(),
            z_index: layer.z_index,
            opacity: layer.opacity,
            blend_mode: layer.blend_mode,
            source: LayerSource::SolidColor {
                rgba: layer.fill_rgba,
            },
            bounds: layer.bounds,
            visible: layer.visible,
        }
    }
}

impl From<RenderLayerSpec> for CompositorLayerSpec {
    fn from(layer: RenderLayerSpec) -> Self {
        Self::from(&layer)
    }
}

/// Unified render graph executed identically by both Preview and Export pipelines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderGraphPlan {
    /// Output canvas width in pixels.
    pub width: u32,
    /// Output canvas height in pixels.
    pub height: u32,
    /// Render execution mode (`Preview` or `Export`).
    pub mode: RenderMode,
    /// Linear RGBA canvas clear color in `[0.0, 1.0]`.
    pub background_rgba: [f32; 4],
    /// Unsorted or sorted list of compositing layers.
    pub layers: Vec<RenderLayerSpec>,
}

impl RenderGraphPlan {
    /// Validates canvas dimensions, background color, and every layer specification.
    pub fn validate(&self) -> RenderResult<()> {
        validate_canvas_header(self.width, self.height, self.background_rgba)?;
        for layer in &self.layers {
            layer.validate()?;
        }
        Ok(())
    }

    /// Returns visible layers sorted deterministically by `(z_index, layer_id)`.
    #[must_use]
    pub fn ordered_visible_layers(&self) -> Vec<&RenderLayerSpec> {
        let mut visible: Vec<&RenderLayerSpec> = self
            .layers
            .iter()
            .filter(|layer| layer.visible && layer.opacity > 0.0)
            .collect();
        visible.sort_by(|a, b| {
            a.z_index
                .cmp(&b.z_index)
                .then_with(|| a.layer_id.cmp(&b.layer_id))
        });
        visible
    }
}

/// Textured multi-layer render graph supporting [`LayerSource::RgbaTexture`] and solid fills.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompositeGraphPlan {
    /// Output canvas width in pixels.
    pub width: u32,
    /// Output canvas height in pixels.
    pub height: u32,
    /// Render execution mode (`Preview` or `Export`).
    pub mode: RenderMode,
    /// Linear RGBA canvas clear color in `[0.0, 1.0]`.
    pub background_rgba: [f32; 4],
    /// Unsorted or sorted list of compositing layers (solid or textured).
    pub layers: Vec<CompositorLayerSpec>,
}

impl CompositeGraphPlan {
    /// Validates canvas dimensions, background color, and every layer specification.
    pub fn validate(&self) -> RenderResult<()> {
        validate_canvas_header(self.width, self.height, self.background_rgba)?;
        for layer in &self.layers {
            layer.validate()?;
        }
        Ok(())
    }

    /// Returns visible layers sorted deterministically by `(z_index, layer_id)`.
    #[must_use]
    pub fn ordered_visible_layers(&self) -> Vec<&CompositorLayerSpec> {
        let mut visible: Vec<&CompositorLayerSpec> = self
            .layers
            .iter()
            .filter(|layer| layer.visible && layer.opacity > 0.0)
            .collect();
        visible.sort_by(|a, b| {
            a.z_index
                .cmp(&b.z_index)
                .then_with(|| a.layer_id.cmp(&b.layer_id))
        });
        visible
    }
}

impl From<&RenderGraphPlan> for CompositeGraphPlan {
    fn from(plan: &RenderGraphPlan) -> Self {
        Self {
            width: plan.width,
            height: plan.height,
            mode: plan.mode,
            background_rgba: plan.background_rgba,
            layers: plan.layers.iter().map(CompositorLayerSpec::from).collect(),
        }
    }
}

impl From<RenderGraphPlan> for CompositeGraphPlan {
    fn from(plan: RenderGraphPlan) -> Self {
        Self::from(&plan)
    }
}

fn validate_canvas_header(width: u32, height: u32, background_rgba: [f32; 4]) -> RenderResult<()> {
    if width == 0 || height == 0 {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: "canvas width and height must be greater than zero".to_string(),
        });
    }
    for c in background_rgba {
        if !c.is_finite() || !(0.0..=1.0).contains(&c) {
            return Err(RenderError::InvalidArgument(
                "background_rgba components must be finite and within [0.0, 1.0]".to_string(),
            ));
        }
    }
    Ok(())
}
