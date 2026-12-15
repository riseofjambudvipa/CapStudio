// SPDX-License-Identifier: Apache-2.0

//! Perceptual visual regression gate powered by `ssimulacra2` (`BSD-2-Clause`) for
//! WGSL transition / 3D LUT / codec outputs and `image-compare` (`MIT`) `rgba_hybrid_compare`
//! for alpha-composited kinetic captions and UHD emoji overlays.

use capstudio_shaders::{CubeLut3D, TransitionKind, TransitionUniforms, eval_transition_rgba8};
use image::RgbaImage;
use image_compare::rgba_hybrid_compare;
use serde::{Deserialize, Serialize};
use ssimulacra2::{ColorPrimaries, Rgb, TransferCharacteristic, compute_frame_ssimulacra2};

use crate::error::{QaError, QaResult};

/// Maximum frame dimension permitted in headless CI golden comparisons (`4K` UHD).
pub const MAX_QA_DIMENSION: usize = 3840;

/// Minimum frame dimension required by `ssimulacra2` (`8x8`).
pub const MIN_SSIMULACRA2_DIMENSION: usize = 8;

/// Pass/fail thresholds for perceptual golden-frame regression checks.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VisualRegressionThresholds {
    /// Minimum acceptable SSIMULACRA2 score (`<= 100.0`; higher is better).
    pub min_ssimulacra2: f64,
    /// Minimum acceptable `rgba_hybrid_compare` similarity score in `[0.0, 1.0]`.
    pub min_rgba_hybrid_score: f64,
}

impl VisualRegressionThresholds {
    /// Strict golden threshold for deterministic WGSL shaders, 3D LUTs, and alpha overlays.
    pub const fn strict_shader_golden() -> Self {
        Self {
            min_ssimulacra2: 90.0,
            min_rgba_hybrid_score: 0.99,
        }
    }

    /// Perceptual threshold for lossy hardware/software codec outputs.
    pub const fn lossy_codec_gate() -> Self {
        Self {
            min_ssimulacra2: 75.0,
            min_rgba_hybrid_score: 0.95,
        }
    }

    /// Validates that thresholds are finite and within domain bounds.
    pub fn validate(&self) -> QaResult<()> {
        if !self.min_ssimulacra2.is_finite() || self.min_ssimulacra2 > 100.0 {
            return Err(QaError::InvalidThreshold {
                field: "min_ssimulacra2",
                reason: "must be finite and <= 100.0".to_string(),
            });
        }
        if !self.min_rgba_hybrid_score.is_finite()
            || !(0.0..=1.0).contains(&self.min_rgba_hybrid_score)
        {
            return Err(QaError::InvalidThreshold {
                field: "min_rgba_hybrid_score",
                reason: "must be finite and in [0.0, 1.0]".to_string(),
            });
        }
        Ok(())
    }
}

/// Structured result from comparing a candidate frame against a golden reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualRegressionReport {
    /// Case identifier (e.g. `"wgsl_dissolve_mid"`, `"caption_emoji_alpha"`).
    pub case_name: String,
    /// Frame width in pixels.
    pub width: usize,
    /// Frame height in pixels.
    pub height: usize,
    /// SSIMULACRA2 perceptual quality score (`100.0` = bit-exact).
    pub ssimulacra2_score: f64,
    /// `image-compare` `rgba_hybrid_compare` score in `[0.0, 1.0]` (`1.0` = identical).
    pub rgba_hybrid_score: f64,
    /// Thresholds enforced during evaluation.
    pub thresholds: VisualRegressionThresholds,
    /// True iff both perceptual scores meet or exceed their configured thresholds.
    pub passed: bool,
}

fn validate_rgba_pair(
    reference_rgba: &[u8],
    candidate_rgba: &[u8],
    width: usize,
    height: usize,
) -> QaResult<()> {
    if width < MIN_SSIMULACRA2_DIMENSION
        || height < MIN_SSIMULACRA2_DIMENSION
        || width > MAX_QA_DIMENSION
        || height > MAX_QA_DIMENSION
    {
        return Err(QaError::InvalidDimensions {
            width,
            height,
            reason: format!(
                "must be within {MIN_SSIMULACRA2_DIMENSION}..={MAX_QA_DIMENSION} on each axis"
            ),
        });
    }
    let expected = width
        .checked_mul(height)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| QaError::InvalidDimensions {
            width,
            height,
            reason: "pixel buffer size overflow".to_string(),
        })?;
    if reference_rgba.len() != expected {
        return Err(QaError::BufferLengthMismatch {
            expected,
            actual: reference_rgba.len(),
        });
    }
    if candidate_rgba.len() != expected {
        return Err(QaError::BufferLengthMismatch {
            expected,
            actual: candidate_rgba.len(),
        });
    }
    Ok(())
}

fn rgba8_to_ssimulacra2_rgb(rgba: &[u8], width: usize, height: usize) -> QaResult<Rgb> {
    let mut rgb_pixels = Vec::with_capacity(width * height);
    for px in rgba.as_chunks::<4>().0 {
        let a = f32::from(px[3]) / 255.0;
        let r = (f32::from(px[0]) / 255.0) * a;
        let g = (f32::from(px[1]) / 255.0) * a;
        let b = (f32::from(px[2]) / 255.0) * a;
        rgb_pixels.push([r, g, b]);
    }
    Rgb::new(
        rgb_pixels,
        width,
        height,
        TransferCharacteristic::SRGB,
        ColorPrimaries::BT709,
    )
    .map_err(|e| QaError::PerceptualMetric(format!("ssimulacra2 Rgb init failed: {e}")))
}

/// Computes the SSIMULACRA2 perceptual similarity score (`<= 100.0`) between two `RGBA8` frames.
pub fn compare_rgb_ssimulacra2(
    reference_rgba: &[u8],
    candidate_rgba: &[u8],
    width: usize,
    height: usize,
) -> QaResult<f64> {
    validate_rgba_pair(reference_rgba, candidate_rgba, width, height)?;
    let ref_rgb = rgba8_to_ssimulacra2_rgb(reference_rgba, width, height)?;
    let cand_rgb = rgba8_to_ssimulacra2_rgb(candidate_rgba, width, height)?;
    compute_frame_ssimulacra2(ref_rgb, cand_rgb)
        .map_err(|e| QaError::PerceptualMetric(format!("ssimulacra2 failed: {e}")))
}

/// Computes `image-compare::rgba_hybrid_compare` similarity in `[0.0, 1.0]` for alpha-composited
/// overlays (captions, stickers, and UHD emoji layers).
pub fn compare_rgba_hybrid(
    reference_rgba: &[u8],
    candidate_rgba: &[u8],
    width: usize,
    height: usize,
) -> QaResult<f64> {
    validate_rgba_pair(reference_rgba, candidate_rgba, width, height)?;
    let ref_img = RgbaImage::from_raw(width as u32, height as u32, reference_rgba.to_vec())
        .ok_or_else(|| QaError::PerceptualMetric("failed to build reference RgbaImage".into()))?;
    let cand_img = RgbaImage::from_raw(width as u32, height as u32, candidate_rgba.to_vec())
        .ok_or_else(|| QaError::PerceptualMetric("failed to build candidate RgbaImage".into()))?;
    let sim = rgba_hybrid_compare(&ref_img, &cand_img)
        .map_err(|e| QaError::PerceptualMetric(format!("rgba_hybrid_compare failed: {e}")))?;
    Ok(sim.score)
}

/// Runs both `ssimulacra2` and `rgba_hybrid_compare` against configured thresholds.
pub fn evaluate_golden_frame(
    case_name: impl Into<String>,
    reference_rgba: &[u8],
    candidate_rgba: &[u8],
    width: usize,
    height: usize,
    thresholds: VisualRegressionThresholds,
) -> QaResult<VisualRegressionReport> {
    thresholds.validate()?;
    let ssimulacra2_score = compare_rgb_ssimulacra2(reference_rgba, candidate_rgba, width, height)?;
    let rgba_hybrid_score = compare_rgba_hybrid(reference_rgba, candidate_rgba, width, height)?;
    let passed = ssimulacra2_score >= thresholds.min_ssimulacra2
        && rgba_hybrid_score >= thresholds.min_rgba_hybrid_score;
    Ok(VisualRegressionReport {
        case_name: case_name.into(),
        width,
        height,
        ssimulacra2_score,
        rgba_hybrid_score,
        thresholds,
        passed,
    })
}

/// Generates a deterministic color-gradient test frame for shader/LUT regression suites.
pub fn generate_gradient_rgba8(width: usize, height: usize, phase: u8) -> QaResult<Vec<u8>> {
    if width < MIN_SSIMULACRA2_DIMENSION || height < MIN_SSIMULACRA2_DIMENSION {
        return Err(QaError::InvalidDimensions {
            width,
            height,
            reason: "below minimum QA dimension".into(),
        });
    }
    let mut out = vec![0u8; width * height * 4];
    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) * 4;
            let r = (((x * 255) / (width - 1)) as u8).wrapping_add(phase);
            let g = (((y * 255) / (height - 1)) as u8).wrapping_add(phase / 2);
            let b = ((((x + y) * 127) / (width + height - 2)) as u8).saturating_add(40);
            out[idx] = r;
            out[idx + 1] = g;
            out[idx + 2] = b;
            out[idx + 3] = 255;
        }
    }
    Ok(out)
}

/// Renders a deterministic `capstudio-shaders` linear-light transition frame for golden QA.
pub fn render_transition_golden_rgba8(
    kind: TransitionKind,
    progress: f32,
    width: usize,
    height: usize,
) -> QaResult<Vec<u8>> {
    let a = generate_gradient_rgba8(width, height, 0)?;
    let b = generate_gradient_rgba8(width, height, 96)?;
    let uniforms = TransitionUniforms {
        progress,
        direction: [1.0, 0.0],
        intensity: 1.0,
        feather: 0.08,
        aspect: width as f32 / height as f32,
    };
    eval_transition_rgba8(kind, &a, &b, width as u32, height as u32, &uniforms)
        .map_err(|e| QaError::RenderEvaluation(e.to_string()))
}

/// Applies a `CubeLut3D` across a deterministic gradient frame for 3D LUT golden QA.
pub fn render_cube_lut_golden_rgba8(
    lut: &CubeLut3D,
    intensity: f32,
    width: usize,
    height: usize,
) -> QaResult<Vec<u8>> {
    let mut frame = generate_gradient_rgba8(width, height, 12)?;
    lut.apply_rgba8(&mut frame, intensity)
        .map_err(|e| QaError::RenderEvaluation(e.to_string()))?;
    Ok(frame)
}
