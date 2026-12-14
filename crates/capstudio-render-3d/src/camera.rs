// SPDX-License-Identifier: Apache-2.0

//! Blender-free 3D parabolic `flyTo` camera rig with smoothstep easing and WGPU-compatible
//! right-handed view/projection matrices.

use serde::{Deserialize, Serialize};

use crate::error::{Render3dError, Render3dResult};
use crate::math::{Mat4, Vec3};

/// Camera pose at a keyframe.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraPose {
    /// Camera eye position in world space.
    pub eye: Vec3,
    /// Camera look-at target in world space.
    pub target: Vec3,
    /// Vertical field of view in degrees (`5.0..=150.0`).
    pub fov_y_deg: f32,
}

impl CameraPose {
    /// Validates finite coordinates, non-zero view ray, and valid FOV.
    pub fn validate(&self) -> Render3dResult<()> {
        if !self.eye.is_finite() || !self.target.is_finite() || !self.fov_y_deg.is_finite() {
            return Err(Render3dError::InvalidCamera {
                reason: "camera eye, target, and fov_y_deg must be finite".to_owned(),
            });
        }
        if (self.target - self.eye).length() <= 1e-4 {
            return Err(Render3dError::InvalidCamera {
                reason: "camera eye and target cannot coincide".to_owned(),
            });
        }
        if !(5.0..=150.0).contains(&self.fov_y_deg) {
            return Err(Render3dError::InvalidCamera {
                reason: format!("fov_y_deg {} is outside 5.0..=150.0", self.fov_y_deg),
            });
        }
        Ok(())
    }
}

/// Parabolic `flyTo` zoom trajectory between `start` and `end` camera poses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParabolicFlyToRig {
    /// Starting camera pose (`t = 0.0`).
    pub start: CameraPose,
    /// Destination camera pose (`t = 1.0`).
    pub end: CameraPose,
    /// Peak parabolic elevation lift added at `t = 0.5` (`>= 0.0`).
    pub arc_height: f32,
    /// Optional mid-flight FOV zoom-out pulse in degrees (`>= 0.0`, e.g. `+8.0` deg).
    pub mid_fov_boost_deg: f32,
    /// Viewport aspect ratio (`width / height`).
    pub aspect_ratio: f32,
    /// Near clip plane (`> 0.0`).
    pub near_clip: f32,
    /// Far clip plane (`> near_clip`).
    pub far_clip: f32,
}

/// Evaluated 3D camera frame at normalized progress `t in 0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EvaluatedCameraFrame {
    /// Normalized progress `0.0..=1.0`.
    pub t: f32,
    /// Interpolated camera pose along the parabolic arc.
    pub pose: CameraPose,
    /// Right-handed view matrix.
    pub view_matrix: Mat4,
    /// Right-handed perspective projection matrix.
    pub proj_matrix: Mat4,
}

impl ParabolicFlyToRig {
    /// Validates rig geometry and projection parameters.
    pub fn validate(&self) -> Render3dResult<()> {
        self.start.validate()?;
        self.end.validate()?;
        if !self.arc_height.is_finite() || self.arc_height < 0.0 {
            return Err(Render3dError::InvalidFlyTo {
                reason: "arc_height must be finite and >= 0.0".to_owned(),
            });
        }
        if !self.mid_fov_boost_deg.is_finite() || self.mid_fov_boost_deg < 0.0 {
            return Err(Render3dError::InvalidFlyTo {
                reason: "mid_fov_boost_deg must be finite and >= 0.0".to_owned(),
            });
        }
        if Mat4::perspective_rh(
            self.start.fov_y_deg,
            self.aspect_ratio,
            self.near_clip,
            self.far_clip,
        )
        .is_none()
        {
            return Err(Render3dError::InvalidCamera {
                reason: "invalid aspect_ratio or near/far clipping planes".to_owned(),
            });
        }
        Ok(())
    }

    /// Evaluates the parabolic `flyTo` camera at `t in 0.0..=1.0`.
    ///
    /// Uses cubic smoothstep easing horizontally/on target and an exact `4 * t * (1 - t)`
    /// parabolic lift curve so the camera rises smoothly and lands cleanly on `end`.
    pub fn evaluate(&self, t: f32) -> Render3dResult<EvaluatedCameraFrame> {
        self.validate()?;
        if !t.is_finite() || !(0.0..=1.0).contains(&t) {
            return Err(Render3dError::InvalidFlyTo {
                reason: format!("flyTo progress t={t} must be finite and in 0.0..=1.0"),
            });
        }

        let eased = t * t * (3.0 - 2.0 * t);
        let parabola = 4.0 * t * (1.0 - t);

        let mut eye = self.start.eye.lerp(self.end.eye, eased);
        eye.y += parabola * self.arc_height;
        let target = self.start.target.lerp(self.end.target, eased);
        let fov_y_deg = (self.start.fov_y_deg
            + (self.end.fov_y_deg - self.start.fov_y_deg) * eased
            + parabola * self.mid_fov_boost_deg)
            .clamp(5.0, 150.0);

        let pose = CameraPose {
            eye,
            target,
            fov_y_deg,
        };
        let up = choose_stable_up(eye, target);
        let view_matrix =
            Mat4::look_at_rh(eye, target, up).ok_or_else(|| Render3dError::InvalidCamera {
                reason: "degenerate look_at_rh view basis during flyTo".to_owned(),
            })?;
        let proj_matrix =
            Mat4::perspective_rh(fov_y_deg, self.aspect_ratio, self.near_clip, self.far_clip)
                .ok_or_else(|| Render3dError::InvalidCamera {
                    reason: "failed to construct perspective projection".to_owned(),
                })?;

        Ok(EvaluatedCameraFrame {
            t,
            pose,
            view_matrix,
            proj_matrix,
        })
    }
}

fn choose_stable_up(eye: Vec3, target: Vec3) -> Vec3 {
    let forward = (target - eye).try_normalize().unwrap_or(Vec3::new(0.0, 0.0, -1.0));
    if forward.dot(Vec3::UP).abs() > 0.98 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::UP
    }
}
