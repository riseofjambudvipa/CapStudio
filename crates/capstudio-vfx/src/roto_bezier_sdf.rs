// SPDX-License-Identifier: Apache-2.0

//! Low-level cubic Bézier flattening, W3C SVG 2 winding evaluation, exact point-to-polyline
//! signed distance field (SDF) feathering, affine/homography transforms, and mask metrics.

use serde::{Deserialize, Serialize};

use crate::error::{VfxError, VfxResult};
use crate::motion_tracker::TrackedFrameTransform;
use crate::planar_homography::{Homography3x3, Point2D};
use crate::roto_bezier_mask::{
    RotoCombineMode, RotoFeatherFalloff, RotoFillRule, RotoMaskMetrics, RotoVertex,
};

const SINGULAR_EPS: f64 = 1e-9;

/// 2D affine transform around a pivot, interoperable with `motion_tracker`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Affine2D {
    pub translate_x: f64,
    pub translate_y: f64,
    pub rotation_rad: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub pivot: Point2D,
}

impl Default for Affine2D {
    fn default() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            rotation_rad: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            pivot: Point2D { x: 0.0, y: 0.0 },
        }
    }
}

impl Affine2D {
    /// Converts a `TrackedFrameTransform` from `motion_tracker` into an `Affine2D`.
    pub fn from_tracked_transform(track: &TrackedFrameTransform, pivot: Point2D) -> Self {
        Self {
            translate_x: f64::from(track.delta_x),
            translate_y: f64::from(track.delta_y),
            rotation_rad: f64::from(track.rotation_rad),
            scale_x: f64::from(track.scale),
            scale_y: f64::from(track.scale),
            pivot,
        }
    }

    /// Validates all parameters and rejects singular (zero-scale) transforms.
    pub fn validate(&self) -> VfxResult<()> {
        let vals = [
            self.translate_x,
            self.translate_y,
            self.rotation_rad,
            self.scale_x,
            self.scale_y,
            self.pivot.x,
            self.pivot.y,
        ];
        if !vals.iter().all(|v| v.is_finite()) {
            return Err(VfxError::InvalidTransform {
                reason: "affine2d contains non-finite values",
            });
        }
        if self.scale_x.abs() < SINGULAR_EPS || self.scale_y.abs() < SINGULAR_EPS {
            return Err(VfxError::InvalidTransform { reason: "affine2d scale must be non-zero" });
        }
        Ok(())
    }

    /// Converts this 2D affine transform into a `3x3` homogeneous `Homography3x3`.
    pub fn to_homography(&self) -> VfxResult<Homography3x3> {
        self.validate()?;
        let (s, c) = self.rotation_rad.sin_cos();
        let (a, b, d, e) = (c * self.scale_x, -s * self.scale_y, s * self.scale_x, c * self.scale_y);
        let tx = self.translate_x + self.pivot.x - (a * self.pivot.x + b * self.pivot.y);
        let ty = self.translate_y + self.pivot.y - (d * self.pivot.x + e * self.pivot.y);
        Ok(Homography3x3 { h: [a, b, tx, d, e, ty, 0.0, 0.0, 1.0] })
    }
}

/// Transform binding attached to a rotoscoping subpath or keyframe.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RotoTransform {
    #[default]
    Identity,
    Affine(Affine2D),
    Homography(Homography3x3),
}

impl RotoTransform {
    /// Validates and lowers this transform to a non-singular `Homography3x3`.
    pub fn to_homography(&self) -> VfxResult<Homography3x3> {
        match self {
            Self::Identity => Ok(Homography3x3::identity()),
            Self::Affine(aff) => aff.to_homography(),
            Self::Homography(hom) => {
                if !hom.h.iter().all(|v| v.is_finite()) {
                    return Err(VfxError::InvalidTransform {
                        reason: "homography contains non-finite entries",
                    });
                }
                let det = hom.determinant();
                if !det.is_finite() || det.abs() < SINGULAR_EPS {
                    return Err(VfxError::InvalidTransform {
                        reason: "homography is singular or degenerate",
                    });
                }
                Ok(*hom)
            }
        }
    }

    pub(crate) fn lerp(a: &Self, b: &Self, t: f64) -> VfxResult<Homography3x3> {
        let (ha, hb) = (a.to_homography()?, b.to_homography()?);
        let mut h = [0.0_f64; 9];
        for i in 0..9 {
            h[i] = ha.h[i] + (hb.h[i] - ha.h[i]) * t;
        }
        let interp = Homography3x3 { h };
        let det = interp.determinant();
        if !det.is_finite() || det.abs() < SINGULAR_EPS {
            return Err(VfxError::InvalidTransform {
                reason: "interpolated homography became singular",
            });
        }
        Ok(interp)
    }
}

/// Flattened closed contour with its tight axis-aligned bounding box.
#[derive(Debug, Clone)]
pub(crate) struct FlattenedContour {
    pub(crate) points: Vec<Point2D>,
    pub(crate) min_x: f64,
    pub(crate) min_y: f64,
    pub(crate) max_x: f64,
    pub(crate) max_y: f64,
}

/// Hard global flattened-segment budget across all subpaths/holes to prevent CPU/memory DoS.
pub const MAX_TOTAL_ROTO_SEGMENTS: usize = 16_384;
/// Maximum absolute coordinate magnitude accepted for projected Bézier control points.
const MAX_ROTO_COORD_ABS: f64 = 1.0e7;

#[inline]
fn is_bounded_point(p: Point2D) -> bool {
    p.x.is_finite()
        && p.y.is_finite()
        && p.x.abs() <= MAX_ROTO_COORD_ABS
        && p.y.abs() <= MAX_ROTO_COORD_ABS
}

impl FlattenedContour {
    pub(crate) fn from_bezier_vertices(
        vertices: &[RotoVertex],
        flatness_tol_px: f64,
        max_depth: u8,
        remaining_segments: &mut usize,
    ) -> VfxResult<Self> {
        let mut points = Vec::with_capacity(vertices.len().saturating_mul(8).min(4096));
        let count = vertices.len();

        for i in 0..count {
            let (v0, v1) = (&vertices[i], &vertices[(i + 1) % count]);
            let p0 = v0.anchor;
            let p1 = Point2D { x: v0.anchor.x + v0.out_offset.x, y: v0.anchor.y + v0.out_offset.y };
            let p2 = Point2D { x: v1.anchor.x + v1.in_offset.x, y: v1.anchor.y + v1.in_offset.y };
            let p3 = v1.anchor;
            if !is_bounded_point(p0)
                || !is_bounded_point(p1)
                || !is_bounded_point(p2)
                || !is_bounded_point(p3)
            {
                return Err(VfxError::InvalidConfig {
                    reason: "projected Bézier control point is non-finite or exceeds coordinate bound",
                });
            }
            if points.is_empty() {
                points.push(p0);
            }
            subdivide_cubic(
                p0,
                p1,
                p2,
                p3,
                flatness_tol_px,
                0,
                max_depth,
                remaining_segments,
                &mut points,
            )?;
        }

        if points.len() > 2
            && let (Some(first), Some(last)) = (points.first(), points.last())
            && (first.x - last.x).hypot(first.y - last.y) <= 1e-6
        {
            points.pop();
        }

        let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
        let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &points {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
        Ok(Self { points, min_x, min_y, max_x, max_y })
    }

    pub(crate) fn segment_count(&self) -> usize {
        if self.points.len() < 2 { 0 } else { self.points.len() }
    }
}

#[allow(clippy::too_many_arguments)]
fn subdivide_cubic(
    p0: Point2D,
    p1: Point2D,
    p2: Point2D,
    p3: Point2D,
    flatness_tol_px: f64,
    depth: u8,
    max_depth: u8,
    remaining_segments: &mut usize,
    out: &mut Vec<Point2D>,
) -> VfxResult<()> {
    if depth >= max_depth || is_cubic_flat(p0, p1, p2, p3, flatness_tol_px) {
        if *remaining_segments == 0 {
            return Err(VfxError::InvalidConfig {
                reason: "flattened Bézier segment budget exceeded",
            });
        }
        *remaining_segments -= 1;
        out.push(p3);
        return Ok(());
    }
    let (p01, p12, p23) = (midpoint(p0, p1), midpoint(p1, p2), midpoint(p2, p3));
    let (p012, p123) = (midpoint(p01, p12), midpoint(p12, p23));
    let p0123 = midpoint(p012, p123);
    subdivide_cubic(p0, p01, p012, p0123, flatness_tol_px, depth + 1, max_depth, remaining_segments, out)?;
    subdivide_cubic(p0123, p123, p23, p3, flatness_tol_px, depth + 1, max_depth, remaining_segments, out)
}

#[inline]
fn midpoint(a: Point2D, b: Point2D) -> Point2D {
    Point2D { x: 0.5 * (a.x + b.x), y: 0.5 * (a.y + b.y) }
}

#[inline]
fn is_cubic_flat(p0: Point2D, p1: Point2D, p2: Point2D, p3: Point2D, flatness_tol_px: f64) -> bool {
    let (ux, uy) = (3.0 * p1.x - 2.0 * p0.x - p3.x, 3.0 * p1.y - 2.0 * p0.y - p3.y);
    let (vx, vy) = (3.0 * p2.x - 2.0 * p3.x - p0.x, 3.0 * p2.y - 2.0 * p3.y - p0.y);
    ux.hypot(uy).max(vx.hypot(vy)) <= 4.0 * flatness_tol_px
}

#[inline]
fn is_left(a: Point2D, b: Point2D, p: Point2D) -> f64 {
    (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y)
}

pub(crate) fn winding_number_contours(contours: &[FlattenedContour], p: Point2D) -> i32 {
    let mut wn = 0_i32;
    for contour in contours {
        let (pts, n) = (&contour.points, contour.points.len());
        if n < 2 || p.y < contour.min_y || p.y > contour.max_y {
            continue;
        }
        for i in 0..n {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            if a.y <= p.y {
                if b.y > p.y && is_left(a, b, p) > 0.0 {
                    wn += 1;
                }
            } else if b.y <= p.y && is_left(a, b, p) < 0.0 {
                wn -= 1;
            }
        }
    }
    wn
}

#[inline]
pub(crate) fn is_inside_winding(wn: i32, rule: RotoFillRule) -> bool {
    match rule {
        RotoFillRule::NonZero => wn != 0,
        RotoFillRule::EvenOdd => (wn & 1) != 0,
    }
}

#[inline]
fn point_segment_dist_sq(p: Point2D, a: Point2D, b: Point2D) -> f64 {
    let (abx, aby, apx, apy) = (b.x - a.x, b.y - a.y, p.x - a.x, p.y - a.y);
    let len_sq = abx * abx + aby * aby;
    if len_sq <= 1e-18 {
        return apx * apx + apy * apy;
    }
    let t = ((apx * abx + apy * aby) / len_sq).clamp(0.0, 1.0);
    let (dx, dy) = (p.x - (a.x + t * abx), p.y - (a.y + t * aby));
    dx * dx + dy * dy
}

pub(crate) fn min_distance_to_contours(contours: &[FlattenedContour], p: Point2D) -> f64 {
    let mut best_sq = f64::INFINITY;
    for contour in contours {
        let dx_b = (contour.min_x - p.x).max(0.0).max(p.x - contour.max_x);
        let dy_b = (contour.min_y - p.y).max(0.0).max(p.y - contour.max_y);
        if dx_b * dx_b + dy_b * dy_b >= best_sq {
            continue;
        }
        let (pts, n) = (&contour.points, contour.points.len());
        if n < 2 {
            continue;
        }
        for i in 0..n {
            let d_sq = point_segment_dist_sq(p, pts[i], pts[(i + 1) % n]);
            if d_sq < best_sq {
                best_sq = d_sq;
            }
        }
    }
    best_sq.sqrt()
}

#[inline]
pub(crate) fn feather_alpha_from_sdf(
    signed_dist: f64,
    inner_feather_px: f64,
    outer_feather_px: f64,
    falloff: RotoFeatherFalloff,
) -> f32 {
    let span = inner_feather_px + outer_feather_px;
    if span <= 1e-12 {
        return if signed_dist <= 0.0 { 1.0 } else { 0.0 };
    }
    if signed_dist <= -inner_feather_px {
        return 1.0;
    }
    if signed_dist >= outer_feather_px {
        return 0.0;
    }
    let t = ((outer_feather_px - signed_dist) / span).clamp(0.0, 1.0);
    let shaped = match falloff {
        RotoFeatherFalloff::Linear => t,
        RotoFeatherFalloff::Smoothstep => t * t * (3.0 - 2.0 * t),
    };
    (shaped as f32).clamp(0.0, 1.0)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rasterize_contours_into_buffer(
    contours: &[FlattenedContour],
    width: u32,
    height: u32,
    fill_rule: RotoFillRule,
    inner_feather_px: f64,
    outer_feather_px: f64,
    falloff: RotoFeatherFalloff,
    opacity: f32,
    inverted: bool,
    dst: &mut [f32],
) {
    let (w, h) = (width as usize, height as usize);
    dst.fill(if inverted { opacity } else { 0.0 });
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for c in contours {
        min_x = min_x.min(c.min_x);
        min_y = min_y.min(c.min_y);
        max_x = max_x.max(c.max_x);
        max_y = max_y.max(c.max_y);
    }
    if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
        return;
    }
    let pad = outer_feather_px + 1.0;
    let x0 = ((min_x - pad).floor().max(0.0) as usize).min(w);
    let y0 = ((min_y - pad).floor().max(0.0) as usize).min(h);
    let x1 = ((max_x + pad).ceil().max(0.0) as usize).min(w);
    let y1 = ((max_y + pad).ceil().max(0.0) as usize).min(h);
    let needs_sdf = inner_feather_px > 1e-12 || outer_feather_px > 1e-12;

    for y in y0..y1 {
        let (py, row_offset) = (y as f64 + 0.5, y * w);
        for x in x0..x1 {
            let p = Point2D { x: x as f64 + 0.5, y: py };
            let inside = is_inside_winding(winding_number_contours(contours, p), fill_rule);
            let raw = if !needs_sdf {
                if inside { 1.0_f32 } else { 0.0_f32 }
            } else {
                let d = min_distance_to_contours(contours, p);
                feather_alpha_from_sdf(if inside { -d } else { d }, inner_feather_px, outer_feather_px, falloff)
            };
            let final_a = if inverted { 1.0 - raw } else { raw };
            dst[row_offset + x] = (final_a * opacity).clamp(0.0, 1.0);
        }
    }
}

pub(crate) fn transform_vertices(
    vertices: &[RotoVertex],
    hom: &Homography3x3,
) -> VfxResult<Vec<RotoVertex>> {
    let mut out = Vec::with_capacity(vertices.len());
    for v in vertices {
        let anchor = hom.project(v.anchor)?;
        let in_abs = hom.project(Point2D { x: v.anchor.x + v.in_offset.x, y: v.anchor.y + v.in_offset.y })?;
        let out_abs = hom.project(Point2D { x: v.anchor.x + v.out_offset.x, y: v.anchor.y + v.out_offset.y })?;
        out.push(RotoVertex {
            anchor,
            in_offset: Point2D { x: in_abs.x - anchor.x, y: in_abs.y - anchor.y },
            out_offset: Point2D { x: out_abs.x - anchor.x, y: out_abs.y - anchor.y },
            tangent_mode: v.tangent_mode,
        });
    }
    Ok(out)
}

pub(crate) fn combine_alpha_layer(accum: &mut [f32], layer: &[f32], mode: RotoCombineMode) {
    match mode {
        RotoCombineMode::Add => {
            for (a, &b) in accum.iter_mut().zip(layer) {
                *a = a.max(b).clamp(0.0, 1.0);
            }
        }
        RotoCombineMode::Subtract => {
            for (a, &b) in accum.iter_mut().zip(layer) {
                *a = (*a * (1.0 - b)).clamp(0.0, 1.0);
            }
        }
        RotoCombineMode::Intersect => {
            for (a, &b) in accum.iter_mut().zip(layer) {
                *a = a.min(b).clamp(0.0, 1.0);
            }
        }
    }
}

pub(crate) fn compute_metrics(
    alpha: &[f32],
    subpath_count: usize,
    flattened_segment_count: usize,
) -> RotoMaskMetrics {
    let (mut sum, mut opaque, mut feathered, mut transparent) = (0.0_f64, 0_usize, 0_usize, 0_usize);
    let (mut min_a, mut max_a) = (1.0_f32, 0.0_f32);
    for &a in alpha {
        sum += a as f64;
        min_a = min_a.min(a);
        max_a = max_a.max(a);
        if a >= 1.0 - 1e-6 {
            opaque += 1;
        } else if a <= 1e-6 {
            transparent += 1;
        } else {
            feathered += 1;
        }
    }
    RotoMaskMetrics {
        subpath_count,
        flattened_segment_count,
        coverage_ratio: if alpha.is_empty() { 0.0 } else { sum / alpha.len() as f64 },
        opaque_pixel_count: opaque,
        feathered_pixel_count: feathered,
        transparent_pixel_count: transparent,
        min_alpha: min_a,
        max_alpha: max_a,
    }
}
