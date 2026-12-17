// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'capstudio_native_bridge.dart';

/// Typed Dart helpers for the 6 Milestone 15.6 on-device AI C-ABI exports
/// (`whisper_onnx`, `dtw_align`, `neural_vad`, `stt_diarization`,
/// `tts_g2p_lipsync`, and `semantic_emoji`).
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
}
