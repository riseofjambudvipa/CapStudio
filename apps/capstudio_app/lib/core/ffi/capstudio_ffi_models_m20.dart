// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 camera IDT/LUT, compound clip, spatial binaural, scene cut, and 2.5D parallax C-ABI FFI endpoints.
class CameraIdtLutPreviewResult {
  const CameraIdtLutPreviewResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.wgslValidated = false,
    this.has1dShaper = false,
    this.has3dLut = false,
    this.meanLuma = 0.0,
    this.outputRgbaLen = 0,
    this.error,
  });

  factory CameraIdtLutPreviewResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m20Data(json);
    return CameraIdtLutPreviewResult(
      ok: json['ok'] == true,
      width: _m20Int(data['width']),
      height: _m20Int(data['height']),
      wgslValidated: data['wgsl_validated'] == true,
      has1dShaper: data['has_1d_shaper'] == true,
      has3dLut: data['has_3d_lut'] == true,
      meanLuma: _m20Double(data['mean_luma']),
      outputRgbaLen: _m20Int(data['output_rgba_len']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final bool wgslValidated;
  final bool has1dShaper;
  final bool has3dLut;
  final double meanLuma;
  final int outputRgbaLen;
  final String? error;
}

class CompoundClipEvalResult {
  const CompoundClipEvalResult({
    required this.ok,
    this.rootId = '',
    this.maxNestDepth = 8,
    this.defCount = 0,
    this.duration = const <String, Object?>{},
    this.flattenedCount = 0,
    this.flattened = const <Map<String, Object?>>[],
    this.error,
  });

  factory CompoundClipEvalResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m20Data(json);
    return CompoundClipEvalResult(
      ok: json['ok'] == true,
      rootId: (data['root_id'] as String?) ?? '',
      maxNestDepth: _m20Int(data['max_nest_depth']),
      defCount: _m20Int(data['def_count']),
      duration: (data['duration'] as Map<String, Object?>?) ??
          const <String, Object?>{},
      flattenedCount: _m20Int(data['flattened_count']),
      flattened: _m20MapList(data['flattened']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String rootId;
  final int maxNestDepth;
  final int defCount;
  final Map<String, Object?> duration;
  final int flattenedCount;
  final List<Map<String, Object?>> flattened;
  final String? error;
}

class SpatialBinauralResult {
  const SpatialBinauralResult({
    required this.ok,
    this.inputFrames = 0,
    this.stereoSampleCount = 0,
    this.sampleRate = 48000,
    this.correlationFull = 0.0,
    this.correlationLow150hz = 0.0,
    this.midRmsDb = -120.0,
    this.sideRmsDb = -120.0,
    this.sideToMidRatio = 0.0,
    this.monoCompatible = true,
    this.error,
  });

  factory SpatialBinauralResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m20Data(json);
    return SpatialBinauralResult(
      ok: json['ok'] == true,
      inputFrames: _m20Int(data['input_frames']),
      stereoSampleCount: _m20Int(data['stereo_sample_count']),
      sampleRate: _m20Int(data['sample_rate']),
      correlationFull: _m20Double(data['correlation_full']),
      correlationLow150hz: _m20Double(data['correlation_low_150hz']),
      midRmsDb: _m20Double(data['mid_rms_db']),
      sideRmsDb: _m20Double(data['side_rms_db']),
      sideToMidRatio: _m20Double(data['side_to_mid_ratio']),
      monoCompatible: data['mono_compatible'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int inputFrames;
  final int stereoSampleCount;
  final int sampleRate;
  final double correlationFull;
  final double correlationLow150hz;
  final double midRmsDb;
  final double sideRmsDb;
  final double sideToMidRatio;
  final bool monoCompatible;
  final String? error;
}

class SceneCutDetectResult {
  const SceneCutDetectResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.frameCount = 0,
    this.eventCount = 0,
    this.hardCutCount = 0,
    this.flashIgnoredCount = 0,
    this.gradualCount = 0,
    this.events = const <Map<String, Object?>>[],
    this.error,
  });

  factory SceneCutDetectResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m20Data(json);
    return SceneCutDetectResult(
      ok: json['ok'] == true,
      width: _m20Int(data['width']),
      height: _m20Int(data['height']),
      frameCount: _m20Int(data['frame_count']),
      eventCount: _m20Int(data['event_count']),
      hardCutCount: _m20Int(data['hard_cut_count']),
      flashIgnoredCount: _m20Int(data['flash_ignored_count']),
      gradualCount: _m20Int(data['gradual_count']),
      events: _m20MapList(data['events']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final int frameCount;
  final int eventCount;
  final int hardCutCount;
  final int flashIgnoredCount;
  final int gradualCount;
  final List<Map<String, Object?>> events;
  final String? error;
}

class Parallax25DResult {
  const Parallax25DResult({
    required this.ok,
    this.outWidth = 0,
    this.outHeight = 0,
    this.wgslValidated = false,
    this.layersComposited = 0,
    this.maxBlurRadiusPx = 0.0,
    this.pixelChecksum = 0,
    this.outputRgbaLen = 0,
    this.error,
  });

  factory Parallax25DResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m20Data(json);
    return Parallax25DResult(
      ok: json['ok'] == true,
      outWidth: _m20Int(data['out_width']),
      outHeight: _m20Int(data['out_height']),
      wgslValidated: data['wgsl_validated'] == true,
      layersComposited: _m20Int(data['layers_composited']),
      maxBlurRadiusPx: _m20Double(data['max_blur_radius_px']),
      pixelChecksum: _m20Int(data['pixel_checksum']),
      outputRgbaLen: _m20Int(data['output_rgba_len']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int outWidth;
  final int outHeight;
  final bool wgslValidated;
  final int layersComposited;
  final double maxBlurRadiusPx;
  final int pixelChecksum;
  final int outputRgbaLen;
  final String? error;
}

Map<String, Object?> _m20Data(Map<String, Object?> json) =>
    (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};

int _m20Int(Object? value) => value is num ? value.toInt() : 0;

double _m20Double(Object? value) => value is num ? value.toDouble() : 0.0;

List<Map<String, Object?>> _m20MapList(Object? value) {
  if (value is! List<Object?>) {
    return const <Map<String, Object?>>[];
  }
  return value.whereType<Map<String, Object?>>().toList(growable: false);
}
