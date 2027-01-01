// SPDX-License-Identifier: Apache-2.0

//! Blender-free code-first 3D cutaway/roundfolk scene nodes and pure-Rust L1 video stabilization
//! pipeline for CapStudio.

pub mod error;
pub mod face_retouch;
pub mod gaze_mls_warp;
pub mod guided_filter_matte;
mod guided_filter_ops;
pub mod gyro_stabilize;
mod gyro_quat;
pub mod kalman_math;
pub mod magic_erase;
pub mod magic_erase_types;
pub mod motion_tracker;
pub mod multi_object_tracker;
pub mod dubbing_timeline_plan;
pub mod musetalk_lipsync;
pub mod planar_homography;
pub mod prompt_mask;
pub mod prompt_mask_flow;
pub mod prompt_mask_composite;
pub mod prompt_mask_track;
pub mod rolling_shutter_crop;
pub mod roto_bezier_mask;
mod roto_bezier_sdf;
pub mod scene_cut_detector;
pub mod scene_nodes;
pub mod stabilizer;
mod telea_fmm_ops;
pub mod telea_inpaint;

pub use error::{VfxError, VfxResult};
pub use rolling_shutter_crop::{
    rectify_rolling_shutter_scanlines, solve_adaptive_crop_margin, warp_rgba8_with_bypass,
    AffineTransform2D, CropMarginSolution, RollingShutterConfig, RollingShutterRectifyResult,
    ROLLING_SHUTTER_BLOCKS,
};
pub use face_retouch::{
    apply_face_retouch_rgba8, rasterize_face_roi_mask, FaceRetouchConfig, FaceRetouchReport,
    FaceRoiBox, MAX_FACE_RETOUCH_DIM, MIN_TEXTURE_PRESERVE_ALPHA,
};
pub use gaze_mls_warp::{
    EyeLandmarkRoi, GazeMlsConfig, GazeMlsReport, GazePoint2D, MAX_GAZE_WARP_DIM,
    MAX_IRIS_SHIFT_RATIO, MIN_JACOBIAN_GUARD, apply_gaze_mls_warp_rgba8,
};
pub use guided_filter_matte::{
    apply_refined_alpha_to_rgba8, refine_matte_luma_f32, refine_matte_rgba8, GuidedGuidanceMode,
    GuidedMatteConfig, GuidedMatteMetrics, GuidedMatteResult, MatteMorphology, MAX_GUIDED_DIM,
    MAX_GUIDED_PIXELS, MAX_GUIDED_RADIUS, MAX_MORPH_RADIUS,
};
pub use gyro_stabilize::{
    compute_min_auto_zoom, gyro_stabilize_report_to_json, integrate_gyro_quaternions,
    run_gyro_stabilize, smooth_irls_tripod_lock, smooth_savitzky_golay, GyroFrameOutput,
    GyroSample, GyroSmootherKind, GyroStabilizeConfig, GyroStabilizeReport, ScanlineDeskew,
    UnitQuat,
};
pub use kalman_math::LUMA_HIST_BINS;
pub use motion_tracker::{
    track_single_point_luma, track_two_point_similarity_luma, MotionTrackResult, TrackPoint2D,
    TrackedFrameTransform, TrackerConfig,
};
pub use multi_object_tracker::{
    apply_privacy_blur_to_rgba8, export_callout_anchors, BBox2D, CalloutAnchor, Detection,
    MultiObjectTracker, MultiObjectTrackerConfig, PrivacyBlurConfig, PrivacyBlurMode,
    TrackLifecycle, TrackedObjectState, MAX_DETECTIONS_PER_FRAME, MAX_PRIVACY_BLOCK_PX,
    MAX_PRIVACY_FEATHER_PX, MAX_TRACKER_DIM, MAX_TRACKS,
};
pub use dubbing_timeline_plan::{
    DEFAULT_DUBBING_BATCH_LICENSE, DEFAULT_DUBBING_BATCH_MODEL_ID, DubbingBatchPlanReport,
    DubbingBatchPlanRequest, DubbingBatchShotKind, DubbingSegmentSpec, MAX_DUBBING_BATCH_LOCALES,
    MAX_DUBBING_BATCH_RAM_MIB, MAX_DUBBING_BATCH_SEGMENTS, PlannedDubbingSegment,
    plan_dubbing_timeline_timeline, validate_dubbing_timeline_firewall,
};
pub use musetalk_lipsync::{
    MAX_LIPSYNC_AUDIO_SAMPLES, MAX_LIPSYNC_DIM, MOBILE_MUSETALK_RAM_CAP_BYTES,
    MouthRoiBox, MuseTalkLipSyncConfig, MuseTalkLipSyncReport, MuseTalkModelKind,
    MuseTalkMouthState, analyze_audio_mouth_states, apply_musetalk_lipsync_rgba8,
    validate_musetalk_license,
};
pub use prompt_mask::{BilateralPromptDecoder, MAX_PROMPT_BOXES, MAX_PROMPT_MASK_DIM, MAX_PROMPT_MASK_PIXELS, MAX_PROMPT_POINTS, MaskDecoderBackend, MaskPromptSet, PromptBox, PromptMaskConfig, PromptPoint, PromptPointLabel, R8AlphaStrip, generate_refined_keyframe_mask};
pub use prompt_mask_flow::{AlphaStripMemoryCache, BROX_GAMMA_1, BROX_GAMMA_2, MAX_FB_THRESHOLD_PX, MAX_PROPAGATE_FRAMES, PropagatedFrameMask, PropagationConfig, PropagationReport, ReinvokeReason, derive_alpha_strip_sha256, propagate_prompt_masks};
pub use prompt_mask_track::{
    DEFAULT_PROMPT_MASK_MODEL_ID, MAX_PROMPT_MASK_TRACK_DIM, MAX_PROMPT_MASK_TRACK_FRAMES,
    MOBILE_PROMPT_MASK_RAM_CAP_BYTES, PromptMaskTrackConfig, PromptMaskTrackFrameTelemetry,
    PromptMaskTrackReport, evaluate_prompt_mask_track, validate_prompt_mask_model_firewall,
};
pub use planar_homography::{
    estimate_planar_homography_ransac, warp_corner_pin_rgba8, Homography3x3, HomographyReport,
    PlanarHomographyConfig, Point2D, PointCorrespondence, MAX_RANSAC_ITERATIONS,
};
pub use roto_bezier_mask::{
    apply_roto_mask_to_rgba8, rasterize_roto_mask, Affine2D, RotoCombineMode, RotoFeatherFalloff,
    RotoFillRule, RotoKeyframe, RotoMaskConfig, RotoMaskMetrics, RotoMaskResult, RotoSubpath,
    RotoTangentMode, RotoTransform, RotoVertex, MAX_ROTO_DIM, MAX_ROTO_FEATHER_PX, MAX_ROTO_HOLES,
    MAX_ROTO_KEYFRAMES, MAX_ROTO_PIXELS, MAX_ROTO_SUBDIVISION_DEPTH, MAX_ROTO_SUBPATHS,
    MAX_ROTO_VERTICES,
};
pub use scene_cut_detector::{
    detect_scene_cuts_luma_rgba8, SceneCutConfig, SceneCutEvent, SceneCutKind,
};
pub use scene_nodes::{
    CutawayPlane, RoundfolkPose, RoundfolkRig, Transform3D, Vec3, VfxNodeKind, VfxSceneGraph,
    VfxSceneNode,
};
pub use stabilizer::{
    FrameMotionSample, FrameStabilizationCorrection, L1StabilizerConfig, L1VideoStabilizer,
    StabilizationResult,
};
pub use magic_erase::{
    rasterize_magic_erase_mask, run_temporal_magic_erase_rgba8, MagicEraseBox,
    MagicEraseConfig, MagicEraseMetrics, MagicEraseResult, MagicEraseStroke,
    TemporalNeighborFrame, MAX_MAGIC_ERASE_BOXES, MAX_MAGIC_ERASE_FEATHER_PX,
    MAX_MAGIC_ERASE_NEIGHBORS, MAX_MAGIC_ERASE_STROKES, MAX_STROKE_POINTS,
};
pub use telea_inpaint::{
    inpaint_inside_roto_mask_rgba8, inpaint_telea_rgba8, TeleaInpaintConfig, TeleaInpaintMetrics,
    TeleaInpaintResult, MAX_EPSILON_RADIUS, MAX_INPAINT_DIM, MAX_INPAINT_ROI_PIXELS,
    MAX_MASK_DILATE_PX,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_graph_evaluates_hierarchy_cutaway_and_roundfolk_and_rejects_cycles() {
        let mut graph = VfxSceneGraph::new();
        let plane = CutawayPlane::new(Vec3::new(0.0, 2.0, 0.0), -1.0).expect("valid plane");
        assert!((plane.normal().y - 1.0).abs() < 1e-6);
        assert!(plane.is_clipped(Vec3::new(0.0, 0.5, 0.0)));
        assert!(!plane.is_clipped(Vec3::new(0.0, 1.5, 0.0)));

        graph
            .add_node(VfxSceneNode {
                id: "stage".to_owned(),
                parent_id: None,
                local_transform: Transform3D {
                    translation: Vec3::new(10.0, 0.0, 0.0),
                    rotation_euler_rad: Vec3::ZERO,
                    scale: Vec3::new(2.0, 2.0, 2.0),
                },
                kind: VfxNodeKind::CutawaySolid {
                    half_extents: Vec3::new(1.0, 1.0, 1.0),
                    cutaway_plane: plane,
                },
            })
            .expect("root node");

        let rig = RoundfolkRig {
            head_radius: 0.25,
            torso_height: 0.9,
            limb_swing_amplitude_rad: 0.6,
        };
        let pose = rig
            .evaluate_walk_cycle(std::f32::consts::FRAC_PI_2)
            .expect("valid walk cycle");
        assert!((pose.left_arm_rad - 0.6).abs() < 1e-5);
        assert!((pose.right_arm_rad + 0.6).abs() < 1e-5);

        graph
            .add_node(VfxSceneNode {
                id: "actor".to_owned(),
                parent_id: Some("stage".to_owned()),
                local_transform: Transform3D {
                    translation: Vec3::new(3.0, 1.0, 0.0),
                    rotation_euler_rad: Vec3::ZERO,
                    scale: Vec3::ONE,
                },
                kind: VfxNodeKind::Roundfolk(rig),
            })
            .expect("child actor node");

        let world_pos = graph
            .evaluate_world_position("actor")
            .expect("world position");
        assert!((world_pos.x - 16.0).abs() < 1e-5);
        assert!((world_pos.y - 2.0).abs() < 1e-5);

        // Negative: cycle creation, duplicate ID, and zero cutaway normal must fail.
        assert!(matches!(
            graph.reparent_node("stage", Some("actor")),
            Err(VfxError::CycleDetected { .. })
        ));
        assert!(matches!(
            CutawayPlane::new(Vec3::ZERO, 0.0),
            Err(VfxError::InvalidCutawayPlane { .. })
        ));
        assert!(matches!(
            graph.add_node(VfxSceneNode {
                id: "actor".to_owned(),
                parent_id: None,
                local_transform: Transform3D::default(),
                kind: VfxNodeKind::KeyLight { intensity: 1.0 },
            }),
            Err(VfxError::DuplicateNodeId { .. })
        ));
    }

    #[test]
    fn l1_video_stabilizer_suppresses_handheld_jitter_while_preserving_crop_bounds() {
        let stabilizer = L1VideoStabilizer::new(L1StabilizerConfig {
            frame_width: 1920,
            frame_height: 1080,
            lambda_velocity: 25.0,
            irls_iterations: 15,
            max_crop_ratio: 0.12,
        })
        .expect("valid config");

        // Build a synthetic handheld shot: steady pan +2 px/frame + alternating +/-18 px shake.
        let mut samples = Vec::new();
        let mut prev_shake = 0.0_f64;
        for frame in 0..40_u64 {
            let shake = if frame % 2 == 0 { 18.0 } else { -18.0 };
            let dx_px = 2.0 + (shake - prev_shake);
            prev_shake = shake;
            samples.push(FrameMotionSample {
                frame_index: frame,
                dx_px,
                dy_px: if frame % 2 == 0 { 6.0 } else { -6.0 },
                d_theta_rad: 0.0,
            });
        }

        let result = stabilizer.stabilize(&samples).expect("stabilize succeeds");
        assert_eq!(result.corrections.len(), 40);
        assert!(result.peak_crop_ratio <= 0.12 + 1e-9);
        assert!(result.recommended_zoom_scale >= 1.0);

        // Compute second-difference jitter energy before vs after stabilization.
        let mut raw_x = Vec::with_capacity(40);
        let mut acc = 0.0;
        for s in &samples {
            acc += s.dx_px;
            raw_x.push(acc);
        }
        let stab_x: Vec<f64> = raw_x
            .iter()
            .zip(&result.corrections)
            .map(|(r, c)| r + c.shift_x_px)
            .collect();

        let jitter_energy = |v: &[f64]| -> f64 {
            v.windows(3)
                .map(|w| (w[2] - 2.0 * w[1] + w[0]).powi(2))
                .sum()
        };
        let before = jitter_energy(&raw_x);
        let after = jitter_energy(&stab_x);
        assert!(
            after < before * 0.25,
            "expected >75% jitter reduction: before={before:.2}, after={after:.2}"
        );
    }

    #[test]
    fn stabilizer_rejects_invalid_configs_and_corrupt_motion_tracks() {
        assert!(matches!(
            L1VideoStabilizer::new(L1StabilizerConfig {
                max_crop_ratio: 0.6,
                ..L1StabilizerConfig::default()
            }),
            Err(VfxError::InvalidConfig { .. })
        ));

        let stabilizer =
            L1VideoStabilizer::new(L1StabilizerConfig::default()).expect("default config");
        assert!(matches!(
            stabilizer.stabilize(&[FrameMotionSample {
                frame_index: 0,
                dx_px: 0.0,
                dy_px: 0.0,
                d_theta_rad: 0.0,
            }]),
            Err(VfxError::InvalidMotionTrack { .. })
        ));

        let nan_track = vec![
            FrameMotionSample {
                frame_index: 0,
                dx_px: 0.0,
                dy_px: 0.0,
                d_theta_rad: 0.0,
            },
            FrameMotionSample {
                frame_index: 1,
                dx_px: f64::NAN,
                dy_px: 0.0,
                d_theta_rad: 0.0,
            },
            FrameMotionSample {
                frame_index: 2,
                dx_px: 1.0,
                dy_px: 0.0,
                d_theta_rad: 0.0,
            },
        ];
        assert!(matches!(
            stabilizer.stabilize(&nan_track),
            Err(VfxError::InvalidMotionTrack { .. })
        ));
    }
}
