// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

import 'capstudio_native_bridge.dart';

/// High-level Flutter [ChangeNotifier] facade over [CapStudioNativeBridge].
///
/// Loads the native `capstudio-bridge` library once, tracks [isNativeLoaded],
/// manages the active [CapStudioEngineSession], and exposes ergonomic methods
/// for Flutter UI controllers.
class CapStudioEngineService extends ChangeNotifier {
  CapStudioEngineService([this._bridge]);

  CapStudioNativeBridge? _bridge;
  CapStudioEngineSession? _activeSession;
  String? _lastError;
  int _providerCount = 0;
  String? _activeLutTitle;
  int? _activeSurfaceId;

  bool get isNativeLoaded => _bridge != null;
  String? get lastError => _lastError;
  CapStudioEngineSession? get activeSession => _activeSession;
  String? get activeLutTitle => _activeLutTitle;
  int? get activeSurfaceId => _activeSurfaceId;

  /// Diagnostic snapshot of the current native engine state.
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

  CapStudioNativeBridge _requireBridge() {
    final CapStudioNativeBridge? bridge = _bridge;
    if (bridge == null) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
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
