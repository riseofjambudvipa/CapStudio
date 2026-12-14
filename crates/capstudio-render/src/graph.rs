// SPDX-License-Identifier: Apache-2.0

//! Unified 1:1 GPU Preview = Export render graph specification.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};

/// Execution target for a [`RenderGraphPlan`]. Both modes evaluate identical math & layer order.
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

/// A single composited visual layer inside a [`RenderGraphPlan`].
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
        if self.width == 0 || self.height == 0 {
            return Err(RenderError::InvalidDimensions {
                width: self.width,
                height: self.height,
                reason: "canvas width and height must be greater than zero".to_string(),
            });
        }
        for c in self.background_rgba {
            if !c.is_finite() || !(0.0..=1.0).contains(&c) {
                return Err(RenderError::InvalidArgument(
                    "background_rgba components must be finite and within [0.0, 1.0]".to_string(),
                ));
            }
        }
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
