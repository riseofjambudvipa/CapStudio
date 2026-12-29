// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 ASC-CDL/RGC, planar homography, Ambisonics FOA, script-to-timeline, and HDR10+ EDL C-ABI FFI endpoints.
class AscCdlRgcFfiResult {
  const AscCdlRgcFfiResult({
    required this.ok,
    this.wgslValidated = false,
    this.width = 0,
    this.height = 0,
    this.compressedPixels = 0,
    this.clippedChannels = 0,
    this.maxChannelOut = 0.0,
    this.error,
  });

  factory AscCdlRgcFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m22Data(json);
    return AscCdlRgcFfiResult(
      ok: json['ok'] == true,
      wgslValidated: data['wgsl_validated'] == true,
      width: _m22Int(data['width']),
      height: _m22Int(data['height']),
      compressedPixels: _m22Int(data['compressed_pixels']),
      clippedChannels: _m22Int(data['clipped_channels']),
      maxChannelOut: _m22Double(data['max_channel_out']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final bool wgslValidated;
  final int width;
  final int height;
  final int compressedPixels;
  final int clippedChannels;
  final double maxChannelOut;
  final String? error;
}

class PlanarHomographyFfiResult {
  const PlanarHomographyFfiResult({
    required this.ok,
    this.inlierCount = 0,
    this.totalPoints = 0,
    this.meanReprojectionErrorPx = 0.0,
    this.iterationsRun = 0,
    this.determinant = 1.0,
    this.matrix = const <double>[],
    this.error,
  });

  factory PlanarHomographyFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m22Data(json);
    return PlanarHomographyFfiResult(
      ok: json['ok'] == true,
      inlierCount: _m22Int(data['inlier_count']),
      totalPoints: _m22Int(data['total_points']),
      meanReprojectionErrorPx: _m22Double(data['mean_reprojection_error_px']),
      iterationsRun: _m22Int(data['iterations_run']),
      determinant: _m22Double(data['determinant'], 1.0),
      matrix: _m22DoubleList(data['matrix']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int inlierCount;
  final int totalPoints;
  final double meanReprojectionErrorPx;
  final int iterationsRun;
  final double determinant;
  final List<double> matrix;
  final String? error;
}

class AmbisonicsFoaFfiResult {
  const AmbisonicsFoaFfiResult({
    required this.ok,
    this.channels = 4,
    this.frames = 0,
    this.energyBefore = 0.0,
    this.energyAfter = 0.0,
    this.energyDelta = 0.0,
    this.peakAbs = 0.0,
    this.error,
  });

  factory AmbisonicsFoaFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m22Data(json);
    return AmbisonicsFoaFfiResult(
      ok: json['ok'] == true,
      channels: _m22Int(data['channels'], 4),
      frames: _m22Int(data['frames']),
      energyBefore: _m22Double(data['energy_before']),
      energyAfter: _m22Double(data['energy_after']),
      energyDelta: _m22Double(data['energy_delta']),
      peakAbs: _m22Double(data['peak_abs']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int channels;
  final int frames;
  final double energyBefore;
  final double energyAfter;
  final double energyDelta;
  final double peakAbs;
  final String? error;
}

class ScriptToTimelineFfiResult {
  const ScriptToTimelineFfiResult({
    required this.ok,
    this.segmentCount = 0,
    this.unmatchedCount = 0,
    this.totalDurationMs = 0,
    this.meanCoverage = 0.0,
    this.selectedTakes = const <Map<String, Object?>>[],
    this.error,
  });

  factory ScriptToTimelineFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m22Data(json);
    return ScriptToTimelineFfiResult(
      ok: json['ok'] == true,
      segmentCount: _m22Int(data['segment_count']),
      unmatchedCount: _m22Int(data['unmatched_count']),
      totalDurationMs: _m22Int(data['total_duration_ms']),
      meanCoverage: _m22Double(data['mean_coverage']),
      selectedTakes: _m22MapList(data['selected_takes']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int segmentCount;
  final int unmatchedCount;
  final int totalDurationMs;
  final double meanCoverage;
  final List<Map<String, Object?>> selectedTakes;
  final String? error;
}

class EdlHdr10PlusFfiResult {
  const EdlHdr10PlusFfiResult({
    required this.ok,
    this.eventCount = 0,
    this.edlRoundtripOk = false,
    this.fcpxml114Valid = false,
    this.t35BytesLen = 0,
    this.t35RoundtripOk = false,
    this.targetNits = 1000,
    this.error,
  });

  factory EdlHdr10PlusFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m22Data(json);
    return EdlHdr10PlusFfiResult(
      ok: json['ok'] == true,
      eventCount: _m22Int(data['event_count']),
      edlRoundtripOk: data['edl_roundtrip_ok'] == true,
      fcpxml114Valid: data['fcpxml_114_valid'] == true,
      t35BytesLen: _m22Int(data['t35_bytes_len']),
      t35RoundtripOk: data['t35_roundtrip_ok'] == true,
      targetNits: _m22Int(data['target_nits'], 1000),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int eventCount;
  final bool edlRoundtripOk;
  final bool fcpxml114Valid;
  final int t35BytesLen;
  final bool t35RoundtripOk;
  final int targetNits;
  final String? error;
}

Map<String, Object?> _m22Data(Map<String, Object?> json) =>
    (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};

int _m22Int(Object? value, [int fallback = 0]) =>
    value is num ? value.toInt() : fallback;

double _m22Double(Object? value, [double fallback = 0.0]) =>
    value is num ? value.toDouble() : fallback;

List<double> _m22DoubleList(Object? value) {
  if (value is! List<Object?>) {
    return const <double>[];
  }
  return value
      .whereType<num>()
      .map((num n) => n.toDouble())
      .toList(growable: false);
}

List<Map<String, Object?>> _m22MapList(Object? value) {
  if (value is! List<Object?>) {
    return const <Map<String, Object?>>[];
  }
  return value.whereType<Map<String, Object?>>().toList(growable: false);
}
