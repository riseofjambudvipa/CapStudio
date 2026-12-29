// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 multicam sync, CIE LUT, gyro stabilize, dynamic EQ isolate, and caption compliance C-ABI FFI endpoints.
class MulticamSyncFfiResult {
  const MulticamSyncFfiResult({
    required this.ok,
    this.accepted = false,
    this.status = '',
    this.delaySamples = 0,
    this.delayMs = 0.0,
    this.psr = 0.0,
    this.driftPpm = 0.0,
    this.windowCount = 0,
    this.error,
  });

  factory MulticamSyncFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m23Data(json);
    return MulticamSyncFfiResult(
      ok: json['ok'] == true,
      accepted: data['accepted'] == true,
      status: _m23String(data['status']),
      delaySamples: _m23Int(data['delay_samples']),
      delayMs: _m23Double(data['delay_ms']),
      psr: _m23Double(data['psr']),
      driftPpm: _m23Double(data['drift_ppm']),
      windowCount: _m23Int(data['window_count']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final bool accepted;
  final String status;
  final int delaySamples;
  final double delayMs;
  final double psr;
  final double driftPpm;
  final int windowCount;
  final String? error;
}

class LutCubeCieFfiResult {
  const LutCubeCieFfiResult({
    required this.ok,
    this.title = '',
    this.lutSize = 0,
    this.is3d = false,
    this.wgslValidated = false,
    this.sampleCount = 0,
    this.gamutViolations = 0,
    this.gamut = '',
    this.xyNonzeroBins = 0,
    this.uvNonzeroBins = 0,
    this.error,
  });

  factory LutCubeCieFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m23Data(json);
    return LutCubeCieFfiResult(
      ok: json['ok'] == true,
      title: _m23String(data['title']),
      lutSize: _m23Int(data['lut_size']),
      is3d: data['is_3d'] == true,
      wgslValidated: data['wgsl_validated'] == true,
      sampleCount: _m23Int(data['sample_count']),
      gamutViolations: _m23Int(data['gamut_violations']),
      gamut: _m23String(data['gamut']),
      xyNonzeroBins: _m23Int(data['xy_nonzero_bins']),
      uvNonzeroBins: _m23Int(data['uv_nonzero_bins']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String title;
  final int lutSize;
  final bool is3d;
  final bool wgslValidated;
  final int sampleCount;
  final int gamutViolations;
  final String gamut;
  final int xyNonzeroBins;
  final int uvNonzeroBins;
  final String? error;
}

class GyroStabilizeFfiResult {
  const GyroStabilizeFfiResult({
    required this.ok,
    this.frameCount = 0,
    this.smoother = '',
    this.autoZoom = 1.0,
    this.withinMaxZoom = false,
    this.jitterReductionPct = 0.0,
    this.scanlineCount = 0,
    this.hemisphereContinuous = false,
    this.error,
  });

  factory GyroStabilizeFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m23Data(json);
    return GyroStabilizeFfiResult(
      ok: json['ok'] == true,
      frameCount: _m23Int(data['frame_count']),
      smoother: _m23String(data['smoother']),
      autoZoom: _m23Double(data['auto_zoom'], 1.0),
      withinMaxZoom: data['within_max_zoom'] == true,
      jitterReductionPct: _m23Double(data['jitter_reduction_pct']),
      scanlineCount: _m23Int(data['scanline_count']),
      hemisphereContinuous: data['hemisphere_continuous'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int frameCount;
  final String smoother;
  final double autoZoom;
  final bool withinMaxZoom;
  final double jitterReductionPct;
  final int scanlineCount;
  final bool hemisphereContinuous;
  final String? error;
}

class DynamicEqIsolateFfiResult {
  const DynamicEqIsolateFfiResult({
    required this.ok,
    this.sampleCount = 0,
    this.eqMaxGainReductionDb = 0.0,
    this.deessMaxReductionDb = 0.0,
    this.snrImprovementDb = 0.0,
    this.denormalsFlushed = 0,
    this.allFinite = false,
    this.error,
  });

  factory DynamicEqIsolateFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m23Data(json);
    return DynamicEqIsolateFfiResult(
      ok: json['ok'] == true,
      sampleCount: _m23Int(data['sample_count']),
      eqMaxGainReductionDb: _m23Double(data['eq_max_gain_reduction_db']),
      deessMaxReductionDb: _m23Double(data['deess_max_reduction_db']),
      snrImprovementDb: _m23Double(data['snr_improvement_db']),
      denormalsFlushed: _m23Int(data['denormals_flushed']),
      allFinite: data['all_finite'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int sampleCount;
  final double eqMaxGainReductionDb;
  final double deessMaxReductionDb;
  final double snrImprovementDb;
  final int denormalsFlushed;
  final bool allFinite;
  final String? error;
}

class CaptionComplianceFfiResult {
  const CaptionComplianceFfiResult({
    required this.ok,
    this.standard = '',
    this.cueCount = 0,
    this.violationCount = 0,
    this.fixedCueCount = 0,
    this.devanagariIntact = false,
    this.arabicBidiIsolated = false,
    this.passedAfterFix = false,
    this.error,
  });

  factory CaptionComplianceFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m23Data(json);
    return CaptionComplianceFfiResult(
      ok: json['ok'] == true,
      standard: _m23String(data['standard']),
      cueCount: _m23Int(data['cue_count']),
      violationCount: _m23Int(data['violation_count']),
      fixedCueCount: _m23Int(data['fixed_cue_count']),
      devanagariIntact: data['devanagari_intact'] == true,
      arabicBidiIsolated: data['arabic_bidi_isolated'] == true,
      passedAfterFix: data['passed_after_fix'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String standard;
  final int cueCount;
  final int violationCount;
  final int fixedCueCount;
  final bool devanagariIntact;
  final bool arabicBidiIsolated;
  final bool passedAfterFix;
  final String? error;
}

Map<String, Object?> _m23Data(Map<String, Object?> json) =>
    (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};

int _m23Int(Object? value, [int fallback = 0]) =>
    value is num ? value.toInt() : fallback;

double _m23Double(Object? value, [double fallback = 0.0]) =>
    value is num ? value.toDouble() : fallback;

String _m23String(Object? value, [String fallback = '']) =>
    value is String ? value : fallback;
