// SPDX-License-Identifier: Apache-2.0

//! Typed Flutter-Rust FFI bridge contracts, Android `SurfaceProducer` lifecycle management,
//! and 6-platform OS adapter traits for CapStudio.

pub mod desktop_zero_copy;
pub mod desktop_zero_copy_descriptors;
pub mod error;
pub mod mobile_web_zero_copy;
pub mod ffi_abi;
pub mod ffi_ai_offline;
pub mod ffi_ai_offline_media;
pub mod ffi_asr_router;
pub mod ffi_contract;
pub mod ffi_denoise_depth;
pub mod ffi_export_jobs;
pub mod ffi_media;
pub mod ffi_media_params;
pub mod ffi_preview;
pub mod ffi_pro_nle;
pub mod ffi_settings;
pub mod ffi_stem_mixer;
pub mod ffi_collab_mcp;
pub mod ffi_hdr_pipeline;
pub mod ffi_m17_chroma;
pub mod ffi_m17_color_match;
pub mod ffi_m17_pro;
pub mod ffi_m18_engines;
pub mod ffi_m18_pro_wire;
pub mod ffi_m19_pro;
pub mod ffi_m20_pro;
pub mod ffi_m21_pro;
pub mod ffi_m22_pro;
pub mod ffi_m23_pro;
pub mod ffi_m24_pro;
pub mod ffi_m25_pro;
pub mod ffi_m26_pro;
pub mod ffi_m27_pro;
pub mod ffi_m28_pro;
pub mod ffi_m29_pro;
pub mod ffi_m29_rolls;
pub mod ffi_m30_transitions_audio;
pub use ffi_m30_transitions_audio::{capstudio_pro_transition_eval, capstudio_speed_ramp_eval, capstudio_sroll_foley_render, capstudio_voice_fx_apply, capstudio_vroll_safe_zone_layout};
pub mod ffi_m31_vision_fx;
pub mod ffi_m32_nextgen;
pub mod ffi_m33_motion_broadcast;
pub mod ffi_m34_broadcast_qc;
pub mod ffi_m35_code2video_shorts;
pub mod ffi_m36_studio_writing;
pub mod ffi_m37_agent_qa;
pub mod ffi_m38_nextgen_studio;
pub mod ffi_m39_pro_vfx_delivery;
pub mod ffi_m40_nextgen_studio;
pub mod ffi_nextgen_3d_lipsync;
pub mod ffi_nextgen_cine_focus_rack;
pub mod ffi_nextgen_prompt_mask_track;
pub mod ffi_nextgen_broll_plan;
pub mod ffi_nextgen_mask_composite;
pub mod ffi_nextgen_diarized_index;
pub mod ffi_nextgen_dubbing_timeline;
pub mod ffi_nextgen_render_3d_relight;
pub mod ffi_nextgen_onnx_plan;
pub mod ffi_nextgen_stem_six;
pub mod ffi_nextgen_speech_captions;
pub mod ffi_nextgen_splat_flythrough;
pub mod ffi_nextgen_splat_sort;
pub mod ffi_nextgen_audio;
pub mod ffi_nextgen_vision;
pub use ffi_m31_vision_fx::{capstudio_bg_depth_fx_eval, capstudio_face_retouch_apply, capstudio_magic_erase_brush_mask_eval, capstudio_one_euro_reframe_track, capstudio_vision_model_registry_probe};
pub use ffi_m32_nextgen::{
    capstudio_dialogue_polish_json, capstudio_gaze_mls_warp_json,
    capstudio_split_wipe_kawase_json, capstudio_viral_highlights_json,
};
pub use ffi_m33_motion_broadcast::{
    capstudio_batch_repurpose_json, capstudio_deflicker_pip_json, capstudio_spring_motion_json,
    capstudio_ttml_chapters_json,
};
pub use ffi_m34_broadcast_qc::{capstudio_aces2_dv_trim_json, capstudio_broadcast_r128_guard_json, capstudio_proxy_conform_audit_json, capstudio_pse_gamut_qc_json};
pub use ffi_m35_code2video_shorts::{capstudio_code2video_archetype_json, capstudio_gameplay_story_blueprint_json, capstudio_word_sync_short_bridge_json};
pub use ffi_nextgen_3d_lipsync::{
    capstudio_dubbing_lipsync_localize_json, capstudio_gaussian_splat_3d_json,
    capstudio_musetalk_lipsync_json,
};
pub use ffi_nextgen_cine_focus_rack::capstudio_cine_focus_rack_json;
pub use ffi_nextgen_prompt_mask_track::capstudio_prompt_mask_track_json;
pub use ffi_nextgen_broll_plan::capstudio_semantic_broll_plan_json;
pub use ffi_nextgen_mask_composite::capstudio_prompt_mask_composite_json;
pub use ffi_nextgen_diarized_index::capstudio_realtime_diarized_index_json;
pub use ffi_nextgen_dubbing_timeline::capstudio_dubbing_timeline_plan_json;
pub use ffi_nextgen_render_3d_relight::capstudio_render_3d_splat_relight_json;
pub use ffi_nextgen_onnx_plan::capstudio_nextgen_onnx_plan_json;
pub use ffi_nextgen_stem_six::capstudio_neural_stem_six_json;
pub use ffi_nextgen_speech_captions::capstudio_realtime_speech_captions_json;
pub use ffi_nextgen_splat_flythrough::capstudio_gaussian_splat_flythrough_json;
pub use ffi_nextgen_splat_sort::capstudio_gaussian_splat_sort_json;
pub use ffi_nextgen_audio::{capstudio_neural_stem_separate_json, capstudio_realtime_speech_stream_json};
pub use ffi_nextgen_vision::{capstudio_cine_focus_json, capstudio_intelli_search_json, capstudio_prompt_to_mask_json};
pub use ffi_m36_studio_writing::{capstudio_studio_shot_bridge_json, capstudio_toon_horror_archetype_json, capstudio_toon_horror_studio_json, capstudio_writing_intelligence_json};
pub use ffi_m37_agent_qa::{capstudio_canvas_film_qa_json, capstudio_chat_edit_verifier_json, capstudio_video_md_ir_json};
pub use ffi_m38_nextgen_studio::{capstudio_adm_ear_bt2446_qc_json, capstudio_dotlottie_reactive_graph_json, capstudio_music_retarget_ambience_json, capstudio_review_loop_sync_json};
pub use ffi_m39_pro_vfx_delivery::{capstudio_c2pa_wit_abr_delivery_json, capstudio_podcast_multicam_lipsync_json, capstudio_rolling_shutter_halation_json, capstudio_spectral_voice_master_json};
pub use ffi_m40_nextgen_studio::{capstudio_dugan_dubbing_dsp_json, capstudio_perceptual_rate_control_json, capstudio_retention_pacing_repair_json, capstudio_temporal_denoise_lut_json};
pub mod ffi_studio_pro;
pub mod ffi_storage;
pub mod ffi_subtitles;
pub mod frame_cache_bridge;
pub mod platform_adapter;
pub mod surface_ffi;
pub mod surface_lifecycle;

pub use error::{BridgeError, BridgeResult};
pub use ffi_ai_offline::*;
pub use ffi_asr_router::capstudio_asr_route_json;
pub use ffi_stem_mixer::capstudio_stem_mixer_probe_json;
pub use ffi_collab_mcp::{capstudio_collab_review_branch_json, capstudio_mcp_telemetry_json};
pub use ffi_hdr_pipeline::capstudio_hdr_pipeline_probe_json;
pub use ffi_m17_chroma::capstudio_chroma_key_preview_json;
pub use ffi_m17_color_match::capstudio_color_match_oklab_json;
pub use ffi_m17_pro::{
    capstudio_compute_video_scopes_json, capstudio_detect_beats_json,
    capstudio_multicam_autodirect_json,
};
pub use ffi_m18_engines::{
    capstudio_audio_eq_deesser_json, capstudio_hsl_power_window_json,
    capstudio_motion_track_2d_json, capstudio_time_remap_plan_json,
};
pub use ffi_m18_pro_wire::{
    capstudio_c2pa_sign_verify_json, capstudio_interchange_conform_json,
    capstudio_vfx_stabilize_track_json, capstudio_wasm_execute_dry_run_json,
};
pub use ffi_m19_pro::{
    capstudio_audio_multiband_dynamics_json, capstudio_film_emulation_preview_json,
    capstudio_render_assist_overlay_json, capstudio_smart_cache_plan_json,
};
pub use ffi_m20_pro::{
    capstudio_audio_spatial_binaural_json, capstudio_camera_idt_lut_preview_json,
    capstudio_compound_clip_eval_json, capstudio_render_parallax_25d_json,
    capstudio_vfx_scene_cut_detect_json,
};
pub use ffi_m21_pro::{
    capstudio_audio_loudness_compliance_json, capstudio_audio_reactive_fft_json,
    capstudio_optical_flow_warp_json, capstudio_proxy_plan_relink_json,
    capstudio_timeline_trim_op_json,
};
pub use ffi_m22_pro::{
    capstudio_ambisonics_foa_json, capstudio_asc_cdl_rgc_json, capstudio_edl_hdr10plus_json,
    capstudio_planar_homography_json, capstudio_script_to_timeline_json,
};
pub use ffi_m24_pro::{
    capstudio_bwf_ixml_meta_json, capstudio_guided_matte_refine_json,
    capstudio_lens_distortion_json, capstudio_phase_vocoder_stretch_json,
    capstudio_reconform_diff_json,
};
pub use ffi_m25_pro::{
    capstudio_ale_dailies_json, capstudio_fdn_reverb_json, capstudio_hue_curves_grade_json,
    capstudio_roto_bezier_mask_json, capstudio_take_comping_json,
};
pub use ffi_m26_pro::{
    capstudio_audio_restore_json, capstudio_color_wheels_grade_json,
    capstudio_imf_package_validate_json, capstudio_telea_inpaint_json,
    capstudio_tempo_map_eval_json,
};
pub use ffi_m27_pro::{
    capstudio_adm_bwf_validate_json, capstudio_anamorphic_glow_blur_json,
    capstudio_kalman_box_track_json, capstudio_marker_chapter_sync_json,
    capstudio_true_peak_limiter_json,
};
pub use ffi_m29_pro::{capstudio_temporal_magic_erase_json, capstudio_viral_fx_pack_json};
pub use ffi_m29_rolls::capstudio_multi_roll_plan_json;
pub use ffi_m28_pro::{
    capstudio_audiogram_recipe_json, capstudio_seo_pack_json, capstudio_source_to_video_json,
    capstudio_story_blueprint_json, capstudio_viral_auto_edit_json,
};
pub use ffi_m23_pro::{
    capstudio_caption_compliance_json, capstudio_dynamic_eq_isolate_json,
    capstudio_gyro_stabilize_json, capstudio_lut_cube_cie_json, capstudio_multicam_sync_json,
};
pub use ffi_denoise_depth::*;
pub use ffi_settings::{
    capstudio_storage_get_setting_json, capstudio_storage_set_setting_json,
};
pub use frame_cache_bridge::{
    FrameCacheBridgeSession, PlatformFrameImportSpec, ScrubLookupOutcome,
    platform_frame_import_spec, validate_handle_for_platform,
};
pub use ffi_contract::{
    BridgeCommand, BridgePayload, BridgeRequest, BridgeResponse, BridgeRouter,
    FFI_PROTOCOL_VERSION, FfiWireCodec, MAX_FFI_PAYLOAD_BYTES,
};
pub use platform_adapter::{
    GraphicsBackend, MemoryTier, OsPlatformAdapter, PlatformCapabilities, StaticPlatformAdapter,
    TargetPlatform,
};
pub use surface_lifecycle::{
    MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH, SurfaceDescriptor, SurfacePixelFormat,
    SurfaceProducerRegistry, SurfaceState, validate_surface_dimensions,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_codec_and_router_handle_handshake_seek_and_reject_invalid_inputs() {
        let codec = FfiWireCodec::new(1024);
        let adapter = StaticPlatformAdapter::compliant_default(TargetPlatform::Android, 4096);
        let mut router = BridgeRouter::new(adapter);

        let handshake_req = BridgeRequest {
            request_id: 1,
            protocol_version: FFI_PROTOCOL_VERSION,
            command: BridgeCommand::Handshake {
                viewport_width: 360,
                viewport_height: 640,
                device_pixel_ratio: 2.0,
            },
        };
        let encoded = codec.encode_request(&handshake_req).expect("encode handshake");
        let decoded = codec.decode_request(&encoded).expect("decode handshake");
        let response = router.dispatch(decoded).expect("handshake succeeds");

        match response.payload {
            BridgePayload::HandshakeAck {
                protocol_version,
                capabilities,
            } => {
                assert_eq!(protocol_version, FFI_PROTOCOL_VERSION);
                assert_eq!(capabilities.platform, TargetPlatform::Android);
                assert_eq!(capabilities.memory_tier, MemoryTier::Budget);
                assert_eq!(capabilities.flutter_image_cache_cap_mib, 50);
                assert_eq!(capabilities.android_page_size_bytes, Some(16_384));
            }
            other => panic!("unexpected payload: {other:?}"),
        }

        let seek_resp = router
            .dispatch(BridgeRequest {
                request_id: 2,
                protocol_version: FFI_PROTOCOL_VERSION,
                command: BridgeCommand::SeekRational {
                    numerator: 1001,
                    denominator: 30_000,
                },
            })
            .expect("valid rational seek");
        assert_eq!(router.last_seek(), (1001, 30_000));
        assert_eq!(
            seek_resp.payload,
            BridgePayload::SeekAck {
                numerator: 1001,
                denominator: 30_000,
            }
        );

        // Negative cases: zero denominator, non-finite DPR, and oversized wire payload.
        let bad_seek = router.dispatch(BridgeRequest {
            request_id: 3,
            protocol_version: FFI_PROTOCOL_VERSION,
            command: BridgeCommand::SeekRational {
                numerator: 10,
                denominator: 0,
            },
        });
        assert!(matches!(
            bad_seek,
            Err(BridgeError::InvalidFrameDenominator { denominator: 0 })
        ));

        let bad_dpr = router.dispatch(BridgeRequest {
            request_id: 4,
            protocol_version: FFI_PROTOCOL_VERSION,
            command: BridgeCommand::Handshake {
                viewport_width: 120,
                viewport_height: 240,
                device_pixel_ratio: f32::NAN,
            },
        });
        assert!(matches!(bad_dpr, Err(BridgeError::InvalidDevicePixelRatio)));

        let oversized = vec![b' '; 2048];
        assert!(matches!(
            codec.decode_request(&oversized),
            Err(BridgeError::PayloadTooLarge {
                actual_bytes: 2048,
                max_bytes: 1024
            })
        ));
    }

    #[test]
    fn android_surface_producer_blocks_writes_when_paused_and_bumps_generation_on_resume() {
        let adapter = StaticPlatformAdapter::compliant_default(TargetPlatform::Android, 6144);
        let mut router = BridgeRouter::new(adapter);

        let created = router
            .dispatch(BridgeRequest {
                request_id: 10,
                protocol_version: FFI_PROTOCOL_VERSION,
                command: BridgeCommand::RegisterSurface {
                    flutter_texture_id: 77,
                    width: 1080,
                    height: 1920,
                    pixel_format: SurfacePixelFormat::Rgba8UnormSrgb,
                },
            })
            .expect("register surface");
        let surface_id = match created.payload {
            BridgePayload::SurfaceState(desc) => {
                assert_eq!(desc.state, SurfaceState::Active);
                assert_eq!(desc.generation, 1);
                desc.surface_id
            }
            other => panic!("unexpected payload: {other:?}"),
        };

        // Present frame while active.
        let presented = router
            .dispatch(BridgeRequest {
                request_id: 11,
                protocol_version: FFI_PROTOCOL_VERSION,
                command: BridgeCommand::PresentSurfaceFrame { surface_id },
            })
            .expect("present while active");
        assert!(matches!(
            presented.payload,
            BridgePayload::SurfaceState(SurfaceDescriptor {
                frames_presented: 1,
                ..
            })
        ));

        // Android background event: onSurfaceCleanup transitions surface to PausedNeedsRecreate.
        let paused = router
            .dispatch(BridgeRequest {
                request_id: 12,
                protocol_version: FFI_PROTOCOL_VERSION,
                command: BridgeCommand::SurfaceCleanup { surface_id },
            })
            .expect("cleanup succeeds");
        assert!(matches!(
            paused.payload,
            BridgePayload::SurfaceState(SurfaceDescriptor {
                state: SurfaceState::PausedNeedsRecreate,
                ..
            })
        ));

        // Presenting while paused MUST fail closed to prevent dangling native surface writes.
        let blocked_present = router.dispatch(BridgeRequest {
            request_id: 13,
            protocol_version: FFI_PROTOCOL_VERSION,
            command: BridgeCommand::PresentSurfaceFrame { surface_id },
        });
        assert!(matches!(
            blocked_present,
            Err(BridgeError::InvalidSurfaceState {
                operation: "present_frame",
                state: "PausedNeedsRecreate",
                ..
            })
        ));

        // Android foreground resume: onSurfaceAvailable bumps generation and re-enables rendering.
        let resumed = router
            .dispatch(BridgeRequest {
                request_id: 14,
                protocol_version: FFI_PROTOCOL_VERSION,
                command: BridgeCommand::SurfaceAvailable {
                    surface_id,
                    width: 1920,
                    height: 1080,
                },
            })
            .expect("resume succeeds");
        assert!(matches!(
            resumed.payload,
            BridgePayload::SurfaceState(SurfaceDescriptor {
                state: SurfaceState::Active,
                generation: 2,
                width: 1920,
                height: 1080,
                ..
            })
        ));

        // Destroy surface and confirm use-after-destroy is rejected.
        router
            .dispatch(BridgeRequest {
                request_id: 15,
                protocol_version: FFI_PROTOCOL_VERSION,
                command: BridgeCommand::DestroySurface { surface_id },
            })
            .expect("destroy succeeds");
        let after_destroy = router.dispatch(BridgeRequest {
            request_id: 16,
            protocol_version: FFI_PROTOCOL_VERSION,
            command: BridgeCommand::SurfaceAvailable {
                surface_id,
                width: 1080,
                height: 1920,
            },
        });
        assert!(matches!(
            after_destroy,
            Err(BridgeError::InvalidSurfaceState {
                state: "Destroyed",
                ..
            })
        ));
    }

    #[test]
    fn platform_compliance_gates_enforce_android_16kb_web_coop_and_budget_ram_cap() {
        for platform in [
            TargetPlatform::Windows,
            TargetPlatform::MacOs,
            TargetPlatform::Linux,
            TargetPlatform::Android,
            TargetPlatform::Ios,
            TargetPlatform::Web,
        ] {
            let adapter = StaticPlatformAdapter::compliant_default(platform, 4096);
            assert!(
                adapter.verify_runtime_gates().is_ok(),
                "compliant default should pass for {}",
                platform.as_str()
            );
        }

        // Negative: Android with legacy 4 KB page size must fail compliance gate.
        let mut bad_android =
            StaticPlatformAdapter::compliant_default(TargetPlatform::Android, 4096).capabilities();
        bad_android.android_page_size_bytes = Some(4096);
        assert!(matches!(
            bad_android.validate_compliance(),
            Err(BridgeError::PlatformComplianceFailed {
                platform: "android",
                ..
            })
        ));

        // Negative: Web without COOP/COEP cross-origin isolation must fail.
        let mut bad_web =
            StaticPlatformAdapter::compliant_default(TargetPlatform::Web, 8192).capabilities();
        bad_web.web_cross_origin_isolated = Some(false);
        assert!(matches!(
            bad_web.validate_compliance(),
            Err(BridgeError::PlatformComplianceFailed {
                platform: "web",
                ..
            })
        ));

        // Negative: Budget RAM tier with >50 MiB Flutter ImageCache must fail.
        let mut bad_budget =
            StaticPlatformAdapter::compliant_default(TargetPlatform::Linux, 4096).capabilities();
        bad_budget.flutter_image_cache_cap_mib = 128;
        assert!(matches!(
            bad_budget.validate_compliance(),
            Err(BridgeError::PlatformComplianceFailed {
                platform: "linux",
                ..
            })
        ));
    }
}

