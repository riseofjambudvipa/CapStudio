// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

/// Low-level C-ABI symbol lookup table for all 49 exported `capstudio-bridge`
/// functions across `ffi_abi`, `ffi_media`, `ffi_preview`, `ffi_export_jobs`,
/// `ffi_pro_nle`, `surface_lifecycle`, `ffi_studio_pro`, `ffi_storage`,
/// `ffi_settings`, `ffi_subtitles`, and `ffi_denoise_depth`.
class CapStudioFfiBindings {
  CapStudioFfiBindings(DynamicLibrary lib) {
    // 1-9: Core engine, providers, redaction, memory lifecycle (ffi_abi.rs)
    engineNew = lib
        .lookup<NativeFunction<Pointer<Void> Function()>>('capstudio_engine_new')
        .asFunction();
    engineFree = lib
        .lookup<NativeFunction<Void Function(Pointer<Void>)>>(
          'capstudio_engine_free',
        )
        .asFunction();
    executeJson = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Pointer<Void>, Pointer<Uint8>)>>(
          'capstudio_engine_execute_json',
        )
        .asFunction();
    snapshotJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Void>)>>(
          'capstudio_engine_snapshot_json',
        )
        .asFunction();
    providersJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function()>>(
          'capstudio_providers_json',
        )
        .asFunction();
    redactText = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_redact_text',
        )
        .asFunction();
    stringFree = lib
        .lookup<NativeFunction<Void Function(Pointer<Uint8>)>>(
          'capstudio_string_free',
        )
        .asFunction();
    bytesAlloc = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(IntPtr)>>(
          'capstudio_bytes_alloc',
        )
        .asFunction();
    bytesFree = lib
        .lookup<NativeFunction<Void Function(Pointer<Uint8>, IntPtr)>>(
          'capstudio_bytes_free',
        )
        .asFunction();

    // 10-11: Live media pipeline (ffi_media.rs)
    exportSampleMp4Json = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)>>(
          'capstudio_export_sample_mp4_json',
        )
        .asFunction();
    probeMp4Json = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_probe_mp4_json',
        )
        .asFunction();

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
    exportJobStart = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_export_job_start',
        )
        .asFunction();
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
    evalKeyframeCurveJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_eval_keyframe_curve_json',
        )
        .asFunction();
    validateCubeLutJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_validate_cube_lut_json',
        )
        .asFunction();
    listGpuTransitionsJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function()>>(
          'capstudio_list_gpu_transitions_json',
        )
        .asFunction();
    masterAudioPreviewJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_master_audio_preview_json',
        )
        .asFunction();
    autoReframePreviewJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_auto_reframe_preview_json',
        )
        .asFunction();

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

    // 26-28: Studio Pro voice enhancer, retention analyzer & NV12 frame cache (ffi_studio_pro.rs)
    enhanceVoicePreviewJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_enhance_voice_preview_json',
        )
        .asFunction();
    analyzeRetentionJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_analyze_retention_json',
        )
        .asFunction();
    frameCacheProbeJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_frame_cache_probe_json',
        )
        .asFunction();

    // 29-32: SQLite WAL project storage (ffi_storage.rs)
    storageSaveProjectJson = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)>>(
          'capstudio_storage_save_project_json',
        )
        .asFunction();
    storageLoadProjectJson = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)>>(
          'capstudio_storage_load_project_json',
        )
        .asFunction();
    storageListProjectsJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_storage_list_projects_json',
        )
        .asFunction();
    storageDeleteProjectJson = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)>>(
          'capstudio_storage_delete_project_json',
        )
        .asFunction();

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
    subtitlesImportJson = lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)>>(
          'capstudio_subtitles_import_json',
        )
        .asFunction();

    // 35-36: M14.3 ONNX denoise/matting & 3-layer depth compositor probes (ffi_denoise_depth.rs)
    denoiseMattingProbeJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_denoise_matting_probe_json',
        )
        .asFunction();
    depthBehindSubjectProbeJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_depth_behind_subject_probe_json',
        )
        .asFunction();

    // 37-38: SQLite WAL app_settings persistence (ffi_settings.rs)
    storageSetSettingJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_storage_set_setting_json',
        )
        .asFunction();
    storageGetSettingJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_storage_get_setting_json',
        )
        .asFunction();

    // 39-44: M15.6 On-device AI C-ABI surface (ffi_ai_offline.rs)
    whisperPlanDecodeJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_whisper_plan_decode_json',
        )
        .asFunction();
    dtwAlignJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_dtw_align_json',
        )
        .asFunction();
    neuralVadJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_neural_vad_json',
        )
        .asFunction();
    diarizeAhcJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_diarize_ahc_json',
        )
        .asFunction();
    ttsVisemeJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_tts_viseme_json',
        )
        .asFunction();
    semanticEmojiJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_semantic_emoji_json',
        )
        .asFunction();
    asrRouteJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_asr_route_json',
        )
        .asFunction();
    stemMixerProbeJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_stem_mixer_probe_json',
        )
        .asFunction();
    hdrPipelineProbeJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_hdr_pipeline_probe_json',
        )
        .asFunction();
    collabReviewBranchJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_collab_review_branch_json',
        )
        .asFunction();
    mcpTelemetryJson = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_mcp_telemetry_json',
        )
        .asFunction();
  }

  /// Complete ordered list of all 49 C-ABI symbols bound by this table.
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
  ];

  late final Pointer<Void> Function() engineNew;
  late final void Function(Pointer<Void>) engineFree;
  late final Pointer<Uint8> Function(Pointer<Void>, Pointer<Uint8>) executeJson;
  late final Pointer<Uint8> Function(Pointer<Void>) snapshotJson;
  late final Pointer<Uint8> Function() providersJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) redactText;
  late final void Function(Pointer<Uint8>) stringFree;
  late final Pointer<Uint8> Function(int) bytesAlloc;
  late final void Function(Pointer<Uint8>, int) bytesFree;

  late final Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)
      exportSampleMp4Json;
  late final Pointer<Uint8> Function(Pointer<Uint8>) probeMp4Json;
  late final int Function(int, int, int, Pointer<Uint8>, Pointer<Uint8>, int)
      renderFrameRgba;
  late final Pointer<Uint8> Function(Pointer<Uint8>, int)
      extractWaveformPeaksJson;

  late final Pointer<Uint8> Function(Pointer<Uint8>) exportJobStart;
  late final Pointer<Uint8> Function(int) exportJobPoll;
  late final Pointer<Uint8> Function(int) exportJobCancel;

  late final Pointer<Uint8> Function(Pointer<Uint8>) evalKeyframeCurveJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) validateCubeLutJson;
  late final Pointer<Uint8> Function() listGpuTransitionsJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) masterAudioPreviewJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) autoReframePreviewJson;

  late final Pointer<Uint8> Function(int, int, int, int) surfaceRegister;
  late final Pointer<Uint8> Function(int, int, int) surfaceResize;
  late final Pointer<Uint8> Function(int, Pointer<Uint8>, int, int)
      surfacePresentRgba;
  late final Pointer<Uint8> Function(int) surfaceRelease;

  late final Pointer<Uint8> Function(Pointer<Uint8>) enhanceVoicePreviewJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) analyzeRetentionJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) frameCacheProbeJson;

  late final Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)
      storageSaveProjectJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)
      storageLoadProjectJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) storageListProjectsJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)
      storageDeleteProjectJson;

  late final Pointer<Uint8> Function(
    Pointer<Uint8>,
    Pointer<Uint8>,
    Pointer<Uint8>,
  ) subtitlesExportJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>)
      subtitlesImportJson;

  late final Pointer<Uint8> Function(Pointer<Uint8>) denoiseMattingProbeJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>)
      depthBehindSubjectProbeJson;

  late final Pointer<Uint8> Function(Pointer<Uint8>) storageSetSettingJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) storageGetSettingJson;

  late final Pointer<Uint8> Function(Pointer<Uint8>) whisperPlanDecodeJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) dtwAlignJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) neuralVadJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) diarizeAhcJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) ttsVisemeJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) semanticEmojiJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) asrRouteJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) stemMixerProbeJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) hdrPipelineProbeJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) collabReviewBranchJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) mcpTelemetryJson;
}
