// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

import 'capstudio_ai_offline_ffi.dart';
import 'capstudio_engine_web_mixins_a.dart';
import 'capstudio_engine_web_mixins_b.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_engine_m18_mixin.dart';
export 'capstudio_engine_web_mixins_a.dart';
export 'capstudio_engine_web_mixins_b.dart';

/// Pure-Dart Web fallback for [CapStudioEngineService].
///
/// Native Rust C-ABI `dart:ffi` is unavailable in browser builds; [initialize]
/// returns `false` cleanly so the UI operates in Web/OPFS preview mode.
class CapStudioEngineService extends ChangeNotifier
    with CapStudioEngineWebMixinsA, CapStudioEngineWebMixinsB {
  CapStudioEngineService([this._bridge]);

  CapStudioNativeBridge? _bridge;
  CapStudioEngineSession? _activeSession;
  String? _lastError;
  String? _activeLutTitle;
  int? _activeSurfaceId;

  bool get isNativeLoaded => _bridge != null;
  String? get lastError => _lastError;
  CapStudioEngineSession? get activeSession => _activeSession;
  String? get activeLutTitle => _activeLutTitle;
  int? get activeSurfaceId => _activeSurfaceId;

  CapStudioEngineInfo get engineInfo => CapStudioEngineInfo(
        isNativeLoaded: isNativeLoaded,
        boundSymbolCount: 0,
        totalExportedSymbols: 0,
        libraryPath: _bridge?.loadedLibraryPath,
        providerCount: 0,
        lastError: _lastError,
      );

  bool initialize({String? libraryPath}) {
    if (_bridge != null) return true;
    _lastError = 'Native Rust FFI bridge is unavailable on Web (OPFS mode active).';
    notifyListeners();
    return false;
  }

  CapStudioEngineSession createProject({
    String? initialVideoTrackId,
    String initialVideoTrackName = 'Main Video',
  }) => _requireBridge().createSession();

  String redactText(String input) => _requireBridge().redactText(input);

  Future<SampleMp4ExportResult> exportSampleMp4(
    String outputPath, {
    Map<String, Object?> params = const <String, Object?>{},
  }) async => _requireBridge().exportSampleMp4(outputPath, params: params);

  Future<MediaProbeResult> probeMedia(String inputPath) async =>
      _requireBridge().probeMp4(inputPath);

  Future<WaveformPeaksResult> extractWaveformPeaks(
    String inputPath, {
    int bucketCount = 64,
  }) async => _requireBridge().extractWaveformPeaks(inputPath, bucketCount: bucketCount);

  Future<RenderedRgbaFrame> renderPreviewFrameRgba({
    required int width,
    required int height,
    int timestampMs = 0,
    Map<String, Object?>? sceneSpec,
  }) async => _requireBridge().renderFrameRgba(
        width: width,
        height: height,
        timestampMs: timestampMs,
        sceneSpec: sceneSpec,
      );

  Future<ExportJobStatus> startExportJob({
    required String outputPath,
    Map<String, Object?> params = const <String, Object?>{},
  }) async => _requireBridge().startExportJob(<String, Object?>{...params, 'output_path': outputPath});

  Future<ExportJobStatus> pollExportJob(int jobId) async =>
      _requireBridge().pollExportJob(jobId);

  Future<ExportJobStatus> cancelExportJob(int jobId) async =>
      _requireBridge().cancelExportJob(jobId);

  List<GpuTransitionDescriptor> listGpuTransitions() =>
      _bridge?.listGpuTransitions() ?? const <GpuTransitionDescriptor>[];

  CubeLutValidationResult applyLutPreview(String cubeText) =>
      _requireBridge().validateCubeLut(cubeText);

  Map<String, Object?> evalKeyframeCurve(Map<String, Object?> spec) =>
      _requireBridge().evalKeyframeCurve(spec);
  Map<String, Object?> masterAudioPreview(Map<String, Object?> spec) =>
      _requireBridge().masterAudioPreview(spec);
  Map<String, Object?> autoReframePreview(Map<String, Object?> spec) =>
      _requireBridge().autoReframePreview(spec);
  Map<String, Object?> enhanceVoicePreview(Map<String, Object?> spec) =>
      _requireBridge().enhanceVoicePreview(spec);
  Map<String, Object?> analyzeRetention(Map<String, Object?> spec) =>
      _requireBridge().analyzeRetention(spec);
  Map<String, Object?> probeFrameCache(Map<String, Object?> spec) =>
      _requireBridge().probeFrameCache(spec);
  Map<String, Object?> probeDenoiseMatting(Map<String, Object?> request) =>
      _requireBridge().probeDenoiseMatting(request);
  Map<String, Object?> probeDepthBehindSubject(Map<String, Object?> request) =>
      _requireBridge().probeDepthBehindSubject(request);
  Map<String, Object?> probeStemMixer(Map<String, Object?> request) =>
      _requireBridge().stemMixerProbe(request);
  Map<String, Object?> probeHdrPipeline(Map<String, Object?> request) =>
      _requireBridge().hdrPipelineProbe(request);

  StorageSaveProjectResult saveStorageProject({
    required String dbPath,
    required Map<String, Object?> project,
  }) => _requireBridge().saveStorageProject(dbPath: dbPath, project: project);

  StorageLoadProjectResult loadStorageProject({
    required String dbPath,
    required String projectId,
  }) => _requireBridge().loadStorageProject(dbPath: dbPath, projectId: projectId);

  StorageListProjectsResult listStorageProjects(String dbPath) =>
      _requireBridge().listStorageProjects(dbPath);

  StorageDeleteProjectResult deleteStorageProject({
    required String dbPath,
    required String projectId,
  }) => _requireBridge().deleteStorageProject(dbPath: dbPath, projectId: projectId);

  StorageSetSettingResult setSetting({
    required String dbPath,
    required String key,
    required String valueJson,
    int? updatedAtMs,
  }) => _requireBridge().setSetting(dbPath: dbPath, key: key, valueJson: valueJson, updatedAtMs: updatedAtMs);

  StorageGetSettingResult getSetting({required String dbPath, String? key}) =>
      _requireBridge().getSetting(dbPath: dbPath, key: key);

  SubtitleExportResult exportSubtitles({
    required Object payload,
    required String format,
    String? outputPath,
  }) => _requireBridge().exportSubtitles(payload: payload, format: format, outputPath: outputPath);

  SubtitleImportResult importSubtitles({
    required String subtitleText,
    required String format,
  }) => _requireBridge().importSubtitles(subtitleText: subtitleText, format: format);

  SurfaceLifecycleStatus registerSurface({
    required int flutterTextureId,
    required int width,
    required int height,
    SurfacePixelFormat pixelFormat = SurfacePixelFormat.rgba8UnormSrgb,
  }) => _requireBridge().registerSurface(
        flutterTextureId: flutterTextureId,
        width: width,
        height: height,
        pixelFormat: pixelFormat,
      );

  SurfaceLifecycleStatus resizeSurface({
    required int surfaceId,
    required int width,
    required int height,
  }) => _requireBridge().resizeSurface(surfaceId: surfaceId, width: width, height: height);

  SurfaceLifecycleStatus presentSurfaceRgba({
    required int surfaceId,
    required Uint8List rgbaBytes,
    int timestampMs = 0,
  }) => _requireBridge().presentSurfaceRgba(surfaceId: surfaceId, rgbaBytes: rgbaBytes, timestampMs: timestampMs);

  SurfaceLifecycleStatus releaseSurface(int surfaceId) =>
      _requireBridge().releaseSurface(surfaceId);

  // AI Offline Ops (matching _CapStudioEngineAiOpsMixin)
  Map<String, Object?> whisperPlanDecode(Map<String, Object?> req) => _requireBridge().whisperPlanDecode(req);
  Map<String, Object?> dtwAlign(Map<String, Object?> req) => _requireBridge().dtwAlign(req);
  Map<String, Object?> neuralVad(Map<String, Object?> req) => _requireBridge().neuralVad(req);
  Map<String, Object?> diarizeAhc(Map<String, Object?> req) => _requireBridge().diarizeAhc(req);
  Map<String, Object?> ttsViseme(Map<String, Object?> req) => _requireBridge().ttsViseme(req);
  Map<String, Object?> semanticEmoji(Map<String, Object?> req) => _requireBridge().semanticEmoji(req);
  Map<String, Object?> asrRoute(Map<String, Object?> req) => _requireBridge().asrRoute(req);
  Map<String, Object?> collabReviewBranch(Map<String, Object?> req) => _requireBridge().collabReviewBranch(req);
  Map<String, Object?> mcpTelemetry(Map<String, Object?> req) => _requireBridge().mcpTelemetry(req);
  Map<String, Object?> computeVideoScopes(Map<String, Object?> req) => _requireBridge().computeVideoScopes(req);
  Map<String, Object?> detectBeats(Map<String, Object?> req) => _requireBridge().detectBeats(req);
  Map<String, Object?> multicamAutodirect(Map<String, Object?> req) => _requireBridge().multicamAutodirect(req);
  Map<String, Object?> chromaKeyPreview(Map<String, Object?> req) => _requireBridge().chromaKeyPreview(req);
  Map<String, Object?> colorMatchOklab(Map<String, Object?> req) => _requireBridge().colorMatchOklab(req);
  Map<String, Object?> dispatchM18Json(String op, Map<String, Object?> req) => _requireBridge().callAiOfflineSymbol(op, req);

  CapStudioNativeBridge _requireBridge() {
    final CapStudioNativeBridge? bridge = _bridge;
    if (bridge == null) {
      throw UnsupportedError('CapStudioEngineService native FFI is unavailable on Web.');
    }
    return bridge;
  }

  @override
  void dispose() {
    _activeSession?.dispose();
    _activeSession = null;
    _bridge = null;
    super.dispose();
  }
}
