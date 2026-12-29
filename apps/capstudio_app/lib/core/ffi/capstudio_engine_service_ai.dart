// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'capstudio_engine_service_native.dart';

mixin _CapStudioEngineAiOpsMixin {
  CapStudioNativeBridge _requireBridge();

  /// Plans Whisper tier/threads and decodes timestamp tokens via Rust FFI.
  Map<String, Object?> whisperPlanDecode(Map<String, Object?> req) =>
      _requireBridge().whisperPlanDecode(req);

  /// Runs Whisper cross-attention DTW word alignment via Rust FFI.
  Map<String, Object?> dtwAlign(Map<String, Object?> req) =>
      _requireBridge().dtwAlign(req);

  /// Runs neural VAD speech/silence detection via Rust FFI.
  Map<String, Object?> neuralVad(Map<String, Object?> req) =>
      _requireBridge().neuralVad(req);

  /// Runs cosine AHC speaker diarization via Rust FFI.
  Map<String, Object?> diarizeAhc(Map<String, Object?> req) =>
      _requireBridge().diarizeAhc(req);

  /// Runs permissive G2P + 60fps viseme generation via Rust FFI.
  Map<String, Object?> ttsViseme(Map<String, Object?> req) =>
      _requireBridge().ttsViseme(req);

  /// Runs 3-tier Hinglish + semantic cosine emoji matching via Rust FFI.
  Map<String, Object?> semanticEmoji(Map<String, Object?> req) =>
      _requireBridge().semanticEmoji(req);

  /// Routes streaming Indic ASR and normalizes Hinglish tokens via Rust FFI.
  Map<String, Object?> asrRoute(Map<String, Object?> req) =>
      _requireBridge().asrRoute(req);

  /// Executes Loro 1.0 live review branch CRDT operations via Rust FFI.
  Map<String, Object?> collabReviewBranch(Map<String, Object?> req) =>
      _requireBridge().collabReviewBranch(req);

  /// Probes stateless MCP 2026-07-28 server/discover & tasks telemetry via Rust FFI.
  Map<String, Object?> mcpTelemetry(Map<String, Object?> req) =>
      _requireBridge().mcpTelemetry(req);

  /// Computes broadcast video scopes (waveform, RGB parade, histogram, vectorscope).
  Map<String, Object?> computeVideoScopes(Map<String, Object?> req) =>
      _requireBridge().computeVideoScopes(req);

  /// Detects spectral-flux onsets, BPM beat grid, and optional beat-synced cuts.
  Map<String, Object?> detectBeats(Map<String, Object?> req) =>
      _requireBridge().detectBeats(req);

  /// Plans contiguous multi-camera auto-director cuts from speaker activity segments.
  Map<String, Object?> multicamAutodirect(Map<String, Object?> req) =>
      _requireBridge().multicamAutodirect(req);

  /// Runs Chroma Key + despill + light-wrap preview and WGSL validation via Rust FFI.
  Map<String, Object?> chromaKeyPreview(Map<String, Object?> req) =>
      _requireBridge().chromaKeyPreview(req);

  /// Runs Oklab continuity color match with I-line skin-tone protection via Rust FFI.
  Map<String, Object?> colorMatchOklab(Map<String, Object?> req) =>
      _requireBridge().colorMatchOklab(req);

  /// Dispatches one of the Milestone 18.5 C-ABI JSON ops via Rust FFI.
  Map<String, Object?> dispatchM18Json(String op, Map<String, Object?> req) =>
      _requireBridge().callAiOfflineSymbol(op, req);

}
