// SPDX-License-Identifier: Apache-2.0

//! Procedural 3D Roundfolk and Stickman explainer animation nodes.

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use crate::error::{Render3dError, Render3dResult};
use crate::math::Vec3;

/// Visual geometry family for procedural 3D explainer characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActorStyle {
    /// Capsule-bodied "Roundfolk" 3D explainer avatar.
    Roundfolk,
    /// Minimalist 3D stickman rig.
    Stickman,
}

/// Built-in procedural animation gestures for explainer scenes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActorGesture {
    /// Subtle breathing idle stance.
    Idle,
    /// Continuous bipedal walk cycle (`phase` wraps every `1.0`).
    WalkCycle,
    /// Raises right arm to point toward an on-screen diagram or chart.
    PointAtChart,
    /// Friendly waving hand greeting.
    WaveHello,
}

/// Evaluated 3D joint positions for a single animation frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SkeletonPose3d {
    pub style: ActorStyle,
    pub pelvis: Vec3,
    pub shoulder_center: Vec3,
    pub head: Vec3,
    pub left_hand: Vec3,
    pub right_hand: Vec3,
    pub left_foot: Vec3,
    pub right_foot: Vec3,
    /// Capsule limb radius (thicker for `Roundfolk`, sleeker for `Stickman`).
    pub limb_radius: f32,
}

/// Evaluates a deterministic 3D skeleton pose for `style` and `gesture` at cycle `phase`
/// scaled by `height_scale` (meters, e.g. `1.0`).
pub fn evaluate_actor_pose(
    style: ActorStyle,
    gesture: ActorGesture,
    phase: f32,
    height_scale: f32,
) -> Render3dResult<SkeletonPose3d> {
    if !phase.is_finite() {
        return Err(Render3dError::InvalidActorRig {
            reason: "animation phase must be finite".to_owned(),
        });
    }
    if !height_scale.is_finite() || height_scale <= 0.0 || height_scale > 10.0 {
        return Err(Render3dError::InvalidActorRig {
            reason: format!("height_scale {height_scale} must be in (0.0, 10.0]"),
        });
    }

    let theta = phase * TAU;
    let limb_radius = match style {
        ActorStyle::Roundfolk => 0.11 * height_scale,
        ActorStyle::Stickman => 0.035 * height_scale,
    };

    let bob = match gesture {
        ActorGesture::WalkCycle => (theta * 2.0).sin().abs() * 0.05 * height_scale,
        ActorGesture::Idle => theta.sin() * 0.015 * height_scale,
        ActorGesture::PointAtChart | ActorGesture::WaveHello => theta.sin() * 0.02 * height_scale,
    };

    let pelvis = Vec3::new(0.0, 0.90 * height_scale + bob, 0.0);
    let shoulder_center = Vec3::new(0.0, 1.42 * height_scale + bob, 0.0);
    let head = Vec3::new(0.0, 1.68 * height_scale + bob, 0.0);

    let (left_foot, right_foot) = match gesture {
        ActorGesture::WalkCycle => {
            let stride = theta.sin() * 0.32 * height_scale;
            let lift_l = (theta.cos().max(0.0)) * 0.12 * height_scale;
            let lift_r = ((-theta.cos()).max(0.0)) * 0.12 * height_scale;
            (
                Vec3::new(-0.14 * height_scale, lift_l, stride),
                Vec3::new(0.14 * height_scale, lift_r, -stride),
            )
        }
        _ => (
            Vec3::new(-0.14 * height_scale, 0.0, 0.0),
            Vec3::new(0.14 * height_scale, 0.0, 0.0),
        ),
    };

    let (left_hand, right_hand) = match gesture {
        ActorGesture::Idle => (
            Vec3::new(-0.30 * height_scale, 0.95 * height_scale + bob, 0.04 * height_scale),
            Vec3::new(0.30 * height_scale, 0.95 * height_scale + bob, 0.04 * height_scale),
        ),
        ActorGesture::WalkCycle => {
            let swing = theta.sin() * 0.25 * height_scale;
            (
                Vec3::new(-0.30 * height_scale, 1.00 * height_scale + bob, -swing),
                Vec3::new(0.30 * height_scale, 1.00 * height_scale + bob, swing),
            )
        }
        ActorGesture::PointAtChart => (
            Vec3::new(-0.28 * height_scale, 0.96 * height_scale + bob, 0.0),
            Vec3::new(0.58 * height_scale, 1.54 * height_scale + bob, 0.22 * height_scale),
        ),
        ActorGesture::WaveHello => (
            Vec3::new(-0.28 * height_scale, 0.96 * height_scale + bob, 0.0),
            Vec3::new(
                (0.42 + theta.sin() * 0.10) * height_scale,
                1.76 * height_scale + bob,
                0.10 * height_scale,
            ),
        ),
    };

    Ok(SkeletonPose3d {
        style,
        pelvis,
        shoulder_center,
        head,
        left_hand,
        right_hand,
        left_foot,
        right_foot,
        limb_radius,
    })
}
