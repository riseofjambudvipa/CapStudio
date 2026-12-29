// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:typed_data';

import 'capstudio_ffi_models.dart';
import 'capstudio_ffi_storage_models.dart';

export 'capstudio_ffi_m18_models.dart';
export 'capstudio_ffi_models.dart';
export 'capstudio_ffi_storage_models.dart';

/// Pure-Dart Web placeholder session when native FFI engine is unavailable.
class CapStudioEngineSession {
  CapStudioEngineSession._();

  bool _disposed = false;
  bool get isDisposed => _disposed;

  Map<String, Object?> executeCommand(Map<String, Object?> command) =>
      throw UnsupportedError('Native CapStudioEngineSession is unavailable on Web.');

  Map<String, Object?> snapshot() =>
      throw UnsupportedError('Native CapStudioEngineSession is unavailable on Web.');

  void dispose() {
    _disposed = true;
  }
}

/// Web fallback stub for [CapStudioNativeBridge] (`dart:ffi` is unavailable on Web).
class CapStudioNativeBridge {
  static const List<String> boundSymbolNames = <String>[];

  String? get loadedLibraryPath => null;
  int get boundSymbolCount => 0;

  factory CapStudioNativeBridge.open({String? libraryPath}) {
    throw UnsupportedError('Native capstudio_bridge library is unavailable on Web.');
  }

  Never _webUnsupported(String op) =>
      throw UnsupportedError('Native FFI operation "$op" is unavailable on Web.');

  CapStudioEngineSession createSession() => _webUnsupported('createSession');
  Map<String, Object?> listProviders() => _webUnsupported('listProviders');
  String redactText(String input) => input;

  SampleMp4ExportResult exportSampleMp4(
    String outputPath, {
    Map<String, Object?> params = const <String, Object?>{},
  }) => _webUnsupported('exportSampleMp4');

  MediaProbeResult probeMp4(String inputPath) => _webUnsupported('probeMp4');

  RenderedRgbaFrame renderFrameRgba({
    required int width,
    required int height,
    int timestampMs = 0,
    Map<String, Object?>? sceneSpec,
  }) => _webUnsupported('renderFrameRgba');

  WaveformPeaksResult extractWaveformPeaks(
    String inputPath, {
    int bucketCount = 64,
  }) => _webUnsupported('extractWaveformPeaks');

  ExportJobStatus startExportJob(Map<String, Object?> request) =>
      _webUnsupported('startExportJob');
  ExportJobStatus pollExportJob(int jobId) => _webUnsupported('pollExportJob');
  ExportJobStatus cancelExportJob(int jobId) => _webUnsupported('cancelExportJob');
  Map<String, Object?> evalKeyframeCurve(Map<String, Object?> spec) =>
      _webUnsupported('evalKeyframeCurve');
  CubeLutValidationResult validateCubeLut(String cubeText) =>
      _webUnsupported('validateCubeLut');
  List<GpuTransitionDescriptor> listGpuTransitions() =>
      const <GpuTransitionDescriptor>[];
  Map<String, Object?> masterAudioPreview(Map<String, Object?> spec) =>
      _webUnsupported('masterAudioPreview');
  Map<String, Object?> autoReframePreview(Map<String, Object?> spec) =>
      _webUnsupported('autoReframePreview');
  Map<String, Object?> enhanceVoicePreview(Map<String, Object?> spec) =>
      _webUnsupported('enhanceVoicePreview');
  Map<String, Object?> analyzeRetention(Map<String, Object?> spec) =>
      _webUnsupported('analyzeRetention');
  Map<String, Object?> probeFrameCache(Map<String, Object?> spec) =>
      _webUnsupported('probeFrameCache');
  Map<String, Object?> probeDenoiseMatting(Map<String, Object?> request) =>
      _webUnsupported('probeDenoiseMatting');
  Map<String, Object?> probeDepthBehindSubject(Map<String, Object?> request) =>
      _webUnsupported('probeDepthBehindSubject');

  StorageSaveProjectResult saveStorageProject({
    required String dbPath,
    required Map<String, Object?> project,
  }) => _webUnsupported('saveStorageProject');

  StorageLoadProjectResult loadStorageProject({
    required String dbPath,
    required String projectId,
  }) => _webUnsupported('loadStorageProject');

  StorageListProjectsResult listStorageProjects(String dbPath) =>
      _webUnsupported('listStorageProjects');

  StorageDeleteProjectResult deleteStorageProject({
    required String dbPath,
    required String projectId,
  }) => _webUnsupported('deleteStorageProject');

  StorageSetSettingResult setSetting({
    required String dbPath,
    required String key,
    required String valueJson,
    int? updatedAtMs,
  }) => _webUnsupported('setSetting');

  StorageGetSettingResult getSetting({required String dbPath, String? key}) =>
      _webUnsupported('getSetting');

  SubtitleExportResult exportSubtitles({
    required Object payload,
    required String format,
    String? outputPath,
  }) => _webUnsupported('exportSubtitles');

  SubtitleImportResult importSubtitles({
    required String subtitleText,
    required String format,
  }) => _webUnsupported('importSubtitles');

  SurfaceLifecycleStatus registerSurface({
    required int flutterTextureId,
    required int width,
    required int height,
    SurfacePixelFormat pixelFormat = SurfacePixelFormat.rgba8UnormSrgb,
  }) => _webUnsupported('registerSurface');

  SurfaceLifecycleStatus resizeSurface({
    required int surfaceId,
    required int width,
    required int height,
  }) => _webUnsupported('resizeSurface');

  SurfaceLifecycleStatus presentSurfaceRgba({
    required int surfaceId,
    required Uint8List rgbaBytes,
    int timestampMs = 0,
  }) => _webUnsupported('presentSurfaceRgba');

  SurfaceLifecycleStatus releaseSurface(int surfaceId) =>
      _webUnsupported('releaseSurface');

  Map<String, Object?> callAiOfflineSymbol(
    String op,
    Map<String, Object?> spec,
  ) => _webUnsupported(op);
}
