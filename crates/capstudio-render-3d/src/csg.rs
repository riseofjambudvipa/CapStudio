// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust CSG cutaway and stencil clipping evaluator (half-space planes, spheres,
//! axis-aligned boxes, and Union/Intersection/Difference boolean trees).

use serde::{Deserialize, Serialize};

use crate::error::{Render3dError, Render3dResult};
use crate::math::Vec3;

/// Primitive or boolean CSG signed-distance volume.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CsgNode {
    /// Solid sphere centered at `center` with positive `radius`.
    Sphere { center: Vec3, radius: f32 },
    /// Axis-aligned box `[min, max]`.
    AxisAlignedBox { min: Vec3, max: Vec3 },
    /// Half-space cutaway plane: points with `(p - origin) · normal > 0` are inside the cut.
    CutawayPlane { origin: Vec3, normal: Vec3 },
    /// CSG Union (`min(a, b)`).
    Union(Box<CsgNode>, Box<CsgNode>),
    /// CSG Intersection (`max(a, b)`).
    Intersection(Box<CsgNode>, Box<CsgNode>),
    /// CSG Difference (`max(a, -b)` — carves volume `b` out of `a`).
    Difference(Box<CsgNode>, Box<CsgNode>),
}

/// Stencil-clip evaluation result for a 3D sample point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StencilClipSample {
    /// Signed distance (`<= 0.0` means inside the remaining solid; `> 0.0` means clipped/empty).
    pub signed_distance: f32,
    /// `true` when the point is carved away / clipped.
    pub clipped: bool,
    /// `true` when the point lies on the cross-section cap shell (`|sdf| <= cap_thickness`).
    pub on_cutaway_cap: bool,
}

impl CsgNode {
    /// Recursively validates all primitives and normals in the CSG tree.
    pub fn validate(&self) -> Render3dResult<()> {
        match self {
            Self::Sphere { center, radius } => {
                if !center.is_finite() || !radius.is_finite() || *radius <= 0.0 {
                    return Err(Render3dError::InvalidCsgCutaway {
                        reason: "sphere requires finite center and radius > 0".to_owned(),
                    });
                }
            }
            Self::AxisAlignedBox { min, max } => {
                if !min.is_finite()
                    || !max.is_finite()
                    || min.x >= max.x
                    || min.y >= max.y
                    || min.z >= max.z
                {
                    return Err(Render3dError::InvalidCsgCutaway {
                        reason: "axis-aligned box requires finite min < max on all axes".to_owned(),
                    });
                }
            }
            Self::CutawayPlane { origin, normal } => {
                if !origin.is_finite() || normal.try_normalize().is_none() {
                    return Err(Render3dError::InvalidCsgCutaway {
                        reason: "cutaway plane requires finite origin and non-zero normal"
                            .to_owned(),
                    });
                }
            }
            Self::Union(a, b) | Self::Intersection(a, b) | Self::Difference(a, b) => {
                a.validate()?;
                b.validate()?;
            }
        }
        Ok(())
    }

    /// Evaluates the exact signed distance at `point` (`<= 0.0` inside solid, `> 0.0` outside).
    pub fn signed_distance(&self, point: Vec3) -> Render3dResult<f32> {
        self.validate()?;
        if !point.is_finite() {
            return Err(Render3dError::InvalidCsgCutaway {
                reason: "sample point must be finite".to_owned(),
            });
        }
        Ok(self.eval_unchecked(point))
    }

    /// Evaluates cutaway clipping and cross-section stencil cap status at `point`.
    pub fn evaluate_stencil_clip(
        &self,
        point: Vec3,
        cap_thickness: f32,
    ) -> Render3dResult<StencilClipSample> {
        if !cap_thickness.is_finite() || cap_thickness < 0.0 {
            return Err(Render3dError::InvalidCsgCutaway {
                reason: "cap_thickness must be finite and >= 0.0".to_owned(),
            });
        }
        let sdf = self.signed_distance(point)?;
        Ok(StencilClipSample {
            signed_distance: sdf,
            clipped: sdf > 0.0,
            on_cutaway_cap: sdf.abs() <= cap_thickness,
        })
    }

    fn eval_unchecked(&self, p: Vec3) -> f32 {
        match self {
            Self::Sphere { center, radius } => (p - *center).length() - *radius,
            Self::AxisAlignedBox { min, max } => {
                let half = (*max - *min) * 0.5;
                let center = (*min + *max) * 0.5;
                let q = Vec3::new(
                    (p.x - center.x).abs() - half.x,
                    (p.y - center.y).abs() - half.y,
                    (p.z - center.z).abs() - half.z,
                );
                let outside = Vec3::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).length();
                let inside = q.x.max(q.y).max(q.z).min(0.0);
                outside + inside
            }
            Self::CutawayPlane { origin, normal } => {
                let n = normal.try_normalize().unwrap_or(Vec3::UP);
                // Negative inside the cutaway half-space `(p - origin) · n > 0` so `Difference`
                // carves that half-space away cleanly.
                -((p - *origin).dot(n))
            }
            Self::Union(a, b) => a.eval_unchecked(p).min(b.eval_unchecked(p)),
            Self::Intersection(a, b) => a.eval_unchecked(p).max(b.eval_unchecked(p)),
            Self::Difference(a, b) => a.eval_unchecked(p).max(-b.eval_unchecked(p)),
        }
    }
}
