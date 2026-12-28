// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust deterministic AI Code-to-Video scene compiler (procedural motion, kinetic typography,
//! animated charts, stickman/roundfolk actors, and WGSL post-effects).

pub mod archetypes;
pub mod canvas_film_qa;
pub mod choreography;
pub mod compiler;
pub mod easing;
pub mod error;
pub mod lipsync_viseme;
pub mod scene_ir;
pub mod toon_horror_archetypes;

pub use canvas_film_qa::{
    AlignedLineTiming, CameraAxisSample, CameraMotionVerdict, CanvasBox, LoopSeamReport,
    ResumableFrameChunk, SpeechPauseSegment, TextCollisionFinding, TimedTextRegion,
    align_lines_to_pauses, audit_text_region_collisions, classify_camera_motion,
    plan_resumable_frame_chunks, verify_loop_seam_continuity,
};
pub use archetypes::{
    ArchetypeCompiledSpec, ArchetypeKind, ArchetypeRequest, compile_archetype,
};
pub use choreography::{
    ChoreographyNode, ChoreographyTrack, ContactSheetFrame, EntranceKind, ExitKind, Transform2D,
    VROLL_SAFE_X_MAX, VROLL_SAFE_X_MIN, VROLL_SAFE_Y_MAX, VROLL_SAFE_Y_MIN,
    evaluate_node_at_time, parallel, sample_contact_sheet, sequence, stagger,
};
pub use compiler::{
    CompiledFrameDrawList, CompiledSceneProgram, FrameDrawOp, MAX_CANVAS_HEIGHT, MAX_CANVAS_WIDTH,
    MAX_TOTAL_FRAMES,
};
pub use easing::MotionCurve;
pub use error::{Code2VideoError, Code2VideoResult};
pub use lipsync_viseme::{
    BlairMouthShape, DEFAULT_COHEN_MASSARO_EXPONENT, LipSyncTimeline, PhonemeCue, VISEME_COUNT,
    VisemeId, VisemeSample, VisemeSourceKind, build_lipsync_timeline, map_arpabet_to_viseme,
    sample_lipsync_at, text_to_grapheme_cues, viseme_to_blair,
};
pub use scene_ir::{
    ALLOWED_WGSL_EFFECTS, ChartDatum, ElementKind, SceneElement, SceneProgram, StickmanGesture,
};
pub use toon_horror_archetypes::{
    DeterminismGateReport, ToonHorrorArchetypeKind, ToonHorrorArchetypeRequest,
    ToonHorrorCompiledSpec, compile_toon_horror_archetype, derive_entity_frame_seed,
    quantize_stepped_time, verify_render_determinism,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_program() -> SceneProgram {
        SceneProgram {
            width: 1080,
            height: 1920,
            fps: 30,
            total_frames: 90,
            elements: vec![
                SceneElement {
                    id: "captions".to_owned(),
                    z_index: 20,
                    start_frame: 0,
                    end_frame: 60,
                    kind: ElementKind::KineticTypography {
                        words: vec!["Build".to_owned(), "Fast".to_owned(), "Videos".to_owned()],
                        highlight_color_hex: "#FFD700".to_owned(),
                        sfx_trigger_per_word: true,
                        curve: MotionCurve::DampedSpring {
                            stiffness: 280.0,
                            damping: 22.0,
                        },
                    },
                },
                SceneElement {
                    id: "chart".to_owned(),
                    z_index: 10,
                    start_frame: 0,
                    end_frame: 90,
                    kind: ElementKind::AnimatedBarChart {
                        title: "Render FPS".to_owned(),
                        series: vec![
                            ChartDatum {
                                label: "CPU".to_owned(),
                                target_value: 24.0,
                            },
                            ChartDatum {
                                label: "WGPU".to_owned(),
                                target_value: 120.0,
                            },
                        ],
                        curve: MotionCurve::EaseOutCubic,
                    },
                },
                SceneElement {
                    id: "host".to_owned(),
                    z_index: 15,
                    start_frame: 0,
                    end_frame: 90,
                    kind: ElementKind::StickmanActor {
                        gesture: StickmanGesture::ExplainPointRight,
                        cycles: 2.0,
                    },
                },
                SceneElement {
                    id: "bloom".to_owned(),
                    z_index: 30,
                    start_frame: 0,
                    end_frame: 90,
                    kind: ElementKind::WgslPostEffect {
                        shader_id: "gaussian_bloom".to_owned(),
                        intensity: 0.35,
                    },
                },
            ],
        }
    }

    #[test]
    fn compiler_evaluates_deterministic_draw_lists_and_sfx_word_transitions() {
        let program = sample_program();
        let compiled_a = CompiledSceneProgram::compile(&program).expect("compile A");
        let compiled_b = CompiledSceneProgram::compile(&program).expect("compile B");
        assert_eq!(compiled_a.fingerprint(), compiled_b.fingerprint());

        // Frame 0: z-ordered (chart=10, host=15, captions=20, bloom=30), word 0 triggers SFX.
        let frame0 = compiled_a.evaluate_frame(0).expect("frame 0");
        assert_eq!(frame0.ops.len(), 4);
        match &frame0.ops[2] {
            FrameDrawOp::KineticCaptionWord {
                active_word,
                trigger_sfx,
                ..
            } => {
                assert_eq!(active_word, "Build");
                assert!(*trigger_sfx);
            }
            other => panic!("expected caption op at z-index 20, got {other:?}"),
        }

        // Frame 20: transitions to word 1 ("Fast") and fires SFX trigger; frame 21 does not.
        let frame20 = compiled_a.evaluate_frame(20).expect("frame 20");
        let frame21 = compiled_a.evaluate_frame(21).expect("frame 21");
        assert!(matches!(
            &frame20.ops[2],
            FrameDrawOp::KineticCaptionWord {
                active_word_index: 1,
                trigger_sfx: true,
                ..
            }
        ));
        assert!(matches!(
            &frame21.ops[2],
            FrameDrawOp::KineticCaptionWord {
                active_word_index: 1,
                trigger_sfx: false,
                ..
            }
        ));

        // Frame 89: captions ended at frame 60, so only 3 ops remain active.
        let frame89 = compiled_a.evaluate_frame(89).expect("frame 89");
        assert_eq!(frame89.ops.len(), 3);
    }

    #[test]
    fn motion_curves_satisfy_boundary_invariants_and_reject_invalid_springs() {
        for curve in [
            MotionCurve::Linear,
            MotionCurve::EaseOutCubic,
            MotionCurve::EaseInOutQuart,
            MotionCurve::DampedSpring {
                stiffness: 250.0,
                damping: 20.0,
            },
        ] {
            let start = curve.evaluate(0.0).expect("t=0");
            let end = curve.evaluate(1.0).expect("t=1");
            assert!(start.abs() < 1e-5);
            assert!((end - 1.0).abs() < 1e-5);
        }

        assert!(matches!(
            MotionCurve::DampedSpring {
                stiffness: 0.0,
                damping: 10.0
            }
            .evaluate(0.5),
            Err(Code2VideoError::InvalidMotionCurve { .. })
        ));
    }

    #[test]
    fn compiler_rejects_invalid_canvas_shader_ids_and_out_of_range_frames() {
        let mut bad_shader = sample_program();
        bad_shader.elements[3].kind = ElementKind::WgslPostEffect {
            shader_id: "untrusted_arbitrary_shader".to_owned(),
            intensity: 0.5,
        };
        assert!(matches!(
            CompiledSceneProgram::compile(&bad_shader),
            Err(Code2VideoError::UnknownShaderEffect { .. })
        ));

        let mut bad_canvas = sample_program();
        bad_canvas.width = 0;
        assert!(matches!(
            CompiledSceneProgram::compile(&bad_canvas),
            Err(Code2VideoError::InvalidCanvas { .. })
        ));

        let compiled = CompiledSceneProgram::compile(&sample_program()).expect("valid compile");
        assert!(matches!(
            compiled.evaluate_frame(90),
            Err(Code2VideoError::FrameOutOfRange {
                frame_index: 90,
                total_frames: 90
            })
        ));
    }
}
