// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 4 film emulation, overlay, multiband dynamics, and smart cache C-ABI FFI endpoints.
class FilmEmulationPreviewResult {
  const FilmEmulationPreviewResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.wgslValidated = false,
    this.meanLuma = 0.0,
    this.outputRgbaLen = 0,
    this.error,
  });

  factory FilmEmulationPreviewResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m19Data(json);
    return FilmEmulationPreviewResult(
      ok: json['ok'] == true,
      width: _m19Int(data['width']),
      height: _m19Int(data['height']),
      wgslValidated: data['wgsl_validated'] == true,
      meanLuma: _m19Double(data['mean_luma']),
      outputRgbaLen: _m19Int(data['output_rgba_len']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final bool wgslValidated;
  final double meanLuma;
  final int outputRgbaLen;
  final String? error;
}

class AssistOverlayResult {
  const AssistOverlayResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.mode = '',
    this.outputRgbaLen = 0,
    this.clippedHighPct = 0.0,
    this.crushedLowPct = 0.0,
    this.focusEdgePct = 0.0,
    this.meanIre = 0.0,
    this.error,
  });

  factory AssistOverlayResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m19Data(json);
    return AssistOverlayResult(
      ok: json['ok'] == true,
      width: _m19Int(data['width']),
      height: _m19Int(data['height']),
      mode: (data['mode'] as String?) ?? '',
      outputRgbaLen: _m19Int(data['output_rgba_len']),
      clippedHighPct: _m19Double(data['clipped_high_pct']),
      crushedLowPct: _m19Double(data['crushed_low_pct']),
      focusEdgePct: _m19Double(data['focus_edge_pct']),
      meanIre: _m19Double(data['mean_ire']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final String mode;
  final int outputRgbaLen;
  final double clippedHighPct;
  final double crushedLowPct;
  final double focusEdgePct;
  final double meanIre;
  final String? error;
}

class MultibandDynamicsResult {
  const MultibandDynamicsResult({
    required this.ok,
    this.sampleRate = 0,
    this.frames = 0,
    this.processedSampleCount = 0,
    this.maxGainReductionDb = const <double>[],
    this.bandRmsInDbfs = const <double>[],
    this.bandRmsOutDbfs = const <double>[],
    this.peakOutDbfs = -120.0,
    this.error,
  });

  factory MultibandDynamicsResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m19Data(json);
    return MultibandDynamicsResult(
      ok: json['ok'] == true,
      sampleRate: _m19Int(data['sample_rate']),
      frames: _m19Int(data['frames']),
      processedSampleCount: _m19Int(data['processed_sample_count']),
      maxGainReductionDb: _m19DoubleList(data['max_gain_reduction_db']),
      bandRmsInDbfs: _m19DoubleList(data['band_rms_in_dbfs']),
      bandRmsOutDbfs: _m19DoubleList(data['band_rms_out_dbfs']),
      peakOutDbfs: _m19Double(data['peak_out_dbfs']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int sampleRate;
  final int frames;
  final int processedSampleCount;
  final List<double> maxGainReductionDb;
  final List<double> bandRmsInDbfs;
  final List<double> bandRmsOutDbfs;
  final double peakOutDbfs;
  final String? error;
}

class SmartCachePlanResult {
  const SmartCachePlanResult({
    required this.ok,
    this.cacheHits = const <String>[],
    this.dirtySegments = const <String>[],
    this.evictedSegments = const <String>[],
    this.projectedBytes = 0,
    this.hitRatio = 0.0,
    this.error,
  });

  factory SmartCachePlanResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m19Data(json);
    return SmartCachePlanResult(
      ok: json['ok'] == true,
      cacheHits: _m19StringList(data['cache_hits']),
      dirtySegments: _m19StringList(data['dirty_segments']),
      evictedSegments: _m19StringList(data['evicted_segments']),
      projectedBytes: _m19Int(data['projected_bytes']),
      hitRatio: _m19Double(data['hit_ratio']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final List<String> cacheHits;
  final List<String> dirtySegments;
  final List<String> evictedSegments;
  final int projectedBytes;
  final double hitRatio;
  final String? error;
}

Map<String, Object?> _m19Data(Map<String, Object?> json) =>
    (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};

int _m19Int(Object? value) => value is num ? value.toInt() : 0;

double _m19Double(Object? value) => value is num ? value.toDouble() : 0.0;

List<double> _m19DoubleList(Object? value) {
  if (value is! List<Object?>) {
    return const <double>[];
  }
  return value.whereType<num>().map((num n) => n.toDouble()).toList(growable: false);
}

List<String> _m19StringList(Object? value) {
  if (value is! List<Object?>) {
    return const <String>[];
  }
  return value.whereType<String>().toList(growable: false);
}
