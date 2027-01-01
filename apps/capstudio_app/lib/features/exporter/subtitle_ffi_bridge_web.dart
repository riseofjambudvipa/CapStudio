// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_models.dart';

/// Result of exporting timed words/cues to `.srt`, `.vtt`, or `.ass`.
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

/// Result of importing/parsing `.srt`, `.vtt`, or `.ass` text.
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

/// Web fallback stub when native `dart:ffi` subtitle bridge is unavailable.
class SubtitleFfiBridge {
  factory SubtitleFfiBridge.open({String? libraryPath}) {
    throw UnsupportedError('Native SubtitleFfiBridge is unavailable on Web.');
  }

  String get loadedLibraryPath => '';

  SubtitleDiskExportResult exportSubtitles({
    required Object wordsOrPayload,
    required String format,
    String? outputPath,
  }) {
    return SubtitleDiskExportResult(
      ok: false,
      format: format,
      error: 'Native subtitle export bridge is unavailable on Web.',
    );
  }

  SubtitleImportResult importSubtitles({
    required String subtitleText,
    required String format,
  }) {
    return SubtitleImportResult(
      ok: false,
      format: format,
      error: 'Native subtitle import bridge is unavailable on Web.',
    );
  }
}

/// Polls an active export job until terminal state or timeout.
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
