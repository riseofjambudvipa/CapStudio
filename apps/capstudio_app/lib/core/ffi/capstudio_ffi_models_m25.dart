// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 hue curves, Bezier roto mask, FDN reverb, take comping, and ALE dailies C-ABI FFI endpoints (`#92–#96`).
class HueCurvesGradeFfiResult {
  const HueCurvesGradeFfiResult({
    required this.ok,
    this.wgslValidated = false,
    this.width = 0,
    this.height = 0,
    this.pixelCount = 0,
    this.isIdentity = false,
    this.achromaticPixels = 0,
    this.maxChannelDeltaLsb = 0,
    this.meanAbsDeltaLsb = 0.0,
    this.cpuLutMaxDiffLsb = 0,
    this.wrapValueGap = 0.0,
    this.wrapDerivativeGap = 0.0,
    this.mix = 1.0,
    this.error,
  });

  factory HueCurvesGradeFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m25Data(json);
    return HueCurvesGradeFfiResult(
      ok: json['ok'] == true,
      wgslValidated: d['wgsl_validated'] == true,
      width: _m25Int(d['width']),
      height: _m25Int(d['height']),
      pixelCount: _m25Int(d['pixel_count']),
      isIdentity: d['is_identity'] == true,
      achromaticPixels: _m25Int(d['achromatic_pixels']),
      maxChannelDeltaLsb: _m25Int(d['max_channel_delta_lsb']),
      meanAbsDeltaLsb: _m25Double(d['mean_abs_delta_lsb']),
      cpuLutMaxDiffLsb: _m25Int(d['cpu_lut_max_diff_lsb']),
      wrapValueGap: _m25Double(d['wrap_value_gap']),
      wrapDerivativeGap: _m25Double(d['wrap_derivative_gap']),
      mix: _m25Double(d['mix'], fallback: 1.0),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final bool wgslValidated;
  final int width;
  final int height;
  final int pixelCount;
  final bool isIdentity;
  final int achromaticPixels;
  final int maxChannelDeltaLsb;
  final double meanAbsDeltaLsb;
  final int cpuLutMaxDiffLsb;
  final double wrapValueGap;
  final double wrapDerivativeGap;
  final double mix;
  final String? error;
}

class RotoBezierMaskFfiResult {
  const RotoBezierMaskFfiResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.fillRule = '',
    this.subpathCount = 0,
    this.flattenedSegmentCount = 0,
    this.coverageRatio = 0.0,
    this.opaquePixelCount = 0,
    this.featheredPixelCount = 0,
    this.transparentPixelCount = 0,
    this.minAlpha = 0.0,
    this.maxAlpha = 0.0,
    this.error,
  });

  factory RotoBezierMaskFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m25Data(json);
    return RotoBezierMaskFfiResult(
      ok: json['ok'] == true,
      width: _m25Int(d['width']),
      height: _m25Int(d['height']),
      fillRule: _m25Str(d['fill_rule']),
      subpathCount: _m25Int(d['subpath_count']),
      flattenedSegmentCount: _m25Int(d['flattened_segment_count']),
      coverageRatio: _m25Double(d['coverage_ratio']),
      opaquePixelCount: _m25Int(d['opaque_pixel_count']),
      featheredPixelCount: _m25Int(d['feathered_pixel_count']),
      transparentPixelCount: _m25Int(d['transparent_pixel_count']),
      minAlpha: _m25Double(d['min_alpha']),
      maxAlpha: _m25Double(d['max_alpha']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final String fillRule;
  final int subpathCount;
  final int flattenedSegmentCount;
  final double coverageRatio;
  final int opaquePixelCount;
  final int featheredPixelCount;
  final int transparentPixelCount;
  final double minAlpha;
  final double maxAlpha;
  final String? error;
}

class FdnReverbFfiResult {
  const FdnReverbFfiResult({
    required this.ok,
    this.preset = '',
    this.framesProcessed = 0,
    this.sampleRate = 0,
    this.preDelaySamples = 0,
    this.outputPeakDbfs = -120.0,
    this.outputRmsDbfs = -120.0,
    this.dryPassthrough = false,
    this.measuredRt60S,
    this.lateTailLrCorrelation,
    this.error,
  });

  factory FdnReverbFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m25Data(json);
    return FdnReverbFfiResult(
      ok: json['ok'] == true,
      preset: _m25Str(d['preset']),
      framesProcessed: _m25Int(d['frames_processed']),
      sampleRate: _m25Int(d['sample_rate']),
      preDelaySamples: _m25Int(d['pre_delay_samples']),
      outputPeakDbfs: _m25Double(d['output_peak_dbfs'], fallback: -120.0),
      outputRmsDbfs: _m25Double(d['output_rms_dbfs'], fallback: -120.0),
      dryPassthrough: d['dry_passthrough'] == true,
      measuredRt60S: d['measured_rt60_s'] is num
          ? (d['measured_rt60_s']! as num).toDouble()
          : null,
      lateTailLrCorrelation: d['late_tail_lr_correlation'] is num
          ? (d['late_tail_lr_correlation']! as num).toDouble()
          : null,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String preset;
  final int framesProcessed;
  final int sampleRate;
  final int preDelaySamples;
  final double outputPeakDbfs;
  final double outputRmsDbfs;
  final bool dryPassthrough;
  final double? measuredRt60S;
  final double? lateTailLrCorrelation;
  final String? error;
}

class TakeCompingFfiResult {
  const TakeCompingFfiResult({
    required this.ok,
    this.slotId = '',
    this.activeTakeId = '',
    this.takeCount = 0,
    this.segmentCount = 0,
    this.flattenedClipCount = 0,
    this.crossfadeCount = 0,
    this.commandCount = 0,
    this.durationConserved = false,
    this.crossfadeMs = 0,
    this.error,
  });

  factory TakeCompingFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m25Data(json);
    return TakeCompingFfiResult(
      ok: json['ok'] == true,
      slotId: _m25Str(d['slot_id']),
      activeTakeId: _m25Str(d['active_take_id']),
      takeCount: _m25Int(d['take_count']),
      segmentCount: _m25Int(d['segment_count']),
      flattenedClipCount: _m25Int(d['flattened_clip_count']),
      crossfadeCount: _m25Int(d['crossfade_count']),
      commandCount: _m25Int(d['command_count']),
      durationConserved: d['duration_conserved'] == true,
      crossfadeMs: _m25Int(d['crossfade_ms']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String slotId;
  final String activeTakeId;
  final int takeCount;
  final int segmentCount;
  final int flattenedClipCount;
  final int crossfadeCount;
  final int commandCount;
  final bool durationConserved;
  final int crossfadeMs;
  final String? error;
}

class AleDailiesFfiResult {
  const AleDailiesFfiResult({
    required this.ok,
    this.rowCount = 0,
    this.columnCount = 0,
    this.fps = '',
    this.cdlRowCount = 0,
    this.totalDurationFrames = 0,
    this.roundtripOk = false,
    this.firstClipName = '',
    this.firstScene = '',
    this.firstTake = '',
    this.error,
  });

  factory AleDailiesFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m25Data(json);
    return AleDailiesFfiResult(
      ok: json['ok'] == true,
      rowCount: _m25Int(d['row_count']),
      columnCount: _m25Int(d['column_count']),
      fps: _m25Str(d['fps']),
      cdlRowCount: _m25Int(d['cdl_row_count']),
      totalDurationFrames: _m25Int(d['total_duration_frames']),
      roundtripOk: d['roundtrip_ok'] == true,
      firstClipName: _m25Str(d['first_clip_name']),
      firstScene: _m25Str(d['first_scene']),
      firstTake: _m25Str(d['first_take']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int rowCount;
  final int columnCount;
  final String fps;
  final int cdlRowCount;
  final int totalDurationFrames;
  final bool roundtripOk;
  final String firstClipName;
  final String firstScene;
  final String firstTake;
  final String? error;
}

Map<String, Object?> _m25Data(Map<String, Object?> json) =>
    json['data'] is Map<String, Object?>
        ? json['data']! as Map<String, Object?>
        : const <String, Object?>{};

String _m25Str(Object? v) => v is String ? v : '';
int _m25Int(Object? v) => v is num ? v.toInt() : 0;
double _m25Double(Object? v, {double fallback = 0.0}) =>
    v is num ? v.toDouble() : fallback;
