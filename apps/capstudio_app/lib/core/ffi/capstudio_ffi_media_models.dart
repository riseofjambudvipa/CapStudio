// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:typed_data';

/// Lifecycle state of an async background export job.
enum ExportJobState {
  queued('queued'),
  running('running'),
  completed('completed'),
  cancelled('cancelled'),
  failed('failed'),
  unknown('unknown');

  const ExportJobState(this.wireName);

  final String wireName;

  bool get isTerminal =>
      this == ExportJobState.completed ||
      this == ExportJobState.cancelled ||
      this == ExportJobState.failed;

  static ExportJobState fromWireName(String? value) {
    for (final ExportJobState state in values) {
      if (state.wireName == value) {
        return state;
      }
    }
    return ExportJobState.unknown;
  }
}

/// Single audio waveform amplitude bucket (`min`, `max`, `rms`).
class WaveformPeakBucket {
  const WaveformPeakBucket({
    required this.min,
    required this.max,
    required this.rms,
  });

  factory WaveformPeakBucket.fromJson(Map<String, Object?> json) {
    return WaveformPeakBucket(
      min: _asMediaDouble(json['min']),
      max: _asMediaDouble(json['max']),
      rms: _asMediaDouble(json['rms']),
    );
  }

  final double min;
  final double max;
  final double rms;
}

/// Multi-resolution waveform pyramid level.
class WaveformResolutionLevel {
  const WaveformResolutionLevel({
    required this.bucketCount,
    required this.peaks,
  });

  factory WaveformResolutionLevel.fromJson(Map<String, Object?> json) {
    final List<Object?> rawPeaks =
        (json['peaks'] as List<Object?>?) ?? const <Object?>[];
    return WaveformResolutionLevel(
      bucketCount: _asMediaInt(json['bucket_count']),
      peaks: rawPeaks
          .whereType<Map<String, Object?>>()
          .map(WaveformPeakBucket.fromJson)
          .toList(growable: false),
    );
  }

  final int bucketCount;
  final List<WaveformPeakBucket> peaks;
}

/// Result of `capstudio_extract_waveform_peaks_json`.
class WaveformPeaksResult {
  const WaveformPeaksResult({
    required this.ok,
    this.path = '',
    this.sampleRate = 0,
    this.channels = 0,
    this.frameCount = 0,
    this.durationMs = 0,
    this.bucketCount = 0,
    this.peaks = const <WaveformPeakBucket>[],
    this.levels = const <WaveformResolutionLevel>[],
    this.error,
  });

  factory WaveformPeaksResult.fromJson(Map<String, Object?> json) {
    final List<Object?> rawPeaks =
        (json['peaks'] as List<Object?>?) ?? const <Object?>[];
    final List<Object?> rawLevels =
        (json['levels'] as List<Object?>?) ?? const <Object?>[];
    return WaveformPeaksResult(
      ok: json['ok'] == true,
      path: (json['path'] as String?) ?? '',
      sampleRate: _asMediaInt(json['sample_rate']),
      channels: _asMediaInt(json['channels']),
      frameCount: _asMediaInt(json['frame_count']),
      durationMs: _asMediaInt(json['duration_ms']),
      bucketCount: _asMediaInt(json['bucket_count']),
      peaks: rawPeaks
          .whereType<Map<String, Object?>>()
          .map(WaveformPeakBucket.fromJson)
          .toList(growable: false),
      levels: rawLevels
          .whereType<Map<String, Object?>>()
          .map(WaveformResolutionLevel.fromJson)
          .toList(growable: false),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String path;
  final int sampleRate;
  final int channels;
  final int frameCount;
  final int durationMs;
  final int bucketCount;
  final List<WaveformPeakBucket> peaks;
  final List<WaveformResolutionLevel> levels;
  final String? error;
}

/// Rendered RGBA8 frame buffer returned by `capstudio_render_frame_rgba`.
class RenderedRgbaFrame {
  const RenderedRgbaFrame({
    required this.width,
    required this.height,
    required this.timestampMs,
    required this.bytes,
    required this.statusCode,
  });

  final int width;
  final int height;
  final int timestampMs;
  final Uint8List bytes;
  final int statusCode;

  bool get ok => statusCode > 0 && bytes.length == statusCode;
  int get bytesWritten => statusCode > 0 ? statusCode : 0;
  int? get errorCode => statusCode < 0 ? statusCode : null;
}

/// Status snapshot for an async export job (`start`, `poll`, `cancel`).
class ExportJobStatus {
  const ExportJobStatus({
    required this.ok,
    this.jobId = 0,
    this.state = ExportJobState.unknown,
    this.progressPct = 0,
    this.framesCompleted = 0,
    this.frameCount = 0,
    this.outputPath = '',
    this.fileSizeBytes,
    this.cancelRequested = false,
    this.error,
  });

  factory ExportJobStatus.fromJson(Map<String, Object?> json) {
    return ExportJobStatus(
      ok: json['ok'] == true,
      jobId: _asMediaInt(json['job_id']),
      state: ExportJobState.fromWireName(json['state'] as String?),
      progressPct: _asMediaInt(json['progress_pct']),
      framesCompleted: _asMediaInt(json['frames_completed']),
      frameCount: _asMediaInt(json['frame_count']),
      outputPath: (json['output_path'] as String?) ?? '',
      fileSizeBytes: json['file_size_bytes'] == null
          ? null
          : _asMediaInt(json['file_size_bytes']),
      cancelRequested: json['cancel_requested'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int jobId;
  final ExportJobState state;
  final int progressPct;
  final int framesCompleted;
  final int frameCount;
  final String outputPath;
  final int? fileSizeBytes;
  final bool cancelRequested;
  final String? error;
}

int _asMediaInt(Object? value) => value is num ? value.toInt() : 0;

double _asMediaDouble(Object? value) => value is num ? value.toDouble() : 0.0;
