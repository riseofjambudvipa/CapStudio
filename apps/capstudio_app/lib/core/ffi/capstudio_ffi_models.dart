// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:typed_data';

/// Pixel format codes matching Rust `SurfacePixelFormat::from_ffi_code`.
enum SurfacePixelFormat {
  rgba8UnormSrgb(0, 'Rgba8UnormSrgb'),
  bgra8UnormSrgb(1, 'Bgra8UnormSrgb'),
  rgba16Float(2, 'Rgba16Float');

  const SurfacePixelFormat(this.ffiCode, this.wireName);

  final int ffiCode;
  final String wireName;

  static SurfacePixelFormat fromWireName(String? value) {
    for (final SurfacePixelFormat format in values) {
      if (format.wireName == value) {
        return format;
      }
    }
    return SurfacePixelFormat.rgba8UnormSrgb;
  }
}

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

/// Top-level ISO BMFF box summary returned by `capstudio_probe_mp4_json`.
class Mp4BoxSummary {
  const Mp4BoxSummary({required this.boxType, required this.sizeBytes});

  factory Mp4BoxSummary.fromJson(Map<String, Object?> json) {
    return Mp4BoxSummary(
      boxType: (json['box_type'] as String?) ?? '',
      sizeBytes: _asInt(json['size_bytes']),
    );
  }

  final String boxType;
  final int sizeBytes;
}

/// Result of `capstudio_probe_mp4_json`.
class MediaProbeResult {
  const MediaProbeResult({
    required this.ok,
    this.path = '',
    this.fileSizeBytes = 0,
    this.durationMs = 0,
    this.frameCount = 0,
    this.codec = '',
    this.audioCodec,
    this.hasFtyp = false,
    this.hasMoov = false,
    this.hasMdat = false,
    this.boxes = const <Mp4BoxSummary>[],
    this.tracks = const <Map<String, Object?>>[],
    this.error,
  });

  factory MediaProbeResult.fromJson(Map<String, Object?> json) {
    final List<Object?> rawBoxes =
        (json['boxes'] as List<Object?>?) ?? const <Object?>[];
    final List<Object?> rawTracks =
        (json['tracks'] as List<Object?>?) ?? const <Object?>[];
    return MediaProbeResult(
      ok: json['ok'] == true,
      path: (json['path'] as String?) ?? '',
      fileSizeBytes: _asInt(json['file_size_bytes']),
      durationMs: _asInt(json['duration_ms']),
      frameCount: _asInt(json['frame_count']),
      codec: (json['codec'] as String?) ?? '',
      audioCodec: json['audio_codec'] as String?,
      hasFtyp: json['has_ftyp'] == true,
      hasMoov: json['has_moov'] == true,
      hasMdat: json['has_mdat'] == true,
      boxes: rawBoxes
          .whereType<Map<String, Object?>>()
          .map(Mp4BoxSummary.fromJson)
          .toList(growable: false),
      tracks: rawTracks
          .whereType<Map<String, Object?>>()
          .toList(growable: false),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String path;
  final int fileSizeBytes;
  final int durationMs;
  final int frameCount;
  final String codec;
  final String? audioCodec;
  final bool hasFtyp;
  final bool hasMoov;
  final bool hasMdat;
  final List<Mp4BoxSummary> boxes;
  final List<Map<String, Object?>> tracks;
  final String? error;
}

/// Result of `capstudio_export_sample_mp4_json`.
class SampleMp4ExportResult {
  const SampleMp4ExportResult({
    required this.ok,
    this.outputPath = '',
    this.width = 0,
    this.height = 0,
    this.fps = 0,
    this.frameCount = 0,
    this.durationMs = 0,
    this.codec = '',
    this.audioCodec,
    this.fileSizeBytes = 0,
    this.yuv420pFrameBytes = 0,
    this.estimatedVramBytes = 0,
    this.parityVerified = false,
    this.error,
  });

  factory SampleMp4ExportResult.fromJson(Map<String, Object?> json) {
    return SampleMp4ExportResult(
      ok: json['ok'] == true,
      outputPath: (json['output_path'] as String?) ?? '',
      width: _asInt(json['width']),
      height: _asInt(json['height']),
      fps: _asInt(json['fps']),
      frameCount: _asInt(json['frame_count']),
      durationMs: _asInt(json['duration_ms']),
      codec: (json['codec'] as String?) ?? '',
      audioCodec: json['audio_codec'] as String?,
      fileSizeBytes: _asInt(json['file_size_bytes']),
      yuv420pFrameBytes: _asInt(json['yuv420p_frame_bytes']),
      estimatedVramBytes: _asInt(json['estimated_vram_bytes']),
      parityVerified: json['parity_verified'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String outputPath;
  final int width;
  final int height;
  final int fps;
  final int frameCount;
  final int durationMs;
  final String codec;
  final String? audioCodec;
  final int fileSizeBytes;
  final int yuv420pFrameBytes;
  final int estimatedVramBytes;
  final bool parityVerified;
  final String? error;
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
      min: _asDouble(json['min']),
      max: _asDouble(json['max']),
      rms: _asDouble(json['rms']),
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
      bucketCount: _asInt(json['bucket_count']),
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
      sampleRate: _asInt(json['sample_rate']),
      channels: _asInt(json['channels']),
      frameCount: _asInt(json['frame_count']),
      durationMs: _asInt(json['duration_ms']),
      bucketCount: _asInt(json['bucket_count']),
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
      jobId: _asInt(json['job_id']),
      state: ExportJobState.fromWireName(json['state'] as String?),
      progressPct: _asInt(json['progress_pct']),
      framesCompleted: _asInt(json['frames_completed']),
      frameCount: _asInt(json['frame_count']),
      outputPath: (json['output_path'] as String?) ?? '',
      fileSizeBytes: json['file_size_bytes'] == null
          ? null
          : _asInt(json['file_size_bytes']),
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

/// Built-in WGSL GPU transition descriptor from `capstudio_list_gpu_transitions_json`.
class GpuTransitionDescriptor {
  const GpuTransitionDescriptor({
    required this.kind,
    required this.shaderId,
    required this.displayName,
    required this.wgslBytes,
    required this.defaultUniforms,
  });

  factory GpuTransitionDescriptor.fromJson(Map<String, Object?> json) {
    return GpuTransitionDescriptor(
      kind: (json['kind'] as String?) ?? '',
      shaderId: (json['shader_id'] as String?) ?? '',
      displayName: (json['display_name'] as String?) ?? '',
      wgslBytes: _asInt(json['wgsl_bytes']),
      defaultUniforms:
          (json['default_uniforms'] as Map<String, Object?>?) ??
          const <String, Object?>{},
    );
  }

  final String kind;
  final String shaderId;
  final String displayName;
  final int wgslBytes;
  final Map<String, Object?> defaultUniforms;
}

/// Result of `capstudio_validate_cube_lut_json`.
class CubeLutValidationResult {
  const CubeLutValidationResult({
    required this.ok,
    this.title,
    this.gridSize = 0,
    this.entryCount = 0,
    this.vramBytesRgba16f = 0,
    this.fitsMobileVramBudget = false,
    this.domainMin = const <double>[],
    this.domainMax = const <double>[],
    this.error,
  });

  factory CubeLutValidationResult.fromJson(Map<String, Object?> json) {
    return CubeLutValidationResult(
      ok: json['ok'] == true,
      title: json['title'] as String?,
      gridSize: _asInt(json['grid_size']),
      entryCount: _asInt(json['entry_count']),
      vramBytesRgba16f: _asInt(json['vram_bytes_rgba16f']),
      fitsMobileVramBudget: json['fits_mobile_vram_budget'] == true,
      domainMin: _asDoubleList(json['domain_min']),
      domainMax: _asDoubleList(json['domain_max']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String? title;
  final int gridSize;
  final int entryCount;
  final int vramBytesRgba16f;
  final bool fitsMobileVramBudget;
  final List<double> domainMin;
  final List<double> domainMax;
  final String? error;
}

/// GPU texture surface lifecycle status from `capstudio_surface_*`.
class SurfaceLifecycleStatus {
  const SurfaceLifecycleStatus({
    required this.ok,
    this.surfaceId = 0,
    this.flutterTextureId = 0,
    this.width = 0,
    this.height = 0,
    this.pixelFormat = SurfacePixelFormat.rgba8UnormSrgb,
    this.state = '',
    this.generation = 0,
    this.framesPresented = 0,
    this.error,
  });

  factory SurfaceLifecycleStatus.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> surface =
        (json['surface'] as Map<String, Object?>?) ?? const <String, Object?>{};
    return SurfaceLifecycleStatus(
      ok: json['ok'] == true,
      surfaceId: _asInt(surface['surface_id']),
      flutterTextureId: _asInt(surface['flutter_texture_id']),
      width: _asInt(surface['width']),
      height: _asInt(surface['height']),
      pixelFormat: SurfacePixelFormat.fromWireName(
        surface['pixel_format'] as String?,
      ),
      state: (surface['state'] as String?) ?? '',
      generation: _asInt(surface['generation']),
      framesPresented: _asInt(surface['frames_presented']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int surfaceId;
  final int flutterTextureId;
  final int width;
  final int height;
  final SurfacePixelFormat pixelFormat;
  final String state;
  final int generation;
  final int framesPresented;
  final String? error;
}

/// Diagnostic summary of the live native Rust FFI bridge state.
class CapStudioEngineInfo {
  const CapStudioEngineInfo({
    required this.isNativeLoaded,
    required this.boundSymbolCount,
    required this.totalExportedSymbols,
    this.libraryPath,
    this.providerCount = 0,
    this.lastError,
  });

  final bool isNativeLoaded;
  final int boundSymbolCount;
  final int totalExportedSymbols;
  final String? libraryPath;
  final int providerCount;
  final String? lastError;
}

int _asInt(Object? value) => value is num ? value.toInt() : 0;

double _asDouble(Object? value) => value is num ? value.toDouble() : 0.0;

List<double> _asDoubleList(Object? value) {
  if (value is! List<Object?>) {
    return const <double>[];
  }
  return value.map(_asDouble).toList(growable: false);
}
