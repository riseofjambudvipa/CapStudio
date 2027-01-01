// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_mcp::mask_composite_tool::{MaskCompositeToolRequest, execute_mask_composite_tool};
use capstudio_mcp::neural_stem_six_tool::{NeuralStemSixRequest, execute_neural_stem_six_remix};
use capstudio_mcp::nextgen_onnx_tool::{
    NextGenOnnxMcpStage, NextGenOnnxPlanMcpRequest, execute_nextgen_onnx_plan,
};
use capstudio_mcp::realtime_speech_tool::validate_realtime_speech_mcp_firewall;
use capstudio_mcp::semantic_broll_tool::{SemanticBrollPlanRequest, execute_semantic_broll_plan};

#[test]
fn mcp_execute_entry_points_block_rfc6901_injection_and_bad_models() {
    let bad_onnx = NextGenOnnxPlanMcpRequest {
        pipeline_id: "a/../../admin".into(),
        ram_ceiling_mib: 128,
        stages: vec![NextGenOnnxMcpStage {
            model_id: "wav2lip-gpl".into(),
            license: "GPL-3.0".into(),
            ram_mib: 64,
        }],
        bypass: false,
        emit_patch: true,
    };
    let out_onnx = execute_nextgen_onnx_plan(&bad_onnx);
    assert_eq!(out_onnx["ok"], false);
    assert!(out_onnx.get("dry_run_patch").is_none());

    let bad_stem = NeuralStemSixRequest {
        clip_id: "x/y~1z".into(),
        model_id: "musicgen-gpl".into(),
        license: "GPL-3.0".into(),
        sample_rate_hz: 48_000,
        estimated_ram_mib: 96,
        vocals_gain: 1.0,
        drums_gain: 1.0,
        bass_gain: 1.0,
        guitar_gain: 1.0,
        piano_gain: 1.0,
        other_gain: 1.0,
        solo_stem: None,
        vocal_duck_db: 0.0,
        bypass: false,
        emit_patch: true,
    };
    let out_stem = execute_neural_stem_six_remix(&bad_stem);
    assert_eq!(out_stem["ok"], false);

    let bad_broll = SemanticBrollPlanRequest {
        track_id: "v1/../../clips".into(),
        model_id: "mobileclip-nc".into(),
        license: "CC-BY-NC-4.0".into(),
        estimated_ram_mib: 96,
        cue_queries: vec!["city".into()],
        min_cutaway_ms: 500,
        max_cutaway_ms: 2000,
        min_gap_ms: 250,
        snap_tolerance_ms: 50,
        allow_repeat_media: false,
        bypass: false,
        emit_patch: true,
    };
    let out_broll = execute_semantic_broll_plan(&bad_broll);
    assert_eq!(out_broll["ok"], false);

    let bad_mask = MaskCompositeToolRequest {
        clip_id: "c1/../../tracks/0".into(),
        model_id: "sam2.1-hiera-tiny-int8".into(),
        license: "Apache-2.0".into(),
        estimated_ram_mib: 96,
        bg_desaturate: 0.5,
        bg_gain: 1.0,
        subject_gain: 1.0,
        caption_opacity: 0.9,
        feather_radius: 1,
        bypass: false,
        emit_patch: true,
    };
    assert!(execute_mask_composite_tool(&bad_mask).is_err());

    assert!(validate_realtime_speech_mcp_firewall("voxtral-mini-4b-realtime-int8", "Apache-2.0").is_ok());
    assert!(validate_realtime_speech_mcp_firewall("whisper-custom-nc", "MIT").is_err());
    assert!(validate_realtime_speech_mcp_firewall("thirdparty-whisper-clone", "MIT").is_err());
}
