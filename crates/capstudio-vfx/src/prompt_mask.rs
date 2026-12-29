// SPDX-License-Identifier: Apache-2.0
//! Interactive Prompt-to-Mask object segmentation: point/box prompt validation,
//! pluggable `MaskDecoderBackend` trait (for SAM 2.1 Tiny INT8 ONNX or pure-Rust
//! bilateral color-affinity decoding), and guided-filter matte edge refinement.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::guided_filter_matte::{GuidedMatteConfig, refine_matte_rgba8};

/// Maximum supported width or height for Prompt-to-Mask (`2048 px`).
pub const MAX_PROMPT_MASK_DIM: u32 = 2_048;

/// Maximum supported pixel count per frame (`2048 * 2048 = 4,194,304 px`).
pub const MAX_PROMPT_MASK_PIXELS: usize = 4_194_304;

/// Maximum interactive point prompts per keyframe.
pub const MAX_PROMPT_POINTS: usize = 64;

/// Maximum interactive bounding-box prompts per keyframe.
pub const MAX_PROMPT_BOXES: usize = 16;

/// Foreground or background semantic label for a point click prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptPointLabel {
    /// Positive point inside the target subject.
    Foreground,
    /// Negative point excluding background regions.
    Background,
}

/// Normalized interactive click prompt (`[0.0, 1.0]`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PromptPoint {
    /// Horizontal normalized coordinate in `[0.0, 1.0]`.
    pub x_norm: f32,
    /// Vertical normalized coordinate in `[0.0, 1.0]`.
    pub y_norm: f32,
    /// Foreground or background label.
    pub label: PromptPointLabel,
}

/// Normalized interactive bounding-box prompt (`[0.0, 1.0]`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PromptBox {
    /// Left normalized X coordinate in `[0.0, 1.0)`.
    pub x_norm: f32,
    /// Top normalized Y coordinate in `[0.0, 1.0)`.
    pub y_norm: f32,
    /// Positive normalized box width (`x_norm + width_norm <= 1.0`).
    pub width_norm: f32,
    /// Positive normalized box height (`y_norm + height_norm <= 1.0`).
    pub height_norm: f32,
}

/// Combined point and box prompt set for keyframe object segmentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaskPromptSet {
    /// Interactive click prompts (`<= MAX_PROMPT_POINTS`).
    pub points: Vec<PromptPoint>,
    /// Interactive box prompts (`<= MAX_PROMPT_BOXES`).
    pub boxes: Vec<PromptBox>,
}

impl MaskPromptSet {
    /// Validate all prompt coordinates and bounds fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if self.points.is_empty() && self.boxes.is_empty() {
            return Err(VfxError::InvalidConfig {
                reason: "prompt set must contain at least one point or box",
            });
        }
        if self.points.len() > MAX_PROMPT_POINTS {
            return Err(VfxError::InvalidConfig {
                reason: "prompt points exceed MAX_PROMPT_POINTS (64)",
            });
        }
        if self.boxes.len() > MAX_PROMPT_BOXES {
            return Err(VfxError::InvalidConfig {
                reason: "prompt boxes exceed MAX_PROMPT_BOXES (16)",
            });
        }
        for p in &self.points {
            if !p.x_norm.is_finite()
                || !p.y_norm.is_finite()
                || !(0.0..=1.0).contains(&p.x_norm)
                || !(0.0..=1.0).contains(&p.y_norm)
            {
                return Err(VfxError::InvalidConfig {
                    reason: "prompt point coordinates must be finite and in 0.0..=1.0",
                });
            }
        }
        for b in &self.boxes {
            if !b.x_norm.is_finite()
                || !b.y_norm.is_finite()
                || !b.width_norm.is_finite()
                || !b.height_norm.is_finite()
                || b.x_norm < 0.0
                || b.y_norm < 0.0
                || b.width_norm <= 0.0
                || b.height_norm <= 0.0
                || b.x_norm + b.width_norm > 1.000_1
                || b.y_norm + b.height_norm > 1.000_1
            {
                return Err(VfxError::InvalidConfig {
                    reason: "prompt box must be finite, positive, and inside [0.0, 1.0]",
                });
            }
        }
        Ok(())
    }
}

/// Configuration for Prompt-to-Mask keyframe decoding and guided-filter edge refinement.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PromptMaskConfig {
    /// Color-affinity standard deviation in normalized RGB (`(0.01, 1.0]`).
    pub coarse_sigma_color: f32,
    /// Guided-filter matte edge refinement parameters.
    pub guided: GuidedMatteConfig,
    /// Alpha threshold used for foreground coverage metrics (`[0.0, 1.0]`).
    pub min_alpha_threshold: f32,
}

impl Default for PromptMaskConfig {
    fn default() -> Self {
        Self {
            coarse_sigma_color: 0.18,
            guided: GuidedMatteConfig::default(),
            min_alpha_threshold: 0.5,
        }
    }
}

impl PromptMaskConfig {
    /// Validate all fields fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if !self.coarse_sigma_color.is_finite()
            || self.coarse_sigma_color <= 0.01
            || self.coarse_sigma_color > 1.0
        {
            return Err(VfxError::InvalidConfig {
                reason: "coarse_sigma_color must be finite and in (0.01, 1.0]",
            });
        }
        if !self.min_alpha_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.min_alpha_threshold)
        {
            return Err(VfxError::InvalidConfig {
                reason: "min_alpha_threshold must be finite and in 0.0..=1.0",
            });
        }
        self.guided.validate()?;
        Ok(())
    }
}

/// Immutable R8 alpha strip (`1 byte/pixel`) keyed by a 32-byte SHA-256 digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct R8AlphaStrip {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Zero-based frame index.
    pub frame_index: u32,
    /// R8 alpha values (`width * height` bytes).
    pub data: Vec<u8>,
    /// Deterministic SHA-256 content-addressed cache key.
    pub key_sha256: [u8; 32],
}

impl R8AlphaStrip {
    /// Lowercase 64-character hex representation of `key_sha256`.
    pub fn key_hex(&self) -> String {
        let mut s = String::with_capacity(64);
        for b in self.key_sha256 {
            use std::fmt::Write;
            let _ = write!(&mut s, "{b:02x}");
        }
        s
    }
}

/// Pluggable keyframe segmentation backend (SAM 2.1 Tiny INT8 ONNX or pure-Rust CPU).
pub trait MaskDecoderBackend {
    /// Produce a coarse `[0.0, 1.0]` mask (`width * height` floats) for one RGBA8 keyframe.
    fn decode_keyframe_mask(
        &self,
        rgba8: &[u8],
        width: u32,
        height: u32,
        prompts: &MaskPromptSet,
        config: &PromptMaskConfig,
    ) -> VfxResult<Vec<f32>>;
}

/// Deterministic zero-dependency CPU bilateral color-affinity + box-prior decoder.
#[derive(Debug, Clone, Copy, Default)]
pub struct BilateralPromptDecoder;

impl MaskDecoderBackend for BilateralPromptDecoder {
    fn decode_keyframe_mask(
        &self,
        rgba8: &[u8],
        width: u32,
        height: u32,
        prompts: &MaskPromptSet,
        config: &PromptMaskConfig,
    ) -> VfxResult<Vec<f32>> {
        validate_frame_rgba8(rgba8, width, height)?;
        prompts.validate()?;
        config.validate()?;

        let w = width as usize;
        let h = height as usize;
        let inv_2sig2 = 0.5 / (config.coarse_sigma_color * config.coarse_sigma_color);

        let mut fg_seeds: Vec<[f32; 3]> = Vec::new();
        let mut bg_seeds: Vec<[f32; 3]> = Vec::new();
        for p in &prompts.points {
            let px = ((p.x_norm * (w - 1) as f32).round() as usize).min(w - 1);
            let py = ((p.y_norm * (h - 1) as f32).round() as usize).min(h - 1);
            let rgb = sample_rgb_norm(rgba8, py * w + px);
            match p.label {
                PromptPointLabel::Foreground => fg_seeds.push(rgb),
                PromptPointLabel::Background => bg_seeds.push(rgb),
            }
        }
        for b in &prompts.boxes {
            let cx = (((b.x_norm + b.width_norm * 0.5) * (w - 1) as f32).round() as usize).min(w - 1);
            let cy = (((b.y_norm + b.height_norm * 0.5) * (h - 1) as f32).round() as usize).min(h - 1);
            fg_seeds.push(sample_rgb_norm(rgba8, cy * w + cx));
        }

        let mut mask = vec![0.0_f32; w * h];
        for y in 0..h {
            let yn = if h > 1 { y as f32 / (h - 1) as f32 } else { 0.0 };
            for x in 0..w {
                let xn = if w > 1 { x as f32 / (w - 1) as f32 } else { 0.0 };
                let idx = y * w + x;
                let rgb = sample_rgb_norm(rgba8, idx);

                let in_box = prompts.boxes.is_empty()
                    || prompts.boxes.iter().any(|b| {
                        xn >= b.x_norm
                            && xn <= b.x_norm + b.width_norm
                            && yn >= b.y_norm
                            && yn <= b.y_norm + b.height_norm
                    });
                if !in_box {
                    mask[idx] = 0.0;
                    continue;
                }

                let fg_sim = fg_seeds
                    .iter()
                    .map(|s| (-color_dist_sq(rgb, *s) * inv_2sig2).exp())
                    .fold(0.0_f32, f32::max);
                let bg_sim = bg_seeds
                    .iter()
                    .map(|s| (-color_dist_sq(rgb, *s) * inv_2sig2).exp())
                    .fold(0.0_f32, f32::max);

                let score = if bg_seeds.is_empty() {
                    fg_sim
                } else {
                    fg_sim / (fg_sim + bg_sim + 1e-4)
                };
                mask[idx] = score.clamp(0.0, 1.0);
            }
        }
        Ok(mask)
    }
}

/// Decode a keyframe mask via `backend` and refine edges using `guided_filter_matte`.
pub fn generate_refined_keyframe_mask(
    rgba8: &[u8],
    width: u32,
    height: u32,
    prompts: &MaskPromptSet,
    config: &PromptMaskConfig,
    backend: &dyn MaskDecoderBackend,
) -> VfxResult<Vec<u8>> {
    validate_frame_rgba8(rgba8, width, height)?;
    prompts.validate()?;
    config.validate()?;
    let coarse = backend.decode_keyframe_mask(rgba8, width, height, prompts, config)?;
    let refined = refine_matte_rgba8(rgba8, &coarse, width, height, &config.guided)?;
    Ok(refined
        .refined_alpha
        .iter()
        .map(|&a| (a.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect())
}

/// Validate frame dimensions and RGBA8 buffer size against DoS caps.
pub(crate) fn validate_frame_rgba8(rgba8: &[u8], width: u32, height: u32) -> VfxResult<()> {
    if width == 0 || height == 0 || width > MAX_PROMPT_MASK_DIM || height > MAX_PROMPT_MASK_DIM {
        return Err(VfxError::InvalidConfig {
            reason: "prompt mask dimensions must be in 1..=2048",
        });
    }
    let pixels = (width as usize).saturating_mul(height as usize);
    if pixels > MAX_PROMPT_MASK_PIXELS {
        return Err(VfxError::InvalidConfig {
            reason: "prompt mask pixel count exceeds MAX_PROMPT_MASK_PIXELS",
        });
    }
    if rgba8.len() != pixels.saturating_mul(4) {
        return Err(VfxError::InvalidConfig {
            reason: "RGBA8 buffer length does not match width * height * 4",
        });
    }
    Ok(())
}

#[inline]
fn sample_rgb_norm(rgba8: &[u8], idx: usize) -> [f32; 3] {
    let b = idx * 4;
    [
        f32::from(rgba8[b]) / 255.0,
        f32::from(rgba8[b + 1]) / 255.0,
        f32::from(rgba8[b + 2]) / 255.0,
    ]
}

#[inline]
fn color_dist_sq(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dr = a[0] - b[0];
    let dg = a[1] - b[1];
    let db = a[2] - b[2];
    dr * dr + dg * dg + db * db
}
