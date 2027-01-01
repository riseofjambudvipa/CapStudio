// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models.dart';
import 'capstudio_ffi_types.dart';

export 'capstudio_ffi_m18_models.dart';
export 'capstudio_ffi_models.dart';
export 'capstudio_ffi_types.dart';

/// Native C-ABI bridge to all 76 exported symbols in `capstudio-bridge`.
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

  /// Complete ordered list of all 76 C-ABI symbols bound by this bridge.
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

    final String exeDir = File(Platform.resolvedExecutable).parent.path;
    return <String>[
      if (cargoTarget.isNotEmpty) '$cargoTarget/release/$libName',
      if (cargoTarget.isNotEmpty) '$cargoTarget/debug/$libName',
      if (Platform.isMacOS) '$exeDir/../Frameworks/$libName',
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
  String redactText(String input) => _marshaler.withCString(input, (ptr) {
        final Pointer<Uint8> out = _bindings.redactText(ptr);
        if (out == nullptr) {
          throw StateError('capstudio_redact_text returned null');
        }
        return _marshaler.takeRustString(out);
      });

  /// Renders and muxes a sample AV1+Opus `.mp4` file on disk.
  SampleMp4ExportResult exportSampleMp4(
    String outputPath, {
    Map<String, Object?> params = const <String, Object?>{},
  }) =>
      SampleMp4ExportResult.fromJson(
        _callStr2(outputPath, jsonEncode(params), _bindings.exportSampleMp4Json),
      );

  /// Probes an `.mp4` container on disk and returns structured track/box metadata.
  MediaProbeResult probeMp4(String inputPath) =>
      MediaProbeResult.fromJson(_callStr1(inputPath, _bindings.probeMp4Json));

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
    if (!dimsValid) {
      throw ArgumentError(
        'Invalid renderFrameRgba dimensions ${width}x$height '
        '(allowed 1..$_maxSurfaceWidth x 1..$_maxSurfaceHeight)',
      );
    }
    final int allocBytes = width * height * 4;
    final Pointer<Uint8> outBuf = _bindings.bytesAlloc(allocBytes);
    if (outBuf == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $allocBytes bytes');
    }
    try {
      final int status = sceneSpec == null
          ? _bindings.renderFrameRgba(
              width, height, timestampMs, nullptr, outBuf, allocBytes)
          : _marshaler.withCString(
              jsonEncode(sceneSpec),
              (scenePtr) => _bindings.renderFrameRgba(
                width, height, timestampMs, scenePtr, outBuf, allocBytes),
            );
      if (status > allocBytes) {
        throw StateError('renderFrameRgba returned $status bytes exceeding buffer ($allocBytes)');
      }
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
  }) =>
      WaveformPeaksResult.fromJson(
        _marshaler.withCString(
          inputPath,
          (pathPtr) => _marshaler.decodeRustJson(
            _bindings.extractWaveformPeaksJson(pathPtr, bucketCount),
          ),
        ),
      );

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
  CubeLutValidationResult validateCubeLut(String cubeText) =>
      CubeLutValidationResult.fromJson(
        _callStr1(cubeText, _bindings.validateCubeLutJson),
      );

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
  }) =>
      StorageSaveProjectResult.fromJson(
        _callStr2(dbPath, jsonEncode(project), _bindings.storageSaveProjectJson),
      );

  /// Loads a project record by [projectId] from the SQLite WAL database at [dbPath].
  StorageLoadProjectResult loadStorageProject({
    required String dbPath,
    required String projectId,
  }) =>
      StorageLoadProjectResult.fromJson(
        _callStr2(dbPath, projectId, _bindings.storageLoadProjectJson),
      );

  /// Lists all project summaries from the SQLite WAL database at [dbPath].
  StorageListProjectsResult listStorageProjects(String dbPath) =>
      StorageListProjectsResult.fromJson(
        _callStr1(dbPath, _bindings.storageListProjectsJson),
      );

  /// Atomically deletes a project by [projectId] from the SQLite WAL database at [dbPath].
  StorageDeleteProjectResult deleteStorageProject({
    required String dbPath,
    required String projectId,
  }) =>
      StorageDeleteProjectResult.fromJson(
        _callStr2(dbPath, projectId, _bindings.storageDeleteProjectJson),
      );

  /// Persists a validated JSON setting in SQLite WAL `app_settings`.
  StorageSetSettingResult setSetting({
    required String dbPath,
    required String key,
    required String valueJson,
    int? updatedAtMs,
  }) =>
      StorageSetSettingResult.fromJson(_callJsonSpec(<String, Object?>{
        'db_path': dbPath,
        'key': key,
        'value_json': valueJson,
        'updated_at_ms': ?updatedAtMs,
      }, _bindings.storageSetSettingJson));

  /// Reads a single setting when [key] is set, or all persisted settings when omitted.
  StorageGetSettingResult getSetting({required String dbPath, String? key}) =>
      StorageGetSettingResult.fromJson(_callJsonSpec(<String, Object?>{
        'db_path': dbPath,
        'key': ?key,
      }, _bindings.storageGetSettingJson));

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
                _bindings.subtitlesExportJson(wordsPtr, fmtPtr, nullptr))
            : _marshaler.withCString(
                outputPath,
                (outPtr) => _marshaler.decodeRustJson(
                  _bindings.subtitlesExportJson(wordsPtr, fmtPtr, outPtr)),
              ),
      ),
    );
    return SubtitleExportResult.fromJson(json);
  }

  /// Parses raw `.srt`, `.vtt`, or `.ass` subtitle text into structured cues.
  SubtitleImportResult importSubtitles({
    required String subtitleText,
    required String format,
  }) =>
      SubtitleImportResult.fromJson(
        _callStr2(subtitleText, format, _bindings.subtitlesImportJson),
      );

  /// Registers a Flutter external GPU texture surface handle.
  SurfaceLifecycleStatus registerSurface({
    required int flutterTextureId,
    required int width,
    required int height,
    SurfacePixelFormat pixelFormat = SurfacePixelFormat.rgba8UnormSrgb,
  }) =>
      SurfaceLifecycleStatus.fromJson(_marshaler.decodeRustJson(
        _bindings.surfaceRegister(
          flutterTextureId, width, height, pixelFormat.ffiCode),
      ));

  /// Resizes an active external GPU texture surface by [surfaceId].
  SurfaceLifecycleStatus resizeSurface({
    required int surfaceId,
    required int width,
    required int height,
  }) =>
      SurfaceLifecycleStatus.fromJson(_marshaler.decodeRustJson(
        _bindings.surfaceResize(surfaceId, width, height),
      ));

  /// Presents an RGBA8 pixel buffer onto an active external GPU texture surface.
  SurfaceLifecycleStatus presentSurfaceRgba({
    required int surfaceId,
    required Uint8List rgbaBytes,
    int timestampMs = 0,
  }) {
    if (rgbaBytes.isEmpty) {
      return SurfaceLifecycleStatus.fromJson(_marshaler.decodeRustJson(
        _bindings.surfacePresentRgba(surfaceId, nullptr, 0, timestampMs),
      ));
    }
    final int len = rgbaBytes.length;
    final Pointer<Uint8> ptr = _bindings.bytesAlloc(len);
    if (ptr == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $len bytes');
    }
    try {
      ptr.asTypedList(len).setAll(0, rgbaBytes);
      return SurfaceLifecycleStatus.fromJson(_marshaler.decodeRustJson(
        _bindings.surfacePresentRgba(surfaceId, ptr, len, timestampMs),
      ));
    } finally {
      _bindings.bytesFree(ptr, len);
    }
  }

  /// Releases an external GPU texture surface and reclaims its staging buffer.
  SurfaceLifecycleStatus releaseSurface(int surfaceId) =>
      SurfaceLifecycleStatus.fromJson(
        _marshaler.decodeRustJson(_bindings.surfaceRelease(surfaceId)),
      );

  /// Dispatches one of the M15.6 / M16 / M17 JSON C-ABI functions.
  Map<String, Object?> callAiOfflineSymbol(
    String op,
    Map<String, Object?> spec,
  ) {
    final CapStudioJsonFn fn = switch (op) {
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
      'compute_video_scopes' => _bindings.computeVideoScopesJson,
      'detect_beats' => _bindings.detectBeatsJson,
      'multicam_autodirect' => _bindings.multicamAutodirectJson,
      'chroma_key_preview' => _bindings.chromaKeyPreviewJson,
      'color_match_oklab' => _bindings.colorMatchOklabJson,
      'time_remap_plan' => _bindings.timeRemapPlanJson,
      'hsl_power_window' => _bindings.hslPowerWindowJson,
      'audio_eq_deesser' => _bindings.audioEqDeEsserJson,
      'motion_track_2d' => _bindings.motionTrack2dJson,
      'vfx_stabilize_track' => _bindings.vfxStabilizeTrackJson,
      'c2pa_sign_verify' => _bindings.c2paSignVerifyJson,
      'interchange_conform' => _bindings.interchangeConformJson,
      'wasm_execute_dry_run' => _bindings.wasmExecuteDryRunJson,
      _ => throw ArgumentError.value(op, 'op', 'Unknown FFI JSON op'),
    };
    return _callJsonSpec(spec, fn);
  }

  Map<String, Object?> _callStr1(String a, CapStudioJsonFn fn) =>
      _marshaler.withCString(a, (p) => _marshaler.decodeRustJson(fn(p)));

  Map<String, Object?> _callStr2(String a, String b, CapStudioJson2Fn fn) =>
      _marshaler.withCString(
        a,
        (pa) => _marshaler.withCString(
          b,
          (pb) => _marshaler.decodeRustJson(fn(pa, pb)),
        ),
      );

  Map<String, Object?> _callJsonSpec(
    Map<String, Object?> spec,
    CapStudioJsonFn fn,
  ) =>
      _callStr1(jsonEncode(spec), fn);
}
