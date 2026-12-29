// SPDX-License-Identifier: Apache-2.0

//! End-to-end autonomous creator pipeline orchestrator (Topic -> Script -> Storyboard ->
//! Code-to-Video -> Voice/Captions -> Render -> Thumbnail -> C2PA -> Approval Gate).

pub mod creator_tools;
pub mod error;
pub mod multi_roll_director;
pub mod multi_roll_types;
pub mod pipeline;
pub mod podcast_multicam;
pub mod retention_pacing;
pub mod aspect_repurpose;
pub mod short_blueprint_bridge;
pub mod studio_shot_bridge;
pub mod viral_highlights;
pub mod word_sync_warp;

pub use creator_tools::{
    build_audiogram_recipe, compile_source_to_video_recipe, generate_seo_pack,
    plan_viral_auto_edit, AudiogramRecipe, AudiogramRequest, AudiogramStyle, AutoEditPlan,
    AutoEditRequest, ChapterEntry, ContentSourceKind, CutRange, CutReason, SeoMetadataPack,
    SeoPackRequest, SourceToVideoRecipe, SourceToVideoRequest, TranscriptSegment, ZoomKeyframe,
};
pub use error::{AutopilotError, AutopilotResult};
pub use multi_roll_director::{
    plan_multi_roll, MultiRollCoverageStats, MultiRollDirectorPlan, MultiRollRequest,
    RollCutStyle, RollKind, RollLayoutMode, RollPacingPreset, RollPlacement, RollScriptBeat,
};
pub use pipeline::{
    AutopilotJobRunner, AutopilotJobSpec, DeterministicDryRunExecutor, JobLifecycleState,
    PipelineStage, PipelineStageExecutor, StageCheckpoint,
};
pub use retention_pacing::{
    analyze_retention_and_plan_repairs, locale_caption_cps_cap, motion_entropy_32bin,
    DeadSegment, PacingRepairOp, PatternInterruptKind, RetentionFeatureBin,
    RetentionPacingConfig, RetentionPacingReport, MAX_REPAIRS_PER_MINUTE, MAX_RETENTION_BINS,
    REPAIR_COOLDOWN_SECS, RETENTION_BIN_SECS,
};
pub use podcast_multicam::{
    plan_podcast_multicam, CameraShotTarget, MulticamCutSegment, PodcastCamConfig,
    PodcastMulticamPlan, SpeakerEnergyFrame,
};
pub use aspect_repurpose::{
    BatchRepurposeReport, BatchRepurposeRequest, RepurposeAspect, RepurposeCropKeyframe,
    RepurposeDeliveryPlan, SubjectTrackSample, plan_batch_repurpose,
};
pub use short_blueprint_bridge::{
    lower_short_blueprint_to_multi_roll, PrototypeWindowSlice, ShortBeatInput, ShortLayoutMode,
    ShortMultiRollBundle, ShortToMultiRollRequest,
};
pub use studio_shot_bridge::{
    advance_studio_stage, can_resume_frame_cache, compute_render_cache_stamp,
    evaluate_media_qa_gate, lower_studio_shots_to_multi_roll, DuckingEnvelopeSpec, MediaQaInput,
    MediaQaReport, RenderCacheManifest, ShotBridgeInput, StudioBridgeLayout, StudioBridgeRequest,
    StudioMultiRollBundle, StudioWorkflowStage,
};
pub use viral_highlights::{
    HighlightSpanInput, MAX_HIGHLIGHT_CANDIDATES, ScoredHighlightClip, ViralHighlightPlan,
    ViralHighlightRequest, select_viral_highlights,
};
pub use word_sync_warp::{
    bind_word_action_cues, warp_cues_to_new_voice, ActionCueKind, BoundActionCue,
    VoiceWarpReport, WordActionRule, WordTimestamp,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_spec() -> AutopilotJobSpec {
        AutopilotJobSpec {
            job_id: "auto_2026_01".to_owned(),
            topic_title: "Why Pure-Rust Video Editing Beats Legacy Suites".to_owned(),
            target_duration_sec: 45,
            max_llm_tokens_budget: 2_000,
            require_human_approval: true,
            target_platforms: vec!["YouTube Shorts".to_owned(), "Instagram Reels".to_owned()],
        }
    }

    #[test]
    fn pipeline_runs_all_eight_stages_pauses_at_approval_gate_and_approves_cleanly() {
        let mut runner = AutopilotJobRunner::new(sample_spec()).expect("valid runner");
        let mut executor = DeterministicDryRunExecutor::default();

        // Negative: cannot approve before production stages complete.
        assert!(matches!(
            runner.approve_for_publish(),
            Err(AutopilotError::InvalidStageTransition { .. })
        ));

        let gate_state = runner.run_until_gate(&mut executor).expect("runs to gate");
        assert_eq!(*gate_state, JobLifecycleState::AwaitingHumanApproval);
        assert_eq!(runner.checkpoints().len(), 8);
        assert_eq!(runner.total_tokens_used(), 1_100);
        assert_eq!(
            runner.checkpoints().last().expect("last").stage,
            PipelineStage::C2paSigned
        );

        runner.approve_for_publish().expect("human approves");
        assert_eq!(*runner.state(), JobLifecycleState::ApprovedReadyToPublish);
    }

    #[test]
    fn pipeline_resumes_from_last_checkpoint_after_transient_render_failure() {
        struct FlakyRenderExecutor {
            failed_once: bool,
            runs: Vec<PipelineStage>,
        }
        impl PipelineStageExecutor for FlakyRenderExecutor {
            fn execute_stage(
                &mut self,
                stage: PipelineStage,
                spec: &AutopilotJobSpec,
            ) -> AutopilotResult<StageCheckpoint> {
                self.runs.push(stage);
                if stage == PipelineStage::Rendered && !self.failed_once {
                    self.failed_once = true;
                    return Err(AutopilotError::StageExecutionFailed {
                        stage: stage.as_str(),
                        reason: "transient GPU device reset".to_owned(),
                    });
                }
                Ok(StageCheckpoint {
                    stage,
                    output_summary: format!("ok: {}", spec.job_id),
                    tokens_used: 100,
                })
            }
        }

        let mut runner = AutopilotJobRunner::new(sample_spec()).expect("valid runner");
        let mut executor = FlakyRenderExecutor {
            failed_once: false,
            runs: Vec::new(),
        };

        let first_attempt = runner.run_until_gate(&mut executor);
        assert!(matches!(
            first_attempt,
            Err(AutopilotError::StageExecutionFailed {
                stage: "rendered",
                ..
            })
        ));
        assert_eq!(runner.checkpoints().len(), 5);

        // Resume: earlier 5 stages are NOT re-executed; only Rendered, Thumbnail, C2PA run.
        let resumed = runner.run_until_gate(&mut executor).expect("resume succeeds");
        assert_eq!(*resumed, JobLifecycleState::AwaitingHumanApproval);
        assert_eq!(runner.checkpoints().len(), 8);
        assert_eq!(executor.runs.len(), 9); // 5 ok + 1 failed Render + 3 resumed stages.
    }

    #[test]
    fn pipeline_enforces_token_budget_and_rejects_invalid_job_specs() {
        let mut tight_budget = sample_spec();
        tight_budget.max_llm_tokens_budget = 500;
        let mut runner = AutopilotJobRunner::new(tight_budget).expect("valid runner");
        let mut executor = DeterministicDryRunExecutor::default();

        assert!(matches!(
            runner.run_until_gate(&mut executor),
            Err(AutopilotError::TokenBudgetExceeded {
                used_tokens: 800,
                max_tokens: 500
            })
        ));

        let mut bad_spec = sample_spec();
        bad_spec.target_duration_sec = 0;
        assert!(matches!(
            AutopilotJobRunner::new(bad_spec),
            Err(AutopilotError::InvalidJobSpec { .. })
        ));
    }

    #[test]
    fn viral_auto_edit_cuts_silence_fillers_retakes_and_emits_hook_zoom() {
        let req = AutoEditRequest {
            segments: vec![
                TranscriptSegment {
                    start_ms: 0,
                    end_ms: 800,
                    text: "...".to_owned(),
                    rms_db: -48.0,
                },
                TranscriptSegment {
                    start_ms: 800,
                    end_ms: 1_400,
                    text: "um, you know".to_owned(),
                    rms_db: -18.0,
                },
                TranscriptSegment {
                    start_ms: 1_400,
                    end_ms: 3_200,
                    text: "Today we build a fast editor".to_owned(),
                    rms_db: -16.0,
                },
                TranscriptSegment {
                    start_ms: 3_200,
                    end_ms: 5_200,
                    text: "Today we build a really fast editor!".to_owned(),
                    rms_db: -15.0,
                },
            ],
            silence_threshold_db: -40.0,
            min_silence_ms: 400,
            remove_fillers: true,
            remove_retakes: true,
            enable_hook_zoom: true,
        };

        let plan = plan_viral_auto_edit(&req).expect("valid plan");
        assert_eq!(plan.original_duration_ms, 5_200);
        assert_eq!(plan.cuts.len(), 3);
        assert_eq!(plan.cuts[0].reason, CutReason::Silence);
        assert_eq!(plan.cuts[1].reason, CutReason::FillerWord);
        assert_eq!(plan.cuts[2].reason, CutReason::RetakeDuplicate);
        assert_eq!(plan.time_saved_ms, 3_200);
        assert_eq!(plan.edited_duration_ms, 2_000);
        assert_eq!(plan.hook_window_ms, 3_000);
        assert!(plan
            .zoom_keyframes
            .iter()
            .any(|k| k.time_ms == 0 && (k.scale - 1.12).abs() < f32::EPSILON));
        assert!(plan
            .zoom_keyframes
            .iter()
            .all(|k| (1.00..=1.18).contains(&k.scale)));

        // Negative: empty segments and inverted bounds.
        assert!(plan_viral_auto_edit(&AutoEditRequest {
            segments: Vec::new(),
            ..req.clone()
        })
        .is_err());
        assert!(plan_viral_auto_edit(&AutoEditRequest {
            segments: vec![TranscriptSegment {
                start_ms: 500,
                end_ms: 500,
                text: "bad".to_owned(),
                rms_db: -12.0,
            }],
            ..req
        })
        .is_err());
    }

    #[test]
    fn seo_pack_formats_mm_ss_chapters_and_validates_inputs() {
        let pack = generate_seo_pack(&SeoPackRequest {
            topic: "Rust Video Editing".to_owned(),
            transcript_highlights: vec![
                "Zero-copy timeline".to_owned(),
                "Hardware encode".to_owned(),
            ],
            duration_ms: 180_000,
            platform: "YouTube".to_owned(),
        })
        .expect("seo pack");

        assert_eq!(pack.chapters.len(), 3);
        assert_eq!(pack.chapters[0].formatted_time, "00:00");
        assert_eq!(pack.chapters[1].formatted_time, "01:00");
        assert_eq!(pack.chapters[2].formatted_time, "02:00");
        assert!(pack.hashtags.iter().any(|h| h == "#capstudio"));
        assert!(pack.description.contains("01:00 Zero-copy timeline"));

        assert!(generate_seo_pack(&SeoPackRequest {
            topic: "   ".to_owned(),
            transcript_highlights: Vec::new(),
            duration_ms: 60_000,
            platform: "Shorts".to_owned(),
        })
        .is_err());
        assert!(generate_seo_pack(&SeoPackRequest {
            topic: "Valid".to_owned(),
            transcript_highlights: Vec::new(),
            duration_ms: 0,
            platform: "Shorts".to_owned(),
        })
        .is_err());
    }

    #[test]
    fn audiogram_recipe_validates_hex_ratio_and_duration() {
        let recipe = build_audiogram_recipe(&AudiogramRequest {
            title: "Creator Deep Dive".to_owned(),
            speaker_name: "Alex Rivera".to_owned(),
            aspect_ratio: "9:16".to_owned(),
            style: AudiogramStyle::CircularPulse,
            accent_hex: "#ff5500".to_owned(),
            duration_ms: 45_000,
        })
        .expect("valid recipe");

        assert_eq!((recipe.width, recipe.height), (1080, 1920));
        assert_eq!(recipe.accent_hex, "#FF5500");
        assert_eq!(recipe.bar_count, 64);
        assert_eq!(recipe.safe_zone_margin_pct, 12);

        // Negative cases: bad hex, unsupported aspect ratio, zero duration.
        assert!(build_audiogram_recipe(&AudiogramRequest {
            title: "Ep".to_owned(),
            speaker_name: "Host".to_owned(),
            aspect_ratio: "9:16".to_owned(),
            style: AudiogramStyle::WaveformBars,
            accent_hex: "ff5500".to_owned(),
            duration_ms: 10_000,
        })
        .is_err());
        assert!(build_audiogram_recipe(&AudiogramRequest {
            title: "Ep".to_owned(),
            speaker_name: "Host".to_owned(),
            aspect_ratio: "4:3".to_owned(),
            style: AudiogramStyle::MinimalSpectrum,
            accent_hex: "#112233".to_owned(),
            duration_ms: 10_000,
        })
        .is_err());
    }

    #[test]
    fn source_to_video_enforces_security_and_builds_runnable_autopilot_job() {
        let recipe = compile_source_to_video_recipe(&SourceToVideoRequest {
            source_kind: ContentSourceKind::HttpsUrl,
            source_payload: "https://capstudio.dev/blog/fast-edits".to_owned(),
            target_duration_sec: 45,
            target_platforms: vec!["YouTube Shorts".to_owned()],
        })
        .expect("valid https url recipe");

        assert!(AutopilotJobRunner::new(recipe.autopilot_job).is_ok());

        let pdf_ok = compile_source_to_video_recipe(&SourceToVideoRequest {
            source_kind: ContentSourceKind::PdfDocumentRef,
            source_payload: "docs/q4_report.pdf".to_owned(),
            target_duration_sec: 60,
            target_platforms: vec!["LinkedIn".to_owned()],
        })
        .expect("valid relative pdf");
        assert_eq!(pdf_ok.template_slug, "pdf_brief_deck");

        // Reject insecure http:// URL.
        assert!(compile_source_to_video_recipe(&SourceToVideoRequest {
            source_kind: ContentSourceKind::HttpsUrl,
            source_payload: "http://example.com/article".to_owned(),
            target_duration_sec: 30,
            target_platforms: Vec::new(),
        })
        .is_err());

        // Reject PDF path traversal and absolute paths and non-.pdf suffix.
        for bad_pdf in ["../secret.pdf", "/etc/passwd.pdf", "\\win\\doc.pdf", "notes.txt"] {
            assert!(
                compile_source_to_video_recipe(&SourceToVideoRequest {
                    source_kind: ContentSourceKind::PdfDocumentRef,
                    source_payload: bad_pdf.to_owned(),
                    target_duration_sec: 30,
                    target_platforms: Vec::new(),
                })
                .is_err(),
                "expected rejection for {bad_pdf}"
            );
        }
    }
}
