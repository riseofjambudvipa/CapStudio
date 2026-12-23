// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

typedef CapStudioJsonFn = Pointer<Uint8> Function(Pointer<Uint8>);
typedef CapStudioJson2Fn = Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>);

/// Low-level C-ABI symbol lookup table for all 96 exported `capstudio-bridge`
/// functions across `ffi_abi`, `ffi_media`, `ffi_preview`, `ffi_export_jobs`,
/// `ffi_pro_nle`, `surface_lifecycle`, `ffi_studio_pro`, `ffi_storage`,
/// `ffi_settings`, `ffi_subtitles`, `ffi_denoise_depth`, `ffi_ai_offline`,
/// `ffi_asr_router`, `ffi_stem_mixer`, `ffi_hdr_pipeline`, `ffi_collab_mcp`,
/// `ffi_m17_pro`, `ffi_m17_chroma`, `ffi_m17_color_match`, `ffi_m18_engines`,
/// `ffi_m18_pro_wire`, `ffi_m19_pro`, `ffi_m20_pro`, `ffi_m21_pro`,
/// `ffi_m22_pro`, and `ffi_m23_pro`.
class CapStudioFfiBindings {
  /// Total exported C-ABI symbols bound by this table.
  static const int totalSymbolCount = 96;

  CapStudioFfiBindings(DynamicLibrary lib) {
    // 1-9: Core engine, providers, redaction, memory lifecycle (ffi_abi.rs)
    engineNew = lib.lookup<NativeFunction<Pointer<Void> Function()>>('capstudio_engine_new').asFunction();
    engineFree = lib.lookup<NativeFunction<Void Function(Pointer<Void>)>>('capstudio_engine_free').asFunction();
    executeJson = lib.lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Void>, Pointer<Uint8>)>>('capstudio_engine_execute_json').asFunction();
    snapshotJson = lib.lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Void>)>>('capstudio_engine_snapshot_json').asFunction();
    providersJson = lib.lookup<NativeFunction<Pointer<Uint8> Function()>>('capstudio_providers_json').asFunction();
    redactText = _jsonFn(lib, 'capstudio_redact_text');
    stringFree = lib.lookup<NativeFunction<Void Function(Pointer<Uint8>)>>('capstudio_string_free').asFunction();
    bytesAlloc = lib.lookup<NativeFunction<Pointer<Uint8> Function(IntPtr)>>('capstudio_bytes_alloc').asFunction();
    bytesFree = lib.lookup<NativeFunction<Void Function(Pointer<Uint8>, IntPtr)>>('capstudio_bytes_free').asFunction();

    // 10-11: Live media pipeline (ffi_media.rs)
    exportSampleMp4Json = _json2Fn(lib, 'capstudio_export_sample_mp4_json');
    probeMp4Json = _jsonFn(lib, 'capstudio_probe_mp4_json');

    // 12-13: Preview RGBA & waveform peaks (ffi_preview.rs)
    renderFrameRgba = lib
        .lookup<
            NativeFunction<
                Int64 Function(
                  Uint32,
                  Uint32,
                  Uint64,
                  Pointer<Uint8>,
                  Pointer<Uint8>,
                  IntPtr,
                )>>(
          'capstudio_render_frame_rgba',
        )
        .asFunction();
    extractWaveformPeaksJson = lib
        .lookup<
            NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>, Uint32)>>(
          'capstudio_extract_waveform_peaks_json',
        )
        .asFunction();

    // 14-16: Async export jobs (ffi_export_jobs.rs)
    exportJobStart = _jsonFn(lib, 'capstudio_export_job_start');
    exportJobPoll = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Uint64)>>(
          'capstudio_export_job_poll',
        )
        .asFunction();
    exportJobCancel = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Uint64)>>(
          'capstudio_export_job_cancel',
        )
        .asFunction();

    // 17-21: Pro NLE & on-device AI engines (ffi_pro_nle.rs)
    evalKeyframeCurveJson = _jsonFn(lib, 'capstudio_eval_keyframe_curve_json');
    validateCubeLutJson = _jsonFn(lib, 'capstudio_validate_cube_lut_json');
    listGpuTransitionsJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function()>>(
          'capstudio_list_gpu_transitions_json',
        )
        .asFunction();
    masterAudioPreviewJson = _jsonFn(lib, 'capstudio_master_audio_preview_json');
    autoReframePreviewJson = _jsonFn(lib, 'capstudio_auto_reframe_preview_json');

    // 22-25: GPU texture surface lifecycle (surface_lifecycle.rs)
    surfaceRegister = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Int64, Uint32, Uint32, Uint32)>>(
          'capstudio_surface_register',
        )
        .asFunction();
    surfaceResize = lib
        .lookup<
            NativeFunction<Pointer<Uint8> Function(Uint64, Uint32, Uint32)>>(
          'capstudio_surface_resize',
        )
        .asFunction();
    surfacePresentRgba = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Uint64, Pointer<Uint8>, IntPtr, Uint64)>>(
          'capstudio_surface_present_rgba',
        )
        .asFunction();
    surfaceRelease = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Uint64)>>(
          'capstudio_surface_release',
        )
        .asFunction();

    // 26-28: Studio Pro voice enhancer, retention analyzer & NV12 frame cache
    enhanceVoicePreviewJson =
        _jsonFn(lib, 'capstudio_enhance_voice_preview_json');
    analyzeRetentionJson = _jsonFn(lib, 'capstudio_analyze_retention_json');
    frameCacheProbeJson = _jsonFn(lib, 'capstudio_frame_cache_probe_json');

    // 29-32: SQLite WAL project storage (ffi_storage.rs)
    storageSaveProjectJson = _json2Fn(lib, 'capstudio_storage_save_project_json');
    storageLoadProjectJson = _json2Fn(lib, 'capstudio_storage_load_project_json');
    storageListProjectsJson =
        _jsonFn(lib, 'capstudio_storage_list_projects_json');
    storageDeleteProjectJson =
        _json2Fn(lib, 'capstudio_storage_delete_project_json');

    // 33-34: Subtitle export/import (.srt/.vtt/.ass) (ffi_subtitles.rs)
    subtitlesExportJson = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(
                  Pointer<Uint8>,
                  Pointer<Uint8>,
                  Pointer<Uint8>,
                )>>(
          'capstudio_subtitles_export_json',
        )
        .asFunction();
    subtitlesImportJson = _json2Fn(lib, 'capstudio_subtitles_import_json');

    // 35-36: M14.3 ONNX denoise/matting & 3-layer depth compositor probes
    denoiseMattingProbeJson =
        _jsonFn(lib, 'capstudio_denoise_matting_probe_json');
    depthBehindSubjectProbeJson =
        _jsonFn(lib, 'capstudio_depth_behind_subject_probe_json');

    // 37-38: SQLite WAL app_settings persistence (ffi_settings.rs)
    storageSetSettingJson = _jsonFn(lib, 'capstudio_storage_set_setting_json');
    storageGetSettingJson = _jsonFn(lib, 'capstudio_storage_get_setting_json');

    // 39-49: M15.6 + M16 on-device AI, ASR, Stem Mixer, HDR, Collab & MCP
    whisperPlanDecodeJson = _jsonFn(lib, 'capstudio_whisper_plan_decode_json');
    dtwAlignJson = _jsonFn(lib, 'capstudio_dtw_align_json');
    neuralVadJson = _jsonFn(lib, 'capstudio_neural_vad_json');
    diarizeAhcJson = _jsonFn(lib, 'capstudio_diarize_ahc_json');
    ttsVisemeJson = _jsonFn(lib, 'capstudio_tts_viseme_json');
    semanticEmojiJson = _jsonFn(lib, 'capstudio_semantic_emoji_json');
    asrRouteJson = _jsonFn(lib, 'capstudio_asr_route_json');
    stemMixerProbeJson = _jsonFn(lib, 'capstudio_stem_mixer_probe_json');
    hdrPipelineProbeJson = _jsonFn(lib, 'capstudio_hdr_pipeline_probe_json');
    collabReviewBranchJson = _jsonFn(lib, 'capstudio_collab_review_branch_json');
    mcpTelemetryJson = _jsonFn(lib, 'capstudio_mcp_telemetry_json');

    // 50-52: M17.5 Video scopes, beat-sync & multicam auto-director (ffi_m17_pro.rs)
    computeVideoScopesJson = _jsonFn(lib, 'capstudio_compute_video_scopes_json');
    detectBeatsJson = _jsonFn(lib, 'capstudio_detect_beats_json');
    multicamAutodirectJson = _jsonFn(lib, 'capstudio_multicam_autodirect_json');

    // 53-54: M17.8 Chroma Key & M17.9 Oklab Continuity Color Match
    chromaKeyPreviewJson = _jsonFn(lib, 'capstudio_chroma_key_preview_json');
    colorMatchOklabJson = _jsonFn(lib, 'capstudio_color_match_oklab_json');

    // 55-62: M18.5 Wave 1 Core Engines & Pro Pipeline Wiring
    timeRemapPlanJson = _jsonFn(lib, 'capstudio_time_remap_plan_json');
    hslPowerWindowJson = _jsonFn(lib, 'capstudio_hsl_power_window_json');
    audioEqDeEsserJson = _jsonFn(lib, 'capstudio_audio_eq_deesser_json');
    motionTrack2dJson = _jsonFn(lib, 'capstudio_motion_track_2d_json');
    vfxStabilizeTrackJson = _jsonFn(lib, 'capstudio_vfx_stabilize_track_json');
    c2paSignVerifyJson = _jsonFn(lib, 'capstudio_c2pa_sign_verify_json');
    interchangeConformJson = _jsonFn(lib, 'capstudio_interchange_conform_json');
    wasmExecuteDryRunJson = _jsonFn(lib, 'capstudio_wasm_execute_dry_run_json');

    // 63-66: M19.5 Pro Engines (ffi_m19_pro.rs)
    filmEmulationPreviewJson =
        _jsonFn(lib, 'capstudio_film_emulation_preview_json');
    renderAssistOverlayJson =
        _jsonFn(lib, 'capstudio_render_assist_overlay_json');
    audioMultibandDynamicsJson =
        _jsonFn(lib, 'capstudio_audio_multiband_dynamics_json');
    smartCachePlanJson = _jsonFn(lib, 'capstudio_smart_cache_plan_json');

    // 67-71: M20.6 Pro Engines (ffi_m20_pro.rs)
    cameraIdtLutPreviewJson =
        _jsonFn(lib, 'capstudio_camera_idt_lut_preview_json');
    compoundClipEvalJson = _jsonFn(lib, 'capstudio_compound_clip_eval_json');
    audioSpatialBinauralJson =
        _jsonFn(lib, 'capstudio_audio_spatial_binaural_json');
    vfxSceneCutDetectJson = _jsonFn(lib, 'capstudio_vfx_scene_cut_detect_json');
    renderParallax25dJson = _jsonFn(lib, 'capstudio_render_parallax_25d_json');

    // 72-76: M21.6 Pro Engines (ffi_m21_pro.rs)
    opticalFlowWarpJson = _jsonFn(lib, 'capstudio_optical_flow_warp_json');
    audioLoudnessComplianceJson =
        _jsonFn(lib, 'capstudio_audio_loudness_compliance_json');
    audioReactiveFftJson = _jsonFn(lib, 'capstudio_audio_reactive_fft_json');
    timelineTrimOpJson = _jsonFn(lib, 'capstudio_timeline_trim_op_json');
    proxyPlanRelinkJson = _jsonFn(lib, 'capstudio_proxy_plan_relink_json');

    // 77-81: M22.6 Pro Engines (ffi_m22_pro.rs)
    ascCdlRgcJson = _jsonFn(lib, 'capstudio_asc_cdl_rgc_json');
    planarHomographyJson = _jsonFn(lib, 'capstudio_planar_homography_json');
    ambisonicsFoaJson = _jsonFn(lib, 'capstudio_ambisonics_foa_json');
    scriptToTimelineJson = _jsonFn(lib, 'capstudio_script_to_timeline_json');
    edlHdr10PlusJson = _jsonFn(lib, 'capstudio_edl_hdr10plus_json');

    // 82-86: M23.6 Pro Engines (ffi_m23_pro.rs)
    multicamSyncJson = _jsonFn(lib, 'capstudio_multicam_sync_json');
    lutCubeCieJson = _jsonFn(lib, 'capstudio_lut_cube_cie_json');
    gyroStabilizeJson = _jsonFn(lib, 'capstudio_gyro_stabilize_json');
    dynamicEqIsolateJson = _jsonFn(lib, 'capstudio_dynamic_eq_isolate_json');
    captionComplianceJson = _jsonFn(lib, 'capstudio_caption_compliance_json');
    lensDistortionJson = _jsonFn(lib, 'capstudio_lens_distortion_json');
    guidedMatteRefineJson = _jsonFn(lib, 'capstudio_guided_matte_refine_json');
    phaseVocoderStretchJson = _jsonFn(lib, 'capstudio_phase_vocoder_stretch_json');
    reconformDiffJson = _jsonFn(lib, 'capstudio_reconform_diff_json');
    bwfIxmlMetaJson = _jsonFn(lib, 'capstudio_bwf_ixml_meta_json');
    hueCurvesGradeJson = _jsonFn(lib, 'capstudio_hue_curves_grade_json');
    rotoBezierMaskJson = _jsonFn(lib, 'capstudio_roto_bezier_mask_json');
    fdnReverbJson = _jsonFn(lib, 'capstudio_fdn_reverb_json');
    takeCompingJson = _jsonFn(lib, 'capstudio_take_comping_json');
    aleDailiesJson = _jsonFn(lib, 'capstudio_ale_dailies_json');
  }

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  static CapStudioJson2Fn _json2Fn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJson2Fn>>(name).asFunction();

  /// Complete ordered list of all 96 C-ABI symbols bound by this table.
  static const List<String> symbolNames = <String>[
    'capstudio_engine_new',
    'capstudio_engine_free',
    'capstudio_engine_execute_json',
    'capstudio_engine_snapshot_json',
    'capstudio_providers_json',
    'capstudio_redact_text',
    'capstudio_string_free',
    'capstudio_bytes_alloc',
    'capstudio_bytes_free',
    'capstudio_export_sample_mp4_json',
    'capstudio_probe_mp4_json',
    'capstudio_render_frame_rgba',
    'capstudio_extract_waveform_peaks_json',
    'capstudio_export_job_start',
    'capstudio_export_job_poll',
    'capstudio_export_job_cancel',
    'capstudio_eval_keyframe_curve_json',
    'capstudio_validate_cube_lut_json',
    'capstudio_list_gpu_transitions_json',
    'capstudio_master_audio_preview_json',
    'capstudio_auto_reframe_preview_json',
    'capstudio_surface_register',
    'capstudio_surface_resize',
    'capstudio_surface_present_rgba',
    'capstudio_surface_release',
    'capstudio_enhance_voice_preview_json',
    'capstudio_analyze_retention_json',
    'capstudio_frame_cache_probe_json',
    'capstudio_storage_save_project_json',
    'capstudio_storage_load_project_json',
    'capstudio_storage_list_projects_json',
    'capstudio_storage_delete_project_json',
    'capstudio_subtitles_export_json',
    'capstudio_subtitles_import_json',
    'capstudio_denoise_matting_probe_json',
    'capstudio_depth_behind_subject_probe_json',
    'capstudio_storage_set_setting_json',
    'capstudio_storage_get_setting_json',
    'capstudio_whisper_plan_decode_json',
    'capstudio_dtw_align_json',
    'capstudio_neural_vad_json',
    'capstudio_diarize_ahc_json',
    'capstudio_tts_viseme_json',
    'capstudio_semantic_emoji_json',
    'capstudio_asr_route_json',
    'capstudio_stem_mixer_probe_json',
    'capstudio_hdr_pipeline_probe_json',
    'capstudio_collab_review_branch_json',
    'capstudio_mcp_telemetry_json',
    'capstudio_compute_video_scopes_json',
    'capstudio_detect_beats_json',
    'capstudio_multicam_autodirect_json',
    'capstudio_chroma_key_preview_json',
    'capstudio_color_match_oklab_json',
    'capstudio_time_remap_plan_json',
    'capstudio_hsl_power_window_json',
    'capstudio_audio_eq_deesser_json',
    'capstudio_motion_track_2d_json',
    'capstudio_vfx_stabilize_track_json',
    'capstudio_c2pa_sign_verify_json',
    'capstudio_interchange_conform_json',
    'capstudio_wasm_execute_dry_run_json',
    'capstudio_film_emulation_preview_json',
    'capstudio_render_assist_overlay_json',
    'capstudio_audio_multiband_dynamics_json',
    'capstudio_smart_cache_plan_json',
    'capstudio_camera_idt_lut_preview_json',
    'capstudio_compound_clip_eval_json',
    'capstudio_audio_spatial_binaural_json',
    'capstudio_vfx_scene_cut_detect_json',
    'capstudio_render_parallax_25d_json',
    'capstudio_optical_flow_warp_json',
    'capstudio_audio_loudness_compliance_json',
    'capstudio_audio_reactive_fft_json',
    'capstudio_timeline_trim_op_json',
    'capstudio_proxy_plan_relink_json',
    'capstudio_asc_cdl_rgc_json',
    'capstudio_planar_homography_json',
    'capstudio_ambisonics_foa_json',
    'capstudio_script_to_timeline_json',
    'capstudio_edl_hdr10plus_json',
    'capstudio_multicam_sync_json',
    'capstudio_lut_cube_cie_json',
    'capstudio_gyro_stabilize_json',
    'capstudio_dynamic_eq_isolate_json',
    'capstudio_caption_compliance_json',
    'capstudio_lens_distortion_json',
    'capstudio_guided_matte_refine_json',
    'capstudio_phase_vocoder_stretch_json',
    'capstudio_reconform_diff_json',
    'capstudio_bwf_ixml_meta_json',
    'capstudio_hue_curves_grade_json',
    'capstudio_roto_bezier_mask_json',
    'capstudio_fdn_reverb_json',
    'capstudio_take_comping_json',
    'capstudio_ale_dailies_json',
  ];

  late final Pointer<Void> Function() engineNew;
  late final void Function(Pointer<Void>) engineFree;
  late final Pointer<Uint8> Function(Pointer<Void>, Pointer<Uint8>) executeJson;
  late final Pointer<Uint8> Function(Pointer<Void>) snapshotJson;
  late final Pointer<Uint8> Function() providersJson;
  late final CapStudioJsonFn redactText;
  late final void Function(Pointer<Uint8>) stringFree;
  late final Pointer<Uint8> Function(int) bytesAlloc;
  late final void Function(Pointer<Uint8>, int) bytesFree;

  late final CapStudioJson2Fn exportSampleMp4Json;
  late final CapStudioJsonFn probeMp4Json;
  late final int Function(int, int, int, Pointer<Uint8>, Pointer<Uint8>, int)
      renderFrameRgba;
  late final Pointer<Uint8> Function(Pointer<Uint8>, int)
      extractWaveformPeaksJson;

  late final CapStudioJsonFn exportJobStart;
  late final Pointer<Uint8> Function(int) exportJobPoll;
  late final Pointer<Uint8> Function(int) exportJobCancel;

  late final CapStudioJsonFn evalKeyframeCurveJson;
  late final CapStudioJsonFn validateCubeLutJson;
  late final Pointer<Uint8> Function() listGpuTransitionsJson;
  late final CapStudioJsonFn masterAudioPreviewJson;
  late final CapStudioJsonFn autoReframePreviewJson;

  late final Pointer<Uint8> Function(int, int, int, int) surfaceRegister;
  late final Pointer<Uint8> Function(int, int, int) surfaceResize;
  late final Pointer<Uint8> Function(int, Pointer<Uint8>, int, int)
      surfacePresentRgba;
  late final Pointer<Uint8> Function(int) surfaceRelease;

  late final CapStudioJsonFn enhanceVoicePreviewJson;
  late final CapStudioJsonFn analyzeRetentionJson;
  late final CapStudioJsonFn frameCacheProbeJson;

  late final CapStudioJson2Fn storageSaveProjectJson;
  late final CapStudioJson2Fn storageLoadProjectJson;
  late final CapStudioJsonFn storageListProjectsJson;
  late final CapStudioJson2Fn storageDeleteProjectJson;

  late final Pointer<Uint8> Function(
    Pointer<Uint8>,
    Pointer<Uint8>,
    Pointer<Uint8>,
  ) subtitlesExportJson;
  late final CapStudioJson2Fn subtitlesImportJson;

  late final CapStudioJsonFn denoiseMattingProbeJson;
  late final CapStudioJsonFn depthBehindSubjectProbeJson;

  late final CapStudioJsonFn storageSetSettingJson;
  late final CapStudioJsonFn storageGetSettingJson;

  late final CapStudioJsonFn whisperPlanDecodeJson;
  late final CapStudioJsonFn dtwAlignJson;
  late final CapStudioJsonFn neuralVadJson;
  late final CapStudioJsonFn diarizeAhcJson;
  late final CapStudioJsonFn ttsVisemeJson;
  late final CapStudioJsonFn semanticEmojiJson;
  late final CapStudioJsonFn asrRouteJson;
  late final CapStudioJsonFn stemMixerProbeJson;
  late final CapStudioJsonFn hdrPipelineProbeJson;
  late final CapStudioJsonFn collabReviewBranchJson;
  late final CapStudioJsonFn mcpTelemetryJson;
  late final CapStudioJsonFn computeVideoScopesJson;
  late final CapStudioJsonFn detectBeatsJson;
  late final CapStudioJsonFn multicamAutodirectJson;
  late final CapStudioJsonFn chromaKeyPreviewJson;
  late final CapStudioJsonFn colorMatchOklabJson;
  late final CapStudioJsonFn timeRemapPlanJson;
  late final CapStudioJsonFn hslPowerWindowJson;
  late final CapStudioJsonFn audioEqDeEsserJson;
  late final CapStudioJsonFn motionTrack2dJson;
  late final CapStudioJsonFn vfxStabilizeTrackJson;
  late final CapStudioJsonFn c2paSignVerifyJson;
  late final CapStudioJsonFn interchangeConformJson;
  late final CapStudioJsonFn wasmExecuteDryRunJson;
  late final CapStudioJsonFn filmEmulationPreviewJson;
  late final CapStudioJsonFn renderAssistOverlayJson;
  late final CapStudioJsonFn audioMultibandDynamicsJson;
  late final CapStudioJsonFn smartCachePlanJson;
  late final CapStudioJsonFn cameraIdtLutPreviewJson;
  late final CapStudioJsonFn compoundClipEvalJson;
  late final CapStudioJsonFn audioSpatialBinauralJson;
  late final CapStudioJsonFn vfxSceneCutDetectJson;
  late final CapStudioJsonFn renderParallax25dJson;
  late final CapStudioJsonFn opticalFlowWarpJson;
  late final CapStudioJsonFn audioLoudnessComplianceJson;
  late final CapStudioJsonFn audioReactiveFftJson;
  late final CapStudioJsonFn timelineTrimOpJson;
  late final CapStudioJsonFn proxyPlanRelinkJson;
  late final CapStudioJsonFn ascCdlRgcJson;
  late final CapStudioJsonFn planarHomographyJson;
  late final CapStudioJsonFn ambisonicsFoaJson;
  late final CapStudioJsonFn scriptToTimelineJson;
  late final CapStudioJsonFn edlHdr10PlusJson;
  late final CapStudioJsonFn multicamSyncJson;
  late final CapStudioJsonFn lutCubeCieJson;
  late final CapStudioJsonFn gyroStabilizeJson;
  late final CapStudioJsonFn dynamicEqIsolateJson;
  late final CapStudioJsonFn captionComplianceJson;
  late final CapStudioJsonFn lensDistortionJson;
  late final CapStudioJsonFn guidedMatteRefineJson;
  late final CapStudioJsonFn phaseVocoderStretchJson;
  late final CapStudioJsonFn reconformDiffJson;
  late final CapStudioJsonFn bwfIxmlMetaJson;
  late final CapStudioJsonFn hueCurvesGradeJson;
  late final CapStudioJsonFn rotoBezierMaskJson;
  late final CapStudioJsonFn fdnReverbJson;
  late final CapStudioJsonFn takeCompingJson;
  late final CapStudioJsonFn aleDailiesJson;
}
