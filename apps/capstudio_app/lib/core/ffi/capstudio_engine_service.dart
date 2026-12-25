// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

import 'capstudio_ai_offline_ffi.dart';
import 'capstudio_engine_m19_mixin.dart';
import 'capstudio_engine_m20_mixin.dart';
import 'capstudio_engine_m21_mixin.dart';
import 'capstudio_engine_m22_mixin.dart';
import 'capstudio_engine_m23_mixin.dart';
import 'capstudio_engine_m24_mixin.dart';
import 'capstudio_engine_m25_mixin.dart';
import 'capstudio_engine_m26_mixin.dart';
import 'capstudio_engine_m27_mixin.dart';
import 'capstudio_engine_m28_mixin.dart';
import 'capstudio_engine_m29_mixin.dart';
import 'capstudio_engine_m30_mixin.dart';
import 'capstudio_engine_m31_mixin.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_engine_m18_mixin.dart';
export 'capstudio_engine_m19_mixin.dart';
export 'capstudio_engine_m20_mixin.dart';
export 'capstudio_engine_m21_mixin.dart';
export 'capstudio_engine_m22_mixin.dart';
export 'capstudio_engine_m23_mixin.dart';
export 'capstudio_engine_m24_mixin.dart';
export 'capstudio_engine_m25_mixin.dart';
export 'capstudio_engine_m26_mixin.dart';
export 'capstudio_engine_m27_mixin.dart';
export 'capstudio_engine_m28_mixin.dart';
export 'capstudio_engine_m29_mixin.dart';
export 'capstudio_engine_m30_mixin.dart';
export 'capstudio_engine_m31_mixin.dart';

/// High-level Flutter [ChangeNotifier] facade over [CapStudioNativeBridge]
/// exposing all 96 core + 5 M26.6 + 5 M27.6 + 5 M28.4 centralized C-ABI symbols.
class CapStudioEngineService extends ChangeNotifier
    with CapStudioEngineM19Mixin, CapStudioEngineM20Mixin, CapStudioEngineM21Mixin, CapStudioEngineM22Mixin, CapStudioEngineM23Mixin, CapStudioEngineM24Mixin, CapStudioEngineM25Mixin, CapStudioEngineM26Mixin, CapStudioEngineM27Mixin, CapStudioEngineM28Mixin,
        CapStudioEngineM29Mixin,
        CapStudioEngineM30Mixin,
        CapStudioEngineM31Mixin {
  CapStudioEngineService([this._bridge]);

  CapStudioNativeBridge? _bridge;
  CapStudioEngineSession? _activeSession;
  String? _lastError;
  int _providerCount = 0;
  String? _activeLutTitle;
  int? _activeSurfaceId;

  @override
  bool get isNativeLoaded => _bridge != null;
  String? get lastError => _lastError;
  CapStudioEngineSession? get activeSession => _activeSession;
  String? get activeLutTitle => _activeLutTitle;
  int? get activeSurfaceId => _activeSurfaceId;

  /// Diagnostic snapshot of the current native engine state.
  @override
  CapStudioEngineInfo get engineInfo => CapStudioEngineInfo(
        isNativeLoaded: isNativeLoaded,
        boundSymbolCount: _bridge?.boundSymbolCount ?? 0,
        totalExportedSymbols: CapStudioNativeBridge.boundSymbolNames.length,
        libraryPath: _bridge?.loadedLibraryPath,
        providerCount: _providerCount,
        lastError: _lastError,
      );

  /// Loads `capstudio_bridge` once if not already loaded. Returns `true` when
  /// the native library is ready.
  bool initialize({String? libraryPath}) {
    if (_bridge != null) {
      return true;
    }
    try {
      final CapStudioNativeBridge loaded = CapStudioNativeBridge.open(
        libraryPath: libraryPath,
      );
      _bridge = loaded;
      final Map<String, Object?> providers = loaded.listProviders();
      final List<Object?> items =
          (providers['providers'] as List<Object?>?) ?? const <Object?>[];
      _providerCount = items.length;
      _lastError = null;
      notifyListeners();
      return true;
    } catch (err) {
      _lastError = err.toString();
      notifyListeners();
      return false;
    }
  }

  /// Creates a fresh native timeline session (disposing any prior active one)
  /// and optionally seeds an initial video track.
  CapStudioEngineSession createProject({
    String? initialVideoTrackId,
    String initialVideoTrackName = 'Main Video',
  }) {
    final CapStudioNativeBridge bridge = _requireBridge();
    _activeSession?.dispose();
    final CapStudioEngineSession session = bridge.createSession();
    _activeSession = session;
    if (initialVideoTrackId != null && initialVideoTrackId.isNotEmpty) {
      session.executeCommand(<String, Object?>{
        'AddTrack': <String, Object?>{
          'id': initialVideoTrackId,
          'name': initialVideoTrackName,
          'kind': 'Video',
        },
      });
    }
    notifyListeners();
    return session;
  }

  /// Lists live AI/media providers registered in Rust.
  Map<String, Object?> listProviders() => _requireBridge().listProviders();

  /// Scrubs secrets and PII from [input] using Rust diagnostics redactors.
  String redactText(String input) => _requireBridge().redactText(input);

  /// Exports a sample AV1+Opus `.mp4` file via the headless Rust compositor.
  Future<SampleMp4ExportResult> exportSampleMp4(
    String outputPath, {
    Map<String, Object?> params = const <String, Object?>{},
  }) async {
    return _requireBridge().exportSampleMp4(outputPath, params: params);
  }

  /// Probes an `.mp4` file on disk and returns typed container metadata.
  Future<MediaProbeResult> probeMedia(String inputPath) async {
    return _requireBridge().probeMp4(inputPath);
  }

  /// Extracts multi-resolution audio waveform peaks (`min`, `max`, `rms`).
  Future<WaveformPeaksResult> extractWaveformPeaks(
    String inputPath, {
    int bucketCount = 64,
  }) async {
    return _requireBridge().extractWaveformPeaks(
      inputPath,
      bucketCount: bucketCount,
    );
  }

  /// Renders a live RGBA8 preview frame at [timestampMs].
  Future<RenderedRgbaFrame> renderPreviewFrameRgba({
    required int width,
    required int height,
    int timestampMs = 0,
    Map<String, Object?>? sceneSpec,
  }) async {
    return _requireBridge().renderFrameRgba(
      width: width,
      height: height,
      timestampMs: timestampMs,
      sceneSpec: sceneSpec,
    );
  }

  /// Starts an asynchronous background MP4 export job.
  Future<ExportJobStatus> startExportJob({
    required String outputPath,
    Map<String, Object?> params = const <String, Object?>{},
  }) async {
    final Map<String, Object?> request = <String, Object?>{
      ...params,
      'output_path': outputPath,
    };
    return _requireBridge().startExportJob(request);
  }

  /// Polls live status of an asynchronous export job.
  Future<ExportJobStatus> pollExportJob(int jobId) async {
    return _requireBridge().pollExportJob(jobId);
  }

  /// Requests cancellation of an in-flight background export job.
  Future<ExportJobStatus> cancelExportJob(int jobId) async {
    return _requireBridge().cancelExportJob(jobId);
  }

  /// Lists all built-in WGSL GPU transitions and their default uniforms.
  List<GpuTransitionDescriptor> listGpuTransitions() {
    return _requireBridge().listGpuTransitions();
  }

  /// Validates an Adobe `.cube` 3D LUT for live preview and tracks the active title.
  CubeLutValidationResult applyLutPreview(String cubeText) {
    final CubeLutValidationResult result =
        _requireBridge().validateCubeLut(cubeText);
    if (result.ok) {
      _activeLutTitle = result.title ?? 'Custom LUT (${result.gridSize}^3)';
      notifyListeners();
    }
    return result;
  }

  /// Evaluates keyframe Bézier/spring curves across rational timestamps.
  Map<String, Object?> evalKeyframeCurve(Map<String, Object?> spec) {
    return _requireBridge().evalKeyframeCurve(spec);
  }

  /// Computes EBU R128 loudness mastering + sidechain ducking preview metrics.
  Map<String, Object?> masterAudioPreview(Map<String, Object?> spec) {
    return _requireBridge().masterAudioPreview(spec);
  }

  /// Computes 1-Euro smoothed 9:16 auto-reframe crop rectangles.
  Map<String, Object?> autoReframePreview(Map<String, Object?> spec) {
    return _requireBridge().autoReframePreview(spec);
  }

  /// Runs offline broadcast voice enhancer + spectral Wiener denoiser on mono PCM.
  Map<String, Object?> enhanceVoicePreview(Map<String, Object?> spec) {
    return _requireBridge().enhanceVoicePreview(spec);
  }

  /// Runs the viral 3-second hook-score & retention pacing analyzer on timeline captions.
  Map<String, Object?> analyzeRetention(Map<String, Object?> spec) {
    return _requireBridge().analyzeRetention(spec);
  }

  /// Probes the 6-platform `<128 MiB` NV12/P010 4K60 scrubbing frame-cache ring.
  Map<String, Object?> probeFrameCache(Map<String, Object?> spec) {
    return _requireBridge().probeFrameCache(spec);
  }

  /// Probes the M14.3 ONNX speech denoiser & portrait matting registry + EMA smoother.
  Map<String, Object?> probeDenoiseMatting(Map<String, Object?> request) {
    return _requireBridge().probeDenoiseMatting(request);
  }

  /// Probes the M14.3 3-layer depth-behind-subject WGSL shader & CPU parity compositor.
  Map<String, Object?> probeDepthBehindSubject(Map<String, Object?> request) {
    return _requireBridge().probeDepthBehindSubject(request);
  }

  /// Probes the M16.2b MossFormer2 registry & LUFS-locked 3-stem audio mixer.
  Map<String, Object?> probeStemMixer(Map<String, Object?> request) {
    return _requireBridge().stemMixerProbe(request);
  }

  /// Probes the M16.3b 10-bit Rgba16Float -> P010 BT.2020 HDR render pipeline.
  Map<String, Object?> probeHdrPipeline(Map<String, Object?> request) {
    return _requireBridge().hdrPipelineProbe(request);
  }

  /// Atomically upserts a project record into the SQLite WAL database at [dbPath].
  StorageSaveProjectResult saveStorageProject({
    required String dbPath,
    required Map<String, Object?> project,
  }) {
    return _requireBridge().saveStorageProject(
      dbPath: dbPath,
      project: project,
    );
  }

  /// Loads a project record by [projectId] from the SQLite WAL database at [dbPath].
  StorageLoadProjectResult loadStorageProject({
    required String dbPath,
    required String projectId,
  }) {
    return _requireBridge().loadStorageProject(
      dbPath: dbPath,
      projectId: projectId,
    );
  }

  /// Lists all project summaries from the SQLite WAL database at [dbPath].
  StorageListProjectsResult listStorageProjects(String dbPath) {
    return _requireBridge().listStorageProjects(dbPath);
  }

  /// Atomically deletes a project by [projectId] from the SQLite WAL database at [dbPath].
  StorageDeleteProjectResult deleteStorageProject({
    required String dbPath,
    required String projectId,
  }) {
    return _requireBridge().deleteStorageProject(
      dbPath: dbPath,
      projectId: projectId,
    );
  }

  /// Persists a validated JSON setting in SQLite WAL `app_settings`.
  StorageSetSettingResult setSetting({
    required String dbPath,
    required String key,
    required String valueJson,
    int? updatedAtMs,
  }) {
    return _requireBridge().setSetting(
      dbPath: dbPath,
      key: key,
      valueJson: valueJson,
      updatedAtMs: updatedAtMs,
    );
  }

  /// Reads a single setting when [key] is set, or all persisted settings when omitted.
  StorageGetSettingResult getSetting({
    required String dbPath,
    String? key,
  }) {
    return _requireBridge().getSetting(dbPath: dbPath, key: key);
  }

  /// Exports timed words or cues into `.srt`, `.vtt`, or `.ass` format.
  SubtitleExportResult exportSubtitles({
    required Object payload,
    required String format,
    String? outputPath,
  }) {
    return _requireBridge().exportSubtitles(
      payload: payload,
      format: format,
      outputPath: outputPath,
    );
  }

  /// Parses raw `.srt`, `.vtt`, or `.ass` subtitle text into structured cues.
  SubtitleImportResult importSubtitles({
    required String subtitleText,
    required String format,
  }) {
    return _requireBridge().importSubtitles(
      subtitleText: subtitleText,
      format: format,
    );
  }

  /// Registers a Flutter external GPU texture surface handle.
  SurfaceLifecycleStatus registerSurface({
    required int flutterTextureId,
    required int width,
    required int height,
    SurfacePixelFormat pixelFormat = SurfacePixelFormat.rgba8UnormSrgb,
  }) {
    final SurfaceLifecycleStatus status = _requireBridge().registerSurface(
      flutterTextureId: flutterTextureId,
      width: width,
      height: height,
      pixelFormat: pixelFormat,
    );
    if (status.ok) {
      _activeSurfaceId = status.surfaceId;
      notifyListeners();
    }
    return status;
  }

  /// Resizes an active GPU texture surface.
  SurfaceLifecycleStatus resizeSurface({
    required int surfaceId,
    required int width,
    required int height,
  }) {
    return _requireBridge().resizeSurface(
      surfaceId: surfaceId,
      width: width,
      height: height,
    );
  }

  /// Presents an RGBA8 frame buffer onto an active GPU texture surface.
  SurfaceLifecycleStatus presentSurfaceRgba({
    required int surfaceId,
    required Uint8List rgbaBytes,
    int timestampMs = 0,
  }) {
    return _requireBridge().presentSurfaceRgba(
      surfaceId: surfaceId,
      rgbaBytes: rgbaBytes,
      timestampMs: timestampMs,
    );
  }

  /// Releases an external GPU texture surface and reclaims its staging buffer.
  SurfaceLifecycleStatus releaseSurface(int surfaceId) {
    final SurfaceLifecycleStatus status =
        _requireBridge().releaseSurface(surfaceId);
    if (status.ok && _activeSurfaceId == surfaceId) {
      _activeSurfaceId = null;
      notifyListeners();
    }
    return status;
  }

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

  CapStudioNativeBridge _requireBridge() {
    final CapStudioNativeBridge? bridge = _bridge;
    if (bridge == null) {
      throw StateError('CapStudioEngineService is not initialized; call initialize() first.');
    }
    return bridge;
  }

  @override
  void dispose() {
    _activeSession?.dispose();
    _activeSession = null;
    super.dispose();
  }
}
