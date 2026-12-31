// SPDX-License-Identifier: Apache-2.0

//! Closed multi-subpath cubic Bézier rotoscoping spline evaluator and feathered mask rasterizer.
//!
//! Supports De Casteljau flatness-adaptive subdivision, W3C SVG 2 `NonZero` and `EvenOdd`
//! winding rules, hole-cutout contours, exact signed-distance inner/outer feather ramps,
//! keyframed vertex and `Affine2D`/`Homography3x3` transform interpolation, boolean combine
//! modes (`Add`, `Subtract`, `Intersect`), and fail-closed 8K bounds guards.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::planar_homography::{Homography3x3, Point2D};
pub use crate::roto_bezier_sdf::{
    MAX_TOTAL_ROTO_SEGMENTS,Affine2D, RotoTransform};
use crate::roto_bezier_sdf::{
    combine_alpha_layer, compute_metrics, rasterize_contours_into_buffer, transform_vertices,
    FlattenedContour,
};

/// Maximum supported mask dimension (8K UHD width ceiling).
pub const MAX_ROTO_DIM: u32 = 8192;
/// Maximum supported total pixel count (8K UHD = 7680 x 4320 ~ 33.18M).
pub const MAX_ROTO_PIXELS: usize = 33_554_432;
/// Maximum permitted subpaths per mask specification.
pub const MAX_ROTO_SUBPATHS: usize = 64;
/// Maximum permitted control vertices per contour.
pub const MAX_ROTO_VERTICES: usize = 512;
/// Maximum permitted hole contours per subpath.
pub const MAX_ROTO_HOLES: usize = 32;
/// Maximum permitted keyframes per subpath.
pub const MAX_ROTO_KEYFRAMES: usize = 256;
/// Maximum permitted De Casteljau subdivision depth.
pub const MAX_ROTO_SUBDIVISION_DEPTH: u8 = 10;
/// Maximum permitted inner or outer feather radius in pixels.
pub const MAX_ROTO_FEATHER_PX: f64 = 512.0;

/// Tangent continuity mode for a cubic Bézier rotoscoping vertex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RotoTangentMode {
    #[default]
    Corner,
    Smooth,
    Symmetric,
}

/// Control vertex of a closed cubic Bézier spline with relative tangent handle offsets.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RotoVertex {
    pub anchor: Point2D,
    pub in_offset: Point2D,
    pub out_offset: Point2D,
    #[serde(default)]
    pub tangent_mode: RotoTangentMode,
}

impl RotoVertex {
    /// Creates a sharp corner vertex with zero-length tangent handles.
    pub fn corner(x: f64, y: f64) -> Self {
        Self {
            anchor: Point2D { x, y },
            in_offset: Point2D { x: 0.0, y: 0.0 },
            out_offset: Point2D { x: 0.0, y: 0.0 },
            tangent_mode: RotoTangentMode::Corner,
        }
    }

    /// Creates a smooth vertex with explicit incoming and outgoing relative handle offsets.
    pub fn smooth(anchor: Point2D, in_offset: Point2D, out_offset: Point2D) -> Self {
        Self { anchor, in_offset, out_offset, tangent_mode: RotoTangentMode::Smooth }
    }

    /// Creates a symmetric vertex where `in_offset = -out_offset`.
    pub fn symmetric(anchor: Point2D, out_offset: Point2D) -> Self {
        Self {
            anchor,
            in_offset: Point2D { x: -out_offset.x, y: -out_offset.y },
            out_offset,
            tangent_mode: RotoTangentMode::Symmetric,
        }
    }

    fn validate(&self) -> VfxResult<()> {
        let coords = [
            self.anchor.x,
            self.anchor.y,
            self.in_offset.x,
            self.in_offset.y,
            self.out_offset.x,
            self.out_offset.y,
        ];
        if !coords.iter().all(|v| v.is_finite()) {
            return Err(VfxError::InvalidConfig {
                reason: "roto vertex coordinates and handles must be finite",
            });
        }
        Ok(())
    }

    fn lerp(a: &Self, b: &Self, t: f64) -> Self {
        let mix = |u: f64, v: f64| u + (v - u) * t;
        Self {
            anchor: Point2D { x: mix(a.anchor.x, b.anchor.x), y: mix(a.anchor.y, b.anchor.y) },
            in_offset: Point2D {
                x: mix(a.in_offset.x, b.in_offset.x),
                y: mix(a.in_offset.y, b.in_offset.y),
            },
            out_offset: Point2D {
                x: mix(a.out_offset.x, b.out_offset.x),
                y: mix(a.out_offset.y, b.out_offset.y),
            },
            tangent_mode: a.tangent_mode,
        }
    }
}

/// W3C SVG 2 polygon winding fill rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RotoFillRule {
    #[default]
    NonZero,
    EvenOdd,
}

/// Boolean combine mode for compositing multiple rotoscoping subpaths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RotoCombineMode {
    #[default]
    Add,
    Subtract,
    Intersect,
}

/// Falloff profile for the inner/outer SDF feather ramp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RotoFeatherFalloff {
    Linear,
    #[default]
    Smoothstep,
}

/// Time-stamped spline pose and transform keyframe for animated rotoscoping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RotoKeyframe {
    pub time_sec: f64,
    pub vertices: Vec<RotoVertex>,
    #[serde(default)]
    pub transform: RotoTransform,
}

/// Single closed cubic Bézier rotoscoping subpath (with optional interior hole contours).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RotoSubpath {
    pub id: String,
    pub vertices: Vec<RotoVertex>,
    #[serde(default)]
    pub holes: Vec<Vec<RotoVertex>>,
    #[serde(default)]
    pub keyframes: Vec<RotoKeyframe>,
    #[serde(default)]
    pub transform: RotoTransform,
    #[serde(default)]
    pub fill_rule: RotoFillRule,
    #[serde(default)]
    pub combine_mode: RotoCombineMode,
    #[serde(default)]
    pub inner_feather_px: f64,
    #[serde(default)]
    pub outer_feather_px: f64,
    #[serde(default)]
    pub feather_falloff: RotoFeatherFalloff,
    pub opacity: f32,
    #[serde(default)]
    pub inverted: bool,
}

impl RotoSubpath {
    /// Validates all vertices, holes, keyframes, feather bounds, and transforms.
    pub fn validate(&self) -> VfxResult<()> {
        validate_contour(&self.vertices)?;
        if self.holes.len() > MAX_ROTO_HOLES {
            return Err(VfxError::InvalidConfig { reason: "hole contour count exceeds 32" });
        }
        for hole in &self.holes {
            validate_contour(hole)?;
        }
        if self.keyframes.len() > MAX_ROTO_KEYFRAMES {
            return Err(VfxError::InvalidConfig { reason: "keyframe count exceeds 256" });
        }
        let mut prev_t = f64::NEG_INFINITY;
        for kf in &self.keyframes {
            if !kf.time_sec.is_finite() || kf.time_sec <= prev_t {
                return Err(VfxError::InvalidConfig {
                    reason: "keyframe timestamps must be finite and strictly increasing",
                });
            }
            prev_t = kf.time_sec;
            if kf.vertices.len() != self.vertices.len() {
                return Err(VfxError::InvalidConfig {
                    reason: "keyframe vertex count must match base subpath vertex count",
                });
            }
            validate_contour(&kf.vertices)?;
            let _ = kf.transform.to_homography()?;
        }
        let _ = self.transform.to_homography()?;
        if !self.inner_feather_px.is_finite()
            || !(0.0..=MAX_ROTO_FEATHER_PX).contains(&self.inner_feather_px)
            || !self.outer_feather_px.is_finite()
            || !(0.0..=MAX_ROTO_FEATHER_PX).contains(&self.outer_feather_px)
        {
            return Err(VfxError::InvalidConfig {
                reason: "feather radius must be finite in 0.0..=512.0",
            });
        }
        if !self.opacity.is_finite() || !(0.0..=1.0).contains(&self.opacity) {
            return Err(VfxError::InvalidConfig { reason: "opacity must be finite in 0.0..=1.0" });
        }
        Ok(())
    }

    fn evaluate_pose(&self, time_sec: f64) -> VfxResult<(Vec<RotoVertex>, Homography3x3)> {
        if self.keyframes.is_empty() {
            return Ok((self.vertices.clone(), self.transform.to_homography()?));
        }
        let first = &self.keyframes[0];
        if time_sec <= first.time_sec || self.keyframes.len() == 1 {
            return Ok((first.vertices.clone(), first.transform.to_homography()?));
        }
        let last = &self.keyframes[self.keyframes.len() - 1];
        if time_sec >= last.time_sec {
            return Ok((last.vertices.clone(), last.transform.to_homography()?));
        }
        for pair in self.keyframes.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if time_sec >= a.time_sec && time_sec <= b.time_sec {
                let t = ((time_sec - a.time_sec) / (b.time_sec - a.time_sec)).clamp(0.0, 1.0);
                let verts = a
                    .vertices
                    .iter()
                    .zip(&b.vertices)
                    .map(|(va, vb)| RotoVertex::lerp(va, vb, t))
                    .collect();
                return Ok((verts, RotoTransform::lerp(&a.transform, &b.transform, t)?));
            }
        }
        Ok((last.vertices.clone(), last.transform.to_homography()?))
    }
}

/// Complete rotoscoping mask rasterization request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RotoMaskConfig {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub time_sec: f64,
    pub flatness_tol_px: f64,
    pub max_subdivision_depth: u8,
    #[serde(default)]
    pub invert_output: bool,
    pub subpaths: Vec<RotoSubpath>,
}

impl RotoMaskConfig {
    /// Validates raster dimensions, subdivision bounds, and all subpaths fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if self.width == 0 || self.height == 0 || self.width > MAX_ROTO_DIM || self.height > MAX_ROTO_DIM {
            return Err(VfxError::InvalidConfig { reason: "mask dimensions must be in 1..=8192" });
        }
        if (self.width as usize).saturating_mul(self.height as usize) > MAX_ROTO_PIXELS {
            return Err(VfxError::InvalidConfig {
                reason: "mask pixel count exceeds 8K ceiling (33,554,432)",
            });
        }
        if !self.time_sec.is_finite() {
            return Err(VfxError::InvalidConfig { reason: "time_sec must be finite" });
        }
        if !self.flatness_tol_px.is_finite() || self.flatness_tol_px <= 0.0 || self.flatness_tol_px > 64.0 {
            return Err(VfxError::InvalidConfig {
                reason: "flatness_tol_px must be finite in (0.0, 64.0]",
            });
        }
        if self.max_subdivision_depth == 0 || self.max_subdivision_depth > MAX_ROTO_SUBDIVISION_DEPTH {
            return Err(VfxError::InvalidConfig { reason: "max_subdivision_depth must be in 1..=10" });
        }
        if self.subpaths.is_empty() || self.subpaths.len() > MAX_ROTO_SUBPATHS {
            return Err(VfxError::InvalidConfig { reason: "subpath count must be in 1..=64" });
        }
        for sp in &self.subpaths {
            sp.validate()?;
        }
        Ok(())
    }
}

/// Summary telemetry emitted alongside every rasterized rotoscoping mask.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RotoMaskMetrics {
    pub subpath_count: usize,
    pub flattened_segment_count: usize,
    pub coverage_ratio: f64,
    pub opaque_pixel_count: usize,
    pub feathered_pixel_count: usize,
    pub transparent_pixel_count: usize,
    pub min_alpha: f32,
    pub max_alpha: f32,
}

/// Rasterized rotoscoping alpha mask (`width * height` row-major `f32` in `[0.0, 1.0]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RotoMaskResult {
    pub width: u32,
    pub height: u32,
    pub alpha: Vec<f32>,
    pub metrics: RotoMaskMetrics,
}

/// Rasterizes a multi-subpath cubic Bézier rotoscoping mask into a `[0.0, 1.0]` alpha buffer.
pub fn rasterize_roto_mask(config: &RotoMaskConfig) -> VfxResult<RotoMaskResult> {
    config.validate()?;
    let pixel_count = (config.width as usize) * (config.height as usize);
    let mut accum = vec![0.0_f32; pixel_count];
    let mut scratch = vec![0.0_f32; pixel_count];
    let mut total_segments = 0_usize;
    let mut remaining_segments = MAX_TOTAL_ROTO_SEGMENTS;

    for (idx, subpath) in config.subpaths.iter().enumerate() {
        let (pose_verts, hom) = subpath.evaluate_pose(config.time_sec)?;
        let transformed_main = transform_vertices(&pose_verts, &hom)?;
        let mut contours = Vec::with_capacity(1 + subpath.holes.len());
        contours.push(FlattenedContour::from_bezier_vertices(
            &transformed_main,
            config.flatness_tol_px,
            config.max_subdivision_depth,
            &mut remaining_segments,
        )?);
        for hole in &subpath.holes {
            let transformed_hole = transform_vertices(hole, &hom)?;
            contours.push(FlattenedContour::from_bezier_vertices(
                &transformed_hole,
                config.flatness_tol_px,
                config.max_subdivision_depth,
                &mut remaining_segments,
            )?);
        }
        for c in &contours {
            total_segments = total_segments.saturating_add(c.segment_count());
        }

        rasterize_contours_into_buffer(
            &contours,
            config.width,
            config.height,
            subpath.fill_rule,
            subpath.inner_feather_px,
            subpath.outer_feather_px,
            subpath.feather_falloff,
            subpath.opacity,
            subpath.inverted,
            &mut scratch,
        );

        if idx == 0 {
            accum.copy_from_slice(&scratch);
        } else {
            combine_alpha_layer(&mut accum, &scratch, subpath.combine_mode);
        }
    }

    if config.invert_output {
        for a in &mut accum {
            *a = (1.0 - *a).clamp(0.0, 1.0);
        }
    }

    let metrics = compute_metrics(&accum, config.subpaths.len(), total_segments);
    Ok(RotoMaskResult { width: config.width, height: config.height, alpha: accum, metrics })
}

/// Applies a rasterized rotoscoping mask to an interleaved `RGBA8` frame's alpha channel.
pub fn apply_roto_mask_to_rgba8(rgba: &mut [u8], mask: &RotoMaskResult) -> VfxResult<()> {
    let expected = (mask.width as usize)
        .checked_mul(mask.height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or(VfxError::InvalidConfig {
            reason: "roto mask dimensions overflow RGBA8 buffer length",
        })?;
    if rgba.len() != expected || mask.alpha.len().checked_mul(4) != Some(expected) {
        return Err(VfxError::InvalidConfig {
            reason: "RGBA8 buffer length does not match roto mask dimensions",
        });
    }
    for (px, &a) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(&mask.alpha) {
        let orig = px[3] as f32 / 255.0;
        px[3] = ((orig * a.clamp(0.0, 1.0) * 255.0).round() as i32).clamp(0, 255) as u8;
    }
    Ok(())
}

fn validate_contour(vertices: &[RotoVertex]) -> VfxResult<()> {
    if vertices.len() < 2 || vertices.len() > MAX_ROTO_VERTICES {
        return Err(VfxError::InvalidConfig {
            reason: "contour must contain between 2 and 512 vertices",
        });
    }
    for v in vertices {
        v.validate()?;
    }
    Ok(())
}
