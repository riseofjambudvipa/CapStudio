// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'capstudio_native_bridge.dart';

/// Typed Dart helpers for offline AI, vision, and audio C-ABI JSON exports.
extension CapStudioAiOfflineBridge on CapStudioNativeBridge {
  /// Plans Whisper tier/threads and decodes Whisper timestamp tokens into cues.
  Map<String, Object?> whisperPlanDecode(Map<String, Object?> request) =>
      callAiOfflineSymbol('whisper_plan_decode', request);

  /// Runs pure-Rust Whisper cross-attention DTW word alignment.
  Map<String, Object?> dtwAlign(Map<String, Object?> request) =>
      callAiOfflineSymbol('dtw_align', request);

  /// Runs `earshot` neural VAD speech segmentation and silence cut-list.
  Map<String, Object?> neuralVad(Map<String, Object?> request) =>
      callAiOfflineSymbol('neural_vad', request);

  /// Runs L2-normalized cosine AHC speaker diarization.
  Map<String, Object?> diarizeAhc(Map<String, Object?> request) =>
      callAiOfflineSymbol('diarize_ahc', request);

  /// Runs permissive English/Hinglish G2P + 60fps Preston-Blair viseme generation.
  Map<String, Object?> ttsViseme(Map<String, Object?> request) =>
      callAiOfflineSymbol('tts_viseme', request);

  /// Runs 3-tier Hinglish + semantic cosine emoji matching with Zero-GPL audit.
  Map<String, Object?> semanticEmoji(Map<String, Object?> request) =>
      callAiOfflineSymbol('semantic_emoji', request);

  /// Routes streaming Indic/multilingual ASR and normalizes code-switched tokens.
  Map<String, Object?> asrRoute(Map<String, Object?> request) =>
      callAiOfflineSymbol('asr_route', request);

  /// Probes MossFormer2/DeepFilterNet3/GTCRN registry and runs LUFS-locked 3-stem mixing.
  Map<String, Object?> stemMixerProbe(Map<String, Object?> request) =>
      callAiOfflineSymbol('stem_mixer_probe', request);

  /// Probes the M16.3b 10-bit Rgba16Float -> P010 BT.2020 HDR render pipeline.
  Map<String, Object?> hdrPipelineProbe(Map<String, Object?> request) =>
      callAiOfflineSymbol('hdr_pipeline_probe', request);

  /// Executes Loro 1.0 live review branch CRDT comment & binary delta operations.
  Map<String, Object?> collabReviewBranch(Map<String, Object?> request) =>
      callAiOfflineSymbol('collab_review_branch', request);

  /// Probes stateless MCP 2026-07-28 server/discover, ETag tools/list, and tasks telemetry.
  Map<String, Object?> mcpTelemetry(Map<String, Object?> request) =>
      callAiOfflineSymbol('mcp_telemetry', request);

  /// Computes broadcast video scopes (waveform, RGB parade, histogram, vectorscope, gamut).
  Map<String, Object?> computeVideoScopes(Map<String, Object?> request) =>
      callAiOfflineSymbol('compute_video_scopes', request);

  /// Detects spectral-flux onsets, BPM beat grid, and optional beat-synced montage cuts.
  Map<String, Object?> detectBeats(Map<String, Object?> request) =>
      callAiOfflineSymbol('detect_beats', request);

  /// Plans contiguous multi-camera auto-director cuts from speaker activity segments.
  Map<String, Object?> multicamAutodirect(Map<String, Object?> request) =>
      callAiOfflineSymbol('multicam_autodirect', request);

  /// Runs Chroma Key + despill + light-wrap preview and WGSL validation.
  Map<String, Object?> chromaKeyPreview(Map<String, Object?> request) =>
      callAiOfflineSymbol('chroma_key_preview', request);

  /// Runs Oklab continuity color match with I-line skin-tone protection.
  Map<String, Object?> colorMatchOklab(Map<String, Object?> request) =>
      callAiOfflineSymbol('color_match_oklab', request);
}
