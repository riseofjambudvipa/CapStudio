// SPDX-License-Identifier: Apache-2.0

//! Temporal Magic Erase Engine (`M29.2`): Clean-Room Apache-2.0 object/watermark/person
//! removal combining interactive brush/box mask rasterization, scene-cut-safe neighbor
//! patch propagation with collar-ring affine photometric gain/bias compensation,
//! Telea FMM spatial residual fallback (`inpaint_telea_rgba8`), and feathered seam
//! compositing. Zero external ML weights or non-commercial dependencies.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::telea_inpaint::{MAX_EPSILON_RADIUS, MAX_MASK_DILATE_PX};

/// Maximum neighbor frames evaluated on each side of the target frame.
pub const MAX_MAGIC_ERASE_NEIGHBORS: usize = 8;
/// Maximum number of interactive brush strokes accepted in one request.
pub const MAX_MAGIC_ERASE_STROKES: usize = 128;
/// Maximum number of points per brush stroke.
pub const MAX_STROKE_POINTS: usize = 512;
/// Maximum rectangular masks accepted in one request.
pub const MAX_MAGIC_ERASE_BOXES: usize = 32;
/// Maximum feathered blend width in pixels.
pub const MAX_MAGIC_ERASE_FEATHER_PX: u32 = 12;

/// Normalized 2D brush stroke (`0.0..=1.0` coordinates) painted by the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagicEraseStroke {
    /// Ordered stroke vertices in normalized `[0.0, 1.0]` frame coordinates.
    pub points: Vec<[f32; 2]>,
    /// Brush radius as a fraction of `min(width, height)` (`0.002..=0.25`).
    pub radius_norm: f32,
    /// When `true`, subtracts from the mask (eraser tool) instead of adding.
    pub is_eraser: bool,
}

/// Normalized axis-aligned bounding box mask (`0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MagicEraseBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Neighbor frame with pre-aligned RGBA8 pixels, mask, and frame delta from target.
#[derive(Debug, Clone, PartialEq)]
pub struct TemporalNeighborFrame<'a> {
    /// Signed temporal frame offset relative to target (e.g., `-2, -1, +1, +2`).
    pub frame_delta: i32,
    /// Neighbor RGBA8 frame buffer (`width * height * 4` bytes).
    pub rgba: &'a [u8],
    /// Neighbor object mask (`width * height` floats in `[0.0, 1.0]`).
    pub mask_alpha: &'a [f32],
}

/// Configuration for `run_temporal_magic_erase_rgba8`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagicEraseConfig {
    /// Telea spatial residual inpaint radius (`1..=8`, default `4`).
    pub telea_radius: u32,
    /// Mask dilation radius in pixels (`0..=5`, default `2`).
    pub dilate_px: u32,
    /// Feathered seam blend width in pixels (`0..=12`, default `2`).
    pub feather_px: u32,
    /// Collar ring thickness around the mask used for photometric gain/bias matching (`2..=12`).
    pub collar_px: u32,
    /// Scene-cut MAD threshold (`0.05..=0.9`, default `0.35`): neighbors exceeding this are skipped.
    pub scene_cut_mad_threshold: f32,
    /// Temporal Gaussian sigma in frames (`0.5..=8.0`, default `2.0`).
    pub temporal_sigma: f32,
    /// Interactive brush strokes to rasterize into the mask.
    pub strokes: Vec<MagicEraseStroke>,
    /// Optional rectangular masks (e.g., watermark / logo boxes).
    pub boxes: Vec<MagicEraseBox>,
}

impl Default for MagicEraseConfig {
    fn default() -> Self {
        Self {
            telea_radius: 4,
            dilate_px: 2,
            feather_px: 2,
            collar_px: 4,
            scene_cut_mad_threshold: 0.35,
            temporal_sigma: 2.0,
            strokes: Vec::new(),
            boxes: Vec::new(),
        }
    }
}

impl MagicEraseConfig {
    /// Validates all parameters fail-closed before allocation.
    pub fn validate(&self) -> VfxResult<()> {
        if self.telea_radius == 0 || self.telea_radius > MAX_EPSILON_RADIUS {
            return Err(VfxError::InvalidConfig {
                reason: "telea_radius must be in 1..=8",
            });
        }
        if self.dilate_px > MAX_MASK_DILATE_PX {
            return Err(VfxError::InvalidConfig {
                reason: "dilate_px exceeds maximum of 5",
            });
        }
        if self.feather_px > MAX_MAGIC_ERASE_FEATHER_PX {
            return Err(VfxError::InvalidConfig {
                reason: "feather_px exceeds maximum of 12",
            });
        }
        if self.collar_px < 2 || self.collar_px > 12 {
            return Err(VfxError::InvalidConfig {
                reason: "collar_px must be in 2..=12",
            });
        }
        if !self.scene_cut_mad_threshold.is_finite()
            || !(0.05..=0.90).contains(&self.scene_cut_mad_threshold)
        {
            return Err(VfxError::InvalidConfig {
                reason: "scene_cut_mad_threshold must be in 0.05..=0.90",
            });
        }
        if !self.temporal_sigma.is_finite() || !(0.5..=8.0).contains(&self.temporal_sigma) {
            return Err(VfxError::InvalidConfig {
                reason: "temporal_sigma must be in 0.5..=8.0",
            });
        }
        validate_strokes_and_boxes(&self.strokes, &self.boxes)
    }
}

/// Validates brush strokes and box masks before rasterization or inpainting.
pub(crate) fn validate_strokes_and_boxes(
    strokes: &[MagicEraseStroke],
    boxes: &[MagicEraseBox],
) -> VfxResult<()> {
    if strokes.len() > MAX_MAGIC_ERASE_STROKES {
        return Err(VfxError::InvalidConfig {
            reason: "too many magic erase brush strokes (max 128)",
        });
    }
    if boxes.len() > MAX_MAGIC_ERASE_BOXES {
        return Err(VfxError::InvalidConfig {
            reason: "too many magic erase boxes (max 32)",
        });
    }
    for s in strokes {
        if s.points.is_empty() || s.points.len() > MAX_STROKE_POINTS {
            return Err(VfxError::InvalidConfig {
                reason: "brush stroke must have 1..=512 points",
            });
        }
        if !s.radius_norm.is_finite() || !(0.002..=0.25).contains(&s.radius_norm) {
            return Err(VfxError::InvalidConfig {
                reason: "brush radius_norm must be in 0.002..=0.25",
            });
        }
        for &[x, y] in &s.points {
            if !x.is_finite() || !y.is_finite() {
                return Err(VfxError::InvalidConfig {
                    reason: "brush stroke coordinates must be finite",
                });
            }
        }
    }
    for b in boxes {
        if !b.x.is_finite()
            || !b.y.is_finite()
            || !b.width.is_finite()
            || !b.height.is_finite()
            || b.width <= 0.0
            || b.height <= 0.0
        {
            return Err(VfxError::InvalidConfig {
                reason: "magic erase box dimensions must be finite and positive",
            });
        }
    }
    Ok(())
}

/// Telemetry returned by `run_temporal_magic_erase_rgba8`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagicEraseMetrics {
    pub width: u32,
    pub height: u32,
    pub total_masked_pixels: usize,
    pub temporal_filled_pixels: usize,
    pub spatial_fallback_pixels: usize,
    pub neighbors_considered: usize,
    pub neighbors_used: usize,
    pub neighbors_rejected_scene_cut: usize,
    pub mean_collar_gain: f32,
    pub identity_bypass: bool,
}

/// Output of `run_temporal_magic_erase_rgba8`.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEraseResult {
    pub rgba: Vec<u8>,
    pub effective_mask: Vec<f32>,
    pub metrics: MagicEraseMetrics,
}

