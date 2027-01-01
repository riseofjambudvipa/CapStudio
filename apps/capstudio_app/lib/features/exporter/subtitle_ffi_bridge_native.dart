// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_models.dart';

/// Result of exporting timed words/cues to `.srt`, `.vtt`, or `.ass` via Rust FFI.
class SubtitleDiskExportResult {
  const SubtitleDiskExportResult({
    required this.ok,
    this.format = '',
    this.cueCount = 0,
    this.content = '',
    this.bytesWritten = 0,
    this.outputPath,
    this.error,
  });

  factory SubtitleDiskExportResult.fromEnvelope(Map<String, Object?> json) {
    final bool ok = json['ok'] == true;
    final Map<String, Object?> data =
        (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};
    return SubtitleDiskExportResult(
      ok: ok,
      format: (data['format'] as String?) ?? '',
      cueCount: _asInt(data['cue_count']),
      content: (data['content'] as String?) ?? '',
      bytesWritten: _asInt(data['bytes_written']),
      outputPath: data['output_path'] as String?,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String format;
  final int cueCount;
  final String content;
  final int bytesWritten;
  final String? outputPath;
  final String? error;
}

/// Result of importing/parsing `.srt`, `.vtt`, or `.ass` text via Rust FFI.
class SubtitleImportResult {
  const SubtitleImportResult({
    required this.ok,
    this.format = '',
    this.cueCount = 0,
    this.cues = const <Map<String, Object?>>[],
    this.error,
  });

  factory SubtitleImportResult.fromEnvelope(Map<String, Object?> json) {
    final bool ok = json['ok'] == true;
    final Map<String, Object?> data =
        (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};
    final List<Object?> rawCues =
        (data['cues'] as List<Object?>?) ?? const <Object?>[];
    return SubtitleImportResult(
      ok: ok,
      format: (data['format'] as String?) ?? '',
      cueCount: _asInt(data['cue_count']),
      cues: rawCues.whereType<Map<String, Object?>>().toList(growable: false),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String format;
  final int cueCount;
  final List<Map<String, Object?>> cues;
  final String? error;
}

typedef _ExportSubtitlesNative = Pointer<Uint8> Function(
  Pointer<Uint8>,
  Pointer<Uint8>,
  Pointer<Uint8>,
);
typedef _ExportSubtitlesDart = Pointer<Uint8> Function(
  Pointer<Uint8>,
  Pointer<Uint8>,
  Pointer<Uint8>,
);
typedef _ImportSubtitlesNative = Pointer<Uint8> Function(
  Pointer<Uint8>,
  Pointer<Uint8>,
);
typedef _ImportSubtitlesDart = Pointer<Uint8> Function(
  Pointer<Uint8>,
  Pointer<Uint8>,
);

/// Pure `dart:ffi` bridge to `capstudio_subtitles_export_json` and
/// `capstudio_subtitles_import_json` in `libcapstudio_bridge.so`.
///
/// Reuses the same library search paths as `CapStudioNativeBridge` and frees
/// every returned `*mut c_char` via `capstudio_string_free`.
class SubtitleFfiBridge {
  SubtitleFfiBridge._(DynamicLibrary lib, this.loadedLibraryPath) {
    _exportSubtitlesJson = lib
        .lookup<NativeFunction<_ExportSubtitlesNative>>(
          'capstudio_subtitles_export_json',
        )
        .asFunction();
    _importSubtitlesJson = lib
        .lookup<NativeFunction<_ImportSubtitlesNative>>(
          'capstudio_subtitles_import_json',
        )
        .asFunction();
    _stringFree = lib
        .lookup<NativeFunction<Void Function(Pointer<Uint8>)>>(
          'capstudio_string_free',
        )
        .asFunction();
    _bytesAlloc = lib
        .lookup<NativeFunction<Pointer<Uint8> Function(IntPtr)>>(
          'capstudio_bytes_alloc',
        )
        .asFunction();
    _bytesFree = lib
        .lookup<NativeFunction<Void Function(Pointer<Uint8>, IntPtr)>>(
          'capstudio_bytes_free',
        )
        .asFunction();
  }

  /// Opens `capstudio_bridge` using the same search precedence as `CapStudioNativeBridge`.
  factory SubtitleFfiBridge.open({String? libraryPath}) {
    final List<String> candidates = <String>[
      if (libraryPath != null && libraryPath.isNotEmpty) libraryPath,
      if ((Platform.environment['CAPSTUDIO_BRIDGE_LIB'] ?? '').isNotEmpty)
        Platform.environment['CAPSTUDIO_BRIDGE_LIB']!,
      ..._defaultPlatformCandidates(),
    ];

    Object? lastError;
    for (final String path in candidates) {
      try {
        return SubtitleFfiBridge._(DynamicLibrary.open(path), path);
      } catch (err) {
        lastError = err;
      }
    }
    if (Platform.isIOS || Platform.isMacOS) {
      try {
        return SubtitleFfiBridge._(DynamicLibrary.process(), 'process');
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

  final String? loadedLibraryPath;

  late final _ExportSubtitlesDart _exportSubtitlesJson;
  late final _ImportSubtitlesDart _importSubtitlesJson;
  late final void Function(Pointer<Uint8>) _stringFree;
  late final Pointer<Uint8> Function(int) _bytesAlloc;
  late final void Function(Pointer<Uint8>, int) _bytesFree;

  /// Exports timed words or cues into `.srt`, `.vtt`, or `.ass` format and
  /// writes atomically to [outputPath] when non-null and non-empty.
  SubtitleDiskExportResult exportSubtitles({
    required Object wordsOrPayload,
    required String format,
    String? outputPath,
  }) {
    final String encodedPayload =
        wordsOrPayload is String ? wordsOrPayload : jsonEncode(wordsOrPayload);
    final Map<String, Object?> envelope = _withCString(
      encodedPayload,
      (Pointer<Uint8> wordsPtr) => _withCString(
        format,
        (Pointer<Uint8> fmtPtr) {
          if (outputPath == null) {
            return _decodeRustJson(
              _exportSubtitlesJson(wordsPtr, fmtPtr, nullptr),
            );
          }
          return _withCString(
            outputPath,
            (Pointer<Uint8> pathPtr) => _decodeRustJson(
              _exportSubtitlesJson(wordsPtr, fmtPtr, pathPtr),
            ),
          );
        },
      ),
    );
    return SubtitleDiskExportResult.fromEnvelope(envelope);
  }

  /// Parses raw `.srt`, `.vtt`, or `.ass` subtitle text into structured cues.
  SubtitleImportResult importSubtitles({
    required String subtitleText,
    required String format,
  }) {
    final Map<String, Object?> envelope = _withCString(
      subtitleText,
      (Pointer<Uint8> textPtr) => _withCString(
        format,
        (Pointer<Uint8> fmtPtr) => _decodeRustJson(
          _importSubtitlesJson(textPtr, fmtPtr),
        ),
      ),
    );
    return SubtitleImportResult.fromEnvelope(envelope);
  }

  Map<String, Object?> _decodeRustJson(Pointer<Uint8> ptr) =>
      jsonDecode(_takeRustString(ptr)) as Map<String, Object?>;

  static const int _maxNativeCStringBytes = 64 * 1024 * 1024;

  T _withCString<T>(String value, T Function(Pointer<Uint8>) action) {
    if (value.codeUnits.contains(0)) {
      throw ArgumentError('FFI string must not contain interior NUL bytes');
    }
    final Uint8List encoded = utf8.encode(value);
    final int len = encoded.length + 1;
    final Pointer<Uint8> ptr = _bytesAlloc(len);
    if (ptr == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $len bytes');
    }
    try {
      final Uint8List view = ptr.asTypedList(len);
      view.setAll(0, encoded);
      view[encoded.length] = 0;
      return action(ptr);
    } finally {
      _bytesFree(ptr, len);
    }
  }

  String _takeRustString(Pointer<Uint8> ptr) {
    if (ptr == nullptr) {
      throw StateError('Rust FFI returned null string pointer');
    }
    try {
      int length = 0;
      while (length < _maxNativeCStringBytes && ptr[length] != 0) {
        length++;
      }
      if (length >= _maxNativeCStringBytes) {
        throw StateError('Rust FFI string exceeded 64 MiB safety cap');
      }
      final Uint8List bytes = Uint8List.fromList(ptr.asTypedList(length));
      return utf8.decode(bytes);
    } finally {
      _stringFree(ptr);
    }
  }
}

/// Polls an active Rust async MP4 export job until terminal state or timeout.
Future<ExportJobStatus> pollRealMp4ExportJob({
  required CapStudioEngineService service,
  required ExportJobStatus started,
  required Duration pollInterval,
  required Duration timeout,
  required void Function(ExportJobStatus status) onUpdate,
  bool Function()? isCancelled,
}) async {
  final DateTime deadline = DateTime.now().add(timeout);
  ExportJobStatus latest = started;
  while (!latest.state.isTerminal) {
    if (isCancelled != null && isCancelled()) {
      await service.cancelExportJob(started.jobId);
      return ExportJobStatus(ok: false, jobId: started.jobId, state: ExportJobState.cancelled, error: 'Export cancelled');
    }
    if (DateTime.now().isAfter(deadline)) {
      await service.cancelExportJob(started.jobId);
      return ExportJobStatus(
        ok: false,
        jobId: started.jobId,
        state: ExportJobState.failed,
        error: 'Export timed out after ${timeout.inSeconds}s',
      );
    }
    await Future<void>.delayed(pollInterval);
    latest = await service.pollExportJob(started.jobId);
    onUpdate(latest);
  }
  return latest;
}

/// Builds a default subtitle export JSON payload for [projectName].
Map<String, Object?> buildSubtitleExportPayload({
  required String projectName,
  List<Map<String, Object?>>? words,
  int? maxWordsPerCue,
  int? maxGapMs,
  String? speaker,
}) {
  return <String, Object?>{
    'words': words ??
        <Map<String, Object?>>[
          <String, Object?>{'text': projectName, 'start_ms': 0, 'end_ms': 1200},
          <String, Object?>{'text': 'ready', 'start_ms': 1250, 'end_ms': 1700},
          <String, Object?>{'text': 'for', 'start_ms': 1720, 'end_ms': 2000},
          <String, Object?>{'text': 'export.', 'start_ms': 2020, 'end_ms': 2500},
        ],
    'max_words_per_cue': ?maxWordsPerCue,
    'max_gap_ms': ?maxGapMs,
    'speaker': ?speaker,
  };
}

int _asInt(Object? value) => value is num ? value.toInt() : 0;
