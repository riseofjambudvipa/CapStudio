// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models.dart';
import 'capstudio_ffi_types.dart';

export 'capstudio_ffi_models.dart';
export 'capstudio_ffi_types.dart';

/// Native C-ABI bridge to all 49 exported symbols in `capstudio-bridge`.
///
/// Uses pure `dart:ffi` with zero third-party FFI packages, supporting Linux,
/// macOS, Windows, Android, and iOS via `DynamicLibrary`. Every returned
/// `*mut c_char` is freed with `capstudio_string_free` and every allocated
/// buffer is released with `capstudio_bytes_free`.
class CapStudioNativeBridge {
  CapStudioNativeBridge._(DynamicLibrary lib, this.loadedLibraryPath)
      : _bindings = CapStudioFfiBindings(lib) {
    _marshaler = CapStudioFfiMarshaler(_bindings);
  }

  /// Complete ordered list of all 49 C-ABI symbols bound by this bridge.
  static const List<String> boundSymbolNames = CapStudioFfiBindings.symbolNames;

  static const int _maxSurfaceWidth = 7680;
  static const int _maxSurfaceHeight = 4320;

  final CapStudioFfiBindings _bindings;
  late final CapStudioFfiMarshaler _marshaler;
  final String? loadedLibraryPath;

  /// Number of C-ABI symbols bound by this bridge instance.
  int get boundSymbolCount => boundSymbolNames.length;

  /// Opens the native `capstudio_bridge` dynamic library from [libraryPath] or
  /// discovers it from `CAPSTUDIO_BRIDGE_LIB` / standard platform library names.
  factory CapStudioNativeBridge.open({String? libraryPath}) {
    final List<String> candidates = <String>[
      if (libraryPath != null && libraryPath.isNotEmpty) libraryPath,
      if ((Platform.environment['CAPSTUDIO_BRIDGE_LIB'] ?? '').isNotEmpty)
        Platform.environment['CAPSTUDIO_BRIDGE_LIB']!,
      ..._defaultPlatformCandidates(),
    ];

    Object? lastError;
    for (final String path in candidates) {
      try {
        return CapStudioNativeBridge._(DynamicLibrary.open(path), path);
      } catch (err) {
        lastError = err;
      }
    }
    if (Platform.isIOS || Platform.isMacOS) {
      try {
        return CapStudioNativeBridge._(DynamicLibrary.process(), 'process');
      } catch (err) {
        lastError = err;
      }
    }
    throw StateError(
      'Unable to load capstudio_bridge native library from $candidates: $lastError',
    );
  }

  static List<String> _defaultPlatformCandidates() {
    final String cargoTarget = Platform.environment['CARGO_TARGET_DIR'] ?? '';
    final String libName = Platform.isWindows
        ? 'capstudio_bridge.dll'
        : Platform.isMacOS
            ? 'libcapstudio_bridge.dylib'
            : 'libcapstudio_bridge.so';

    return <String>[
      if (cargoTarget.isNotEmpty) '$cargoTarget/release/$libName',
      if (cargoTarget.isNotEmpty) '$cargoTarget/debug/$libName',
      libName,
    ];
  }

  /// Creates a new live Rust engine session. Call [CapStudioEngineSession.dispose]
  /// when finished to release native memory.
  CapStudioEngineSession createSession() {
    final Pointer<Void> handle = _bindings.engineNew();
    if (handle == nullptr) {
      throw StateError('capstudio_engine_new returned null handle');
    }
    return CapStudioEngineSession.fromHandle(_bindings, _marshaler, handle);
  }

  /// Returns live provider descriptors from Rust `ProviderRegistry::with_defaults()`.
  Map<String, Object?> listProviders() =>
      _marshaler.decodeRustJson(_bindings.providersJson());

  /// Redacts API keys, Bearer tokens, emails, and user paths via Rust diagnostics.
  String redactText(String input) {
    return _marshaler.withCString(input, (Pointer<Uint8> ptr) {
      final Pointer<Uint8> out = _bindings.redactText(ptr);
      if (out == nullptr) {
        throw StateError('capstudio_redact_text returned null');
      }
      return _marshaler.takeRustString(out);
    });
  }

  /// Renders and muxes a sample AV1+Opus `.mp4` file on disk.
  SampleMp4ExportResult exportSampleMp4(
    String outputPath, {
    Map<String, Object?> params = const <String, Object?>{},
  }) {
    final Map<String, Object?> json = _marshaler.withCString(
      outputPath,
      (pathPtr) => _marshaler.withCString(
        jsonEncode(params),
        (paramsPtr) => _marshaler.decodeRustJson(
          _bindings.exportSampleMp4Json(pathPtr, paramsPtr),
        ),
      ),
    );
    return SampleMp4ExportResult.fromJson(json);
  }

  /// Probes an `.mp4` container on disk and returns structured track/box metadata.
  MediaProbeResult probeMp4(String inputPath) {
    final Map<String, Object?> json = _marshaler.withCString(
      inputPath,
      (pathPtr) => _marshaler.decodeRustJson(_bindings.probeMp4Json(pathPtr)),
    );
    return MediaProbeResult.fromJson(json);
  }

  /// Renders a live RGBA8 preview frame at [timestampMs] into a newly copied [Uint8List].
  RenderedRgbaFrame renderFrameRgba({
    required int width,
    required int height,
    int timestampMs = 0,
    Map<String, Object?>? sceneSpec,
  }) {
    final bool dimsValid = width > 0 &&
        height > 0 &&
        width <= _maxSurfaceWidth &&
        height <= _maxSurfaceHeight;
    final int allocBytes = dimsValid ? width * height * 4 : 4;
    final Pointer<Uint8> outBuf = _bindings.bytesAlloc(allocBytes);
    if (outBuf == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $allocBytes bytes');
    }
    try {
      final int status = sceneSpec == null
          ? _bindings.renderFrameRgba(
              width,
              height,
              timestampMs,
              nullptr,
              outBuf,
              allocBytes,
            )
          : _marshaler.withCString(
              jsonEncode(sceneSpec),
              (scenePtr) => _bindings.renderFrameRgba(
                width,
                height,
                timestampMs,
                scenePtr,
                outBuf,
                allocBytes,
              ),
            );
      final Uint8List pixels = status > 0
          ? Uint8List.fromList(outBuf.asTypedList(status))
          : Uint8List(0);
      return RenderedRgbaFrame(
        width: width,
        height: height,
        timestampMs: timestampMs,
        bytes: pixels,
        statusCode: status,
      );
    } finally {
      _bindings.bytesFree(outBuf, allocBytes);
    }
  }

  /// Extracts multi-resolution audio waveform peaks (`min`, `max`, `rms`).
  WaveformPeaksResult extractWaveformPeaks(
    String inputPath, {
    int bucketCount = 64,
  }) {
    final Map<String, Object?> json = _marshaler.withCString(
      inputPath,
      (pathPtr) => _marshaler.decodeRustJson(
        _bindings.extractWaveformPeaksJson(pathPtr, bucketCount),
      ),
    );
    return WaveformPeaksResult.fromJson(json);
  }

  /// Starts an asynchronous background MP4 export job.
  ExportJobStatus startExportJob(Map<String, Object?> request) =>
      ExportJobStatus.fromJson(_callJsonSpec(request, _bindings.exportJobStart));

  /// Polls an asynchronous export job by [jobId].
  ExportJobStatus pollExportJob(int jobId) => ExportJobStatus.fromJson(
        _marshaler.decodeRustJson(_bindings.exportJobPoll(jobId)),
      );

  /// Requests cancellation of an asynchronous export job by [jobId].
  ExportJobStatus cancelExportJob(int jobId) => ExportJobStatus.fromJson(
        _marshaler.decodeRustJson(_bindings.exportJobCancel(jobId)),
      );

  /// Evaluates a Bézier or analytical spring keyframe track across rational timestamps.
  Map<String, Object?> evalKeyframeCurve(Map<String, Object?> spec) =>
      _callJsonSpec(spec, _bindings.evalKeyframeCurveJson);

  /// Validates an Adobe `.cube` 1.0 3D LUT string and reports its VRAM footprint.
  CubeLutValidationResult validateCubeLut(String cubeText) {
    final Map<String, Object?> json = _marshaler.withCString(
      cubeText,
      (cubePtr) =>
          _marshaler.decodeRustJson(_bindings.validateCubeLutJson(cubePtr)),
    );
    return CubeLutValidationResult.fromJson(json);
  }

  /// Lists all built-in linear-light WGSL GPU transitions and default uniforms.
  List<GpuTransitionDescriptor> listGpuTransitions() {
    final Map<String, Object?> json =
        _marshaler.decodeRustJson(_bindings.listGpuTransitionsJson());
    final List<Object?> items =
        (json['transitions'] as List<Object?>?) ?? const <Object?>[];
    return items
        .whereType<Map<String, Object?>>()
        .map(GpuTransitionDescriptor.fromJson)
        .toList(growable: false);
  }

  /// Computes EBU R128 loudness mastering + sidechain ducking preview metrics.
  Map<String, Object?> masterAudioPreview(Map<String, Object?> spec) =>
      _callJsonSpec(spec, _bindings.masterAudioPreviewJson);

  /// Computes 1-Euro smoothed 9:16 auto-reframe crop rectangles across frames.
  Map<String, Object?> autoReframePreview(Map<String, Object?> spec) =>
      _callJsonSpec(spec, _bindings.autoReframePreviewJson);

  /// Runs the offline broadcast voice enhancer + spectral Wiener denoiser on mono PCM.
  Map<String, Object?> enhanceVoicePreview(Map<String, Object?> spec) =>
      _callJsonSpec(spec, _bindings.enhanceVoicePreviewJson);

  /// Runs the viral 3-second hook-score & retention pacing analyzer on timeline words/events.
  Map<String, Object?> analyzeRetention(Map<String, Object?> spec) =>
      _callJsonSpec(spec, _bindings.analyzeRetentionJson);

  /// Probes the 6-platform `<128 MiB` dual-tier NV12/P010 4K60 scrubbing frame-cache ring.
  Map<String, Object?> probeFrameCache(Map<String, Object?> spec) =>
      _callJsonSpec(spec, _bindings.frameCacheProbeJson);

  /// Probes the M14.3 ONNX speech denoiser & portrait matting registry + EMA smoother.
  Map<String, Object?> probeDenoiseMatting(Map<String, Object?> request) =>
      _callJsonSpec(request, _bindings.denoiseMattingProbeJson);

  /// Probes the M14.3 3-layer depth-behind-subject WGSL shader & CPU parity compositor.
  Map<String, Object?> probeDepthBehindSubject(Map<String, Object?> request) =>
      _callJsonSpec(request, _bindings.depthBehindSubjectProbeJson);

  /// Atomically upserts a project record into the SQLite WAL database at [dbPath].
  StorageSaveProjectResult saveStorageProject({
    required String dbPath,
    required Map<String, Object?> project,
  }) {
    final Map<String, Object?> json = _marshaler.withCString(
      dbPath,
      (dbPtr) => _marshaler.withCString(
        jsonEncode(project),
        (projPtr) => _marshaler.decodeRustJson(
          _bindings.storageSaveProjectJson(dbPtr, projPtr),
        ),
      ),
    );
    return StorageSaveProjectResult.fromJson(json);
  }

  /// Loads a project record by [projectId] from the SQLite WAL database at [dbPath].
  StorageLoadProjectResult loadStorageProject({
    required String dbPath,
    required String projectId,
  }) {
    final Map<String, Object?> json = _marshaler.withCString(
      dbPath,
      (dbPtr) => _marshaler.withCString(
        projectId,
        (idPtr) => _marshaler.decodeRustJson(
          _bindings.storageLoadProjectJson(dbPtr, idPtr),
        ),
      ),
    );
    return StorageLoadProjectResult.fromJson(json);
  }

  /// Lists all project summaries from the SQLite WAL database at [dbPath].
  StorageListProjectsResult listStorageProjects(String dbPath) {
    final Map<String, Object?> json = _marshaler.withCString(
      dbPath,
      (dbPtr) => _marshaler.decodeRustJson(
        _bindings.storageListProjectsJson(dbPtr),
      ),
    );
    return StorageListProjectsResult.fromJson(json);
  }

  /// Atomically deletes a project by [projectId] from the SQLite WAL database at [dbPath].
  StorageDeleteProjectResult deleteStorageProject({
    required String dbPath,
    required String projectId,
  }) {
    final Map<String, Object?> json = _marshaler.withCString(
      dbPath,
      (dbPtr) => _marshaler.withCString(
        projectId,
        (idPtr) => _marshaler.decodeRustJson(
          _bindings.storageDeleteProjectJson(dbPtr, idPtr),
        ),
      ),
    );
    return StorageDeleteProjectResult.fromJson(json);
  }

  /// Persists a validated JSON setting in SQLite WAL `app_settings`.
  StorageSetSettingResult setSetting({
    required String dbPath,
    required String key,
    required String valueJson,
    int? updatedAtMs,
  }) {
    final Map<String, Object?> req = <String, Object?>{
      'db_path': dbPath,
      'key': key,
      'value_json': valueJson,
      'updated_at_ms': ?updatedAtMs,
    };
    return StorageSetSettingResult.fromJson(
      _callJsonSpec(req, _bindings.storageSetSettingJson),
    );
  }

  /// Reads a single setting when [key] is set, or all persisted settings when omitted.
  StorageGetSettingResult getSetting({
    required String dbPath,
    String? key,
  }) {
    final Map<String, Object?> req = <String, Object?>{
      'db_path': dbPath,
      'key': ?key,
    };
    return StorageGetSettingResult.fromJson(
      _callJsonSpec(req, _bindings.storageGetSettingJson),
    );
  }

  /// Exports timed words or cues into `.srt`, `.vtt`, or `.ass` format.
  SubtitleExportResult exportSubtitles({
    required Object payload,
    required String format,
    String? outputPath,
  }) {
    final String rawPayload = payload is String ? payload : jsonEncode(payload);
    final Map<String, Object?> json = _marshaler.withCString(
      rawPayload,
      (wordsPtr) => _marshaler.withCString(
        format,
        (fmtPtr) => outputPath == null
            ? _marshaler.decodeRustJson(
                _bindings.subtitlesExportJson(wordsPtr, fmtPtr, nullptr),
              )
            : _marshaler.withCString(
                outputPath,
                (outPtr) => _marshaler.decodeRustJson(
                  _bindings.subtitlesExportJson(wordsPtr, fmtPtr, outPtr),
                ),
              ),
      ),
    );
    return SubtitleExportResult.fromJson(json);
  }

  /// Parses raw `.srt`, `.vtt`, or `.ass` subtitle text into structured cues.
  SubtitleImportResult importSubtitles({
    required String subtitleText,
    required String format,
  }) {
    final Map<String, Object?> json = _marshaler.withCString(
      subtitleText,
      (textPtr) => _marshaler.withCString(
        format,
        (fmtPtr) => _marshaler.decodeRustJson(
          _bindings.subtitlesImportJson(textPtr, fmtPtr),
        ),
      ),
    );
    return SubtitleImportResult.fromJson(json);
  }

  /// Registers a Flutter external GPU texture surface handle.
  SurfaceLifecycleStatus registerSurface({
    required int flutterTextureId,
    required int width,
    required int height,
    SurfacePixelFormat pixelFormat = SurfacePixelFormat.rgba8UnormSrgb,
  }) {
    final Map<String, Object?> json = _marshaler.decodeRustJson(
      _bindings.surfaceRegister(
        flutterTextureId,
        width,
        height,
        pixelFormat.ffiCode,
      ),
    );
    return SurfaceLifecycleStatus.fromJson(json);
  }

  /// Resizes an active external GPU texture surface by [surfaceId].
  SurfaceLifecycleStatus resizeSurface({
    required int surfaceId,
    required int width,
    required int height,
  }) {
    final Map<String, Object?> json = _marshaler.decodeRustJson(
      _bindings.surfaceResize(surfaceId, width, height),
    );
    return SurfaceLifecycleStatus.fromJson(json);
  }

  /// Presents an RGBA8 pixel buffer onto an active external GPU texture surface.
  SurfaceLifecycleStatus presentSurfaceRgba({
    required int surfaceId,
    required Uint8List rgbaBytes,
    int timestampMs = 0,
  }) {
    if (rgbaBytes.isEmpty) {
      return SurfaceLifecycleStatus.fromJson(
        _marshaler.decodeRustJson(
          _bindings.surfacePresentRgba(surfaceId, nullptr, 0, timestampMs),
        ),
      );
    }
    final int len = rgbaBytes.length;
    final Pointer<Uint8> ptr = _bindings.bytesAlloc(len);
    if (ptr == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $len bytes');
    }
    try {
      ptr.asTypedList(len).setAll(0, rgbaBytes);
      return SurfaceLifecycleStatus.fromJson(
        _marshaler.decodeRustJson(
          _bindings.surfacePresentRgba(surfaceId, ptr, len, timestampMs),
        ),
      );
    } finally {
      _bindings.bytesFree(ptr, len);
    }
  }

  /// Releases an external GPU texture surface and reclaims its staging buffer.
  SurfaceLifecycleStatus releaseSurface(int surfaceId) =>
      SurfaceLifecycleStatus.fromJson(
        _marshaler.decodeRustJson(_bindings.surfaceRelease(surfaceId)),
      );

  /// Dispatches one of the 6 M15.6 on-device AI C-ABI JSON functions.
  Map<String, Object?> callAiOfflineSymbol(String op, Map<String, Object?> spec) {
    final Pointer<Uint8> Function(Pointer<Uint8>) fn = switch (op) {
      'whisper_plan_decode' => _bindings.whisperPlanDecodeJson,
      'dtw_align' => _bindings.dtwAlignJson,
      'neural_vad' => _bindings.neuralVadJson,
      'diarize_ahc' => _bindings.diarizeAhcJson,
      'tts_viseme' => _bindings.ttsVisemeJson,
      'semantic_emoji' => _bindings.semanticEmojiJson,
      'asr_route' => _bindings.asrRouteJson,
      'stem_mixer_probe' => _bindings.stemMixerProbeJson,
      'hdr_pipeline_probe' => _bindings.hdrPipelineProbeJson,
      'collab_review_branch' => _bindings.collabReviewBranchJson,
      'mcp_telemetry' => _bindings.mcpTelemetryJson,
      _ => throw ArgumentError.value(op, 'op', 'Unknown AI offline FFI op'),
    };
    return _callJsonSpec(spec, fn);
  }

  Map<String, Object?> _callJsonSpec(Map<String, Object?> spec, Pointer<Uint8> Function(Pointer<Uint8>) fn) =>
      _marshaler.withCString(jsonEncode(spec), (ptr) => _marshaler.decodeRustJson(fn(ptr)));
}
