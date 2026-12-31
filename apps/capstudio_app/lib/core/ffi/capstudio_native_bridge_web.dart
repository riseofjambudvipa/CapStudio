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
  static final RegExp _webSecretPattern = RegExp(
    r'(?:-----BEGIN\s+[A-Z0-9 ]+-----[\s\S]*?-----END\s+[A-Z0-9 ]+-----|-----BEGIN\s+[A-Z0-9 ]+-----[\s\S]*|(?:Bearer|Basic|Token)\s+[A-Za-z0-9._~+/=-]{3,}|(?:[?&](?:api_key|access_token|token|secret|password)=)[^\s&#]+|["\x27]?(?:api[_-]?key|access[_-]?token|token|secret|password)["\x27]?\s*[=:]\s*(?:"(?:\\.|[^"\\])*"|\x27(?:\\.|[^\x27\\])*\x27|[^\s,;}"\x27]+)|(?:sk-or-|sk-|ghp_|github_pat_|AIza|ya29\.|eyJ|gsk_|xox[bp]-|AKIA|ASIA|glpat-|hf_)[A-Za-z0-9._~+/=-]*|"(?:file://(?:localhost)?/?)?(?:[A-Za-z]:[/\\]Users[/\\]|/(?:home|Users)/)[^"\r\n]+"|\x27(?:file://(?:localhost)?/?)?(?:[A-Za-z]:[/\\]Users[/\\]|/(?:home|Users)/)[^\x27\r\n]+\x27|(?:file://(?:localhost)?/?)?(?:[A-Za-z]:[/\\]Users[/\\]|/(?:home|Users)/)[^\s,;:"\x27)]+|[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,})',
    caseSensitive: false,
  );

  static String redactWebText(String input) => input.replaceAllMapped(
    _webSecretPattern,
    (Match m) {
      final hit = m.group(0) ?? '';
      final lower = hit.toLowerCase();
      if (lower.startsWith('bearer ')) return 'Bearer [REDACTED]';
      if (lower.startsWith('basic ')) return 'Basic [REDACTED]';
      if (lower.startsWith('token ')) return 'Token [REDACTED]';
      return '[REDACTED]';
    },
  );

  String redactText(String input) => redactWebText(input);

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
