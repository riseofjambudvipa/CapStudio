// SPDX-License-Identifier: Apache-2.0

//! `capstudio-render-3d`: Blender-free 3D camera rig (parabolic `flyTo` zoom),
//! CSG cutaway/stencil clipping evaluator, and Roundfolk/Stickman 3D animation nodes.

pub mod actor;
pub mod camera;
pub mod csg;
pub mod error;
pub mod math;
pub mod splat_relight;

pub use actor::{ActorGesture, ActorStyle, SkeletonPose3d, evaluate_actor_pose};
pub use camera::{CameraPose, EvaluatedCameraFrame, ParabolicFlyToRig};
pub use csg::{CsgNode, StencilClipSample};
pub use error::{Render3dError, Render3dResult};
pub use math::{Mat4, Vec3};
pub use splat_relight::{
    RENDER_3D_MAX_FRAMES, RENDER_3D_MAX_SPLATS, RENDER_3D_SPLAT_MAX_VRAM_MIB,
    RENDER_3D_TARGET_FRAME_MS, SplatRelightFrameSummary, SplatStudioRelightReport,
    SplatStudioRelightRequest, evaluate_splat_studio_relight, validate_splat_relight_firewall,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parabolic_fly_to_camera_lands_exact_peaks_at_midpoint_and_rejects_bad_inputs() {
        let rig = ParabolicFlyToRig {
            start: CameraPose {
                eye: Vec3::new(0.0, 2.0, 10.0),
                target: Vec3::new(0.0, 0.0, 0.0),
                fov_y_deg: 45.0,
            },
            end: CameraPose {
                eye: Vec3::new(10.0, 2.0, 10.0),
                target: Vec3::new(10.0, 0.0, 0.0),
                fov_y_deg: 35.0,
            },
            arc_height: 4.0,
            mid_fov_boost_deg: 10.0,
            aspect_ratio: 16.0 / 9.0,
            near_clip: 0.1,
            far_clip: 500.0,
        };

        let start = rig.evaluate(0.0).unwrap();
        let mid = rig.evaluate(0.5).unwrap();
        let end = rig.evaluate(1.0).unwrap();

        assert_eq!(start.pose.eye, rig.start.eye);
        assert_eq!(end.pose.eye, rig.end.eye);
        // At t = 0.5, parabola = 4 * 0.5 * 0.5 = 1.0 -> eye.y == 2.0 + 4.0 == 6.0
        assert!((mid.pose.eye.y - 6.0).abs() < 1e-4);
        assert!(mid.view_matrix.is_finite() && mid.proj_matrix.is_finite());

        // Out-of-range progress and degenerate eye == target must fail closed
        assert!(matches!(
            rig.evaluate(1.5).unwrap_err(),
            Render3dError::InvalidFlyTo { .. }
        ));
        let mut bad_rig = rig;
        bad_rig.start.eye = bad_rig.start.target;
        assert!(matches!(
            bad_rig.evaluate(0.5).unwrap_err(),
            Render3dError::InvalidCamera { .. }
        ));
    }

    #[test]
    fn csg_cutaway_difference_carves_halfspace_marks_cap_and_rejects_zero_normal() {
        let sphere = CsgNode::Sphere {
            center: Vec3::new(0.0, 0.0, 0.0),
            radius: 2.0,
        };
        let cut_plane = CsgNode::CutawayPlane {
            origin: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(1.0, 0.0, 0.0), // carves x > 0
        };
        let cutaway = CsgNode::Difference(Box::new(sphere), Box::new(cut_plane));

        let kept = cutaway
            .evaluate_stencil_clip(Vec3::new(-1.0, 0.0, 0.0), 0.05)
            .unwrap();
        assert!(!kept.clipped);

        let carved = cutaway
            .evaluate_stencil_clip(Vec3::new(1.0, 0.0, 0.0), 0.05)
            .unwrap();
        assert!(carved.clipped);

        let on_cap = cutaway
            .evaluate_stencil_clip(Vec3::new(0.0, 0.5, 0.0), 0.05)
            .unwrap();
        assert!(on_cap.on_cutaway_cap);

        // Zero-length cutaway normal must be rejected
        let invalid_plane = CsgNode::CutawayPlane {
            origin: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 0.0),
        };
        assert!(matches!(
            invalid_plane.validate().unwrap_err(),
            Render3dError::InvalidCsgCutaway { .. }
        ));
    }

    #[test]
    fn roundfolk_and_stickman_nodes_animate_gestures_and_reject_invalid_inputs() {
        let walk = evaluate_actor_pose(ActorStyle::Roundfolk, ActorGesture::WalkCycle, 0.25, 1.0)
            .unwrap();
        assert!(walk.left_foot.z > 0.2 && walk.right_foot.z < -0.2);

        let wave =
            evaluate_actor_pose(ActorStyle::Stickman, ActorGesture::WaveHello, 0.25, 1.0).unwrap();
        assert!(wave.right_hand.y > wave.shoulder_center.y);
        assert!(walk.limb_radius > wave.limb_radius);

        // NaN phase and non-positive scale must be rejected
        assert!(matches!(
            evaluate_actor_pose(ActorStyle::Stickman, ActorGesture::Idle, f32::NAN, 1.0)
                .unwrap_err(),
            Render3dError::InvalidActorRig { .. }
        ));
        assert!(matches!(
            evaluate_actor_pose(ActorStyle::Roundfolk, ActorGesture::Idle, 0.0, 0.0).unwrap_err(),
            Render3dError::InvalidActorRig { .. }
        ));
    }
}
