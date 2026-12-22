// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

export 'capstudio_ffi_media_models.dart';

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
