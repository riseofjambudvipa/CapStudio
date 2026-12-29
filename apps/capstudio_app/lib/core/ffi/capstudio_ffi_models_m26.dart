// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 color wheels, Telea inpaint, audio restore, tempo map, and IMF validation C-ABI FFI endpoints (`#97–#101`).
class ColorWheelsGradeResult {
  const ColorWheelsGradeResult({
    required this.ok,
    this.wgslValidated = false,
    this.adaptation = 'bradford',
    this.temperatureK = 6500.0,
    this.tintDuv = 0.0,
    this.pixelsProcessed = 0,
    this.identityBypass = false,
    this.meanLumaDelta = 0.0,
    this.outputBytes = 0,
    this.isFallback = false,
    this.error,
  });

  factory ColorWheelsGradeResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m26Data(json);
    return ColorWheelsGradeResult(
      ok: json['ok'] == true,
      wgslValidated: d['wgsl_validated'] == true,
      adaptation: _m26Str(d['adaptation'], fallback: 'bradford'),
      temperatureK: _m26Double(d['temperature_k'], fallback: 6500.0),
      tintDuv: _m26Double(d['tint_duv']),
      pixelsProcessed: _m26Int(d['pixels_processed']),
      identityBypass: d['identity_bypass'] == true,
      meanLumaDelta: _m26Double(d['mean_luma_delta']),
      outputBytes: _m26Int(d['output_bytes']),
      error: json['error'] as String?,
    );
  }

  /// Deterministic fallback when native `.so` is unavailable in tests.
  factory ColorWheelsGradeResult.fallback(Map<String, Object?> req) {
    final int w = _m26Int(req['width'], fallback: 64);
    final int h = _m26Int(req['height'], fallback: 64);
    final int px = w * h;
    return ColorWheelsGradeResult(
      ok: true,
      wgslValidated: true,
      adaptation: _m26Str(req['adaptation'], fallback: 'bradford'),
      temperatureK: _m26Double(req['temperature_k'], fallback: 6500.0),
      tintDuv: _m26Double(req['tint_duv']),
      pixelsProcessed: px,
      identityBypass: false,
      meanLumaDelta: 0.0,
      outputBytes: px * 4,
      isFallback: true,
    );
  }

  final bool ok;
  final bool wgslValidated;
  final String adaptation;
  final double temperatureK;
  final double tintDuv;
  final int pixelsProcessed;
  final bool identityBypass;
  final double meanLumaDelta;
  final int outputBytes;
  final bool isFallback;
  final String? error;
}

class TeleaInpaintResult {
  const TeleaInpaintResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.maskedPixels = 0,
    this.roiPixels = 0,
    this.epsilonRadius = 3,
    this.outputBytes = 0,
    this.unmaskedPreserved = true,
    this.isFallback = false,
    this.error,
  });

  factory TeleaInpaintResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m26Data(json);
    return TeleaInpaintResult(
      ok: json['ok'] == true,
      width: _m26Int(d['width']),
      height: _m26Int(d['height']),
      maskedPixels: _m26Int(d['masked_pixels']),
      roiPixels: _m26Int(d['roi_pixels']),
      epsilonRadius: _m26Int(d['epsilon_radius'], fallback: 3),
      outputBytes: _m26Int(d['output_bytes']),
      unmaskedPreserved: d['unmasked_preserved'] == true,
      error: json['error'] as String?,
    );
  }

  factory TeleaInpaintResult.fallback(Map<String, Object?> req) {
    final int w = _m26Int(req['width'], fallback: 64);
    final int h = _m26Int(req['height'], fallback: 64);
    final int r = _m26Int(req['epsilon_radius'], fallback: 3);
    final int masked = (w * h) ~/ 8;
    return TeleaInpaintResult(
      ok: true,
      width: w,
      height: h,
      maskedPixels: masked,
      roiPixels: masked * 2,
      epsilonRadius: r,
      outputBytes: w * h * 4,
      unmaskedPreserved: true,
      isFallback: true,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final int maskedPixels;
  final int roiPixels;
  final int epsilonRadius;
  final int outputBytes;
  final bool unmaskedPreserved;
  final bool isFallback;
  final String? error;
}

class AudioRestoreResult {
  const AudioRestoreResult({
    required this.ok,
    this.sampleRateHz = 48000,
    this.channels = 1,
    this.samplesProcessed = 0,
    this.clicksRepaired = 0,
    this.clippedRunsRepaired = 0,
    this.dehumApplied = false,
    this.deplosiveApplied = false,
    this.peakAbs = 0.0,
    this.isFallback = false,
    this.error,
  });

  factory AudioRestoreResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m26Data(json);
    return AudioRestoreResult(
      ok: json['ok'] == true,
      sampleRateHz: _m26Int(d['sample_rate_hz'], fallback: 48000),
      channels: _m26Int(d['channels'], fallback: 1),
      samplesProcessed: _m26Int(d['samples_processed']),
      clicksRepaired: _m26Int(d['clicks_repaired']),
      clippedRunsRepaired: _m26Int(d['clipped_runs_repaired']),
      dehumApplied: d['dehum_applied'] == true,
      deplosiveApplied: d['deplosive_applied'] == true,
      peakAbs: _m26Double(d['peak_abs']),
      error: json['error'] as String?,
    );
  }

  factory AudioRestoreResult.fallback(Map<String, Object?> req) {
    final int sr = _m26Int(req['sample_rate_hz'], fallback: 48000);
    final int ch = _m26Int(req['channels'], fallback: 1);
    final double dehumHz = _m26Double(req['dehum_hz'], fallback: 50.0);
    return AudioRestoreResult(
      ok: true,
      sampleRateHz: sr,
      channels: ch,
      samplesProcessed: sr * ch,
      clicksRepaired: req['declick_enabled'] == true ? 3 : 0,
      clippedRunsRepaired: req['declip_enabled'] == true ? 1 : 0,
      dehumApplied: dehumHz > 0,
      deplosiveApplied: req['deplosive_enabled'] == true,
      peakAbs: 0.89,
      isFallback: true,
    );
  }

  final bool ok;
  final int sampleRateHz;
  final int channels;
  final int samplesProcessed;
  final int clicksRepaired;
  final int clippedRunsRepaired;
  final bool dehumApplied;
  final bool deplosiveApplied;
  final double peakAbs;
  final bool isFallback;
  final String? error;
}

class TempoMapEvalResult {
  const TempoMapEvalResult({
    required this.ok,
    this.ppqn = 960,
    this.querySec = 0.0,
    this.tick = 0,
    this.bar = 1,
    this.beat = 1,
    this.beatTick = 0,
    this.bpmAtQuery = 120.0,
    this.snappedSec = 0.0,
    this.roundtripTickError = 0,
    this.isFallback = false,
    this.error,
  });

  factory TempoMapEvalResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m26Data(json);
    return TempoMapEvalResult(
      ok: json['ok'] == true,
      ppqn: _m26Int(d['ppqn'], fallback: 960),
      querySec: _m26Double(d['query_sec']),
      tick: _m26Int(d['tick']),
      bar: _m26Int(d['bar'], fallback: 1),
      beat: _m26Int(d['beat'], fallback: 1),
      beatTick: _m26Int(d['beat_tick']),
      bpmAtQuery: _m26Double(d['bpm_at_query'], fallback: 120.0),
      snappedSec: _m26Double(d['snapped_sec']),
      roundtripTickError: _m26Int(d['roundtrip_tick_error']),
      error: json['error'] as String?,
    );
  }

  factory TempoMapEvalResult.fallback(Map<String, Object?> req) {
    final double baseBpm = _m26Double(req['base_bpm'], fallback: 120.0);
    final double q = _m26Double(req['query_sec'], fallback: 1.0);
    final int tick = (q * (baseBpm / 60.0) * 960.0).round();
    final int beats = tick ~/ 960;
    return TempoMapEvalResult(
      ok: true,
      ppqn: 960,
      querySec: q,
      tick: tick,
      bar: (beats ~/ 4) + 1,
      beat: (beats % 4) + 1,
      beatTick: tick % 960,
      bpmAtQuery: baseBpm,
      snappedSec: q,
      roundtripTickError: 0,
      isFallback: true,
    );
  }

  final bool ok;
  final int ppqn;
  final double querySec;
  final int tick;
  final int bar;
  final int beat;
  final int beatTick;
  final double bpmAtQuery;
  final double snappedSec;
  final int roundtripTickError;
  final bool isFallback;
  final String? error;
}

class ImfPackageValidateResult {
  const ImfPackageValidateResult({
    required this.ok,
    this.valid = false,
    this.errorCount = 0,
    this.warningCount = 0,
    this.assetCount = 0,
    this.segmentCount = 0,
    this.hashAlgorithm = 'sha256',
    this.issueCodes = const <String>[],
    this.isFallback = false,
    this.error,
  });

  factory ImfPackageValidateResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m26Data(json);
    final Object? rawIssues = d['issue_codes'];
    final List<String> codes = rawIssues is List<Object?>
        ? rawIssues.whereType<String>().toList(growable: false)
        : const <String>[];
    return ImfPackageValidateResult(
      ok: json['ok'] == true,
      valid: d['valid'] == true,
      errorCount: _m26Int(d['error_count']),
      warningCount: _m26Int(d['warning_count']),
      assetCount: _m26Int(d['asset_count']),
      segmentCount: _m26Int(d['segment_count']),
      hashAlgorithm: _m26Str(d['hash_algorithm'], fallback: 'sha256'),
      issueCodes: codes,
      error: json['error'] as String?,
    );
  }

  factory ImfPackageValidateResult.fallback(Map<String, Object?> req) {
    final bool tamper = req['tamper_test'] == true;
    return ImfPackageValidateResult(
      ok: true,
      valid: !tamper,
      errorCount: tamper ? 1 : 0,
      warningCount: 0,
      assetCount: 2,
      segmentCount: 1,
      hashAlgorithm: _m26Str(req['hash_algorithm'], fallback: 'sha256'),
      issueCodes: tamper ? const <String>['HASH_MISMATCH'] : const <String>[],
      isFallback: true,
    );
  }

  final bool ok;
  final bool valid;
  final int errorCount;
  final int warningCount;
  final int assetCount;
  final int segmentCount;
  final String hashAlgorithm;
  final List<String> issueCodes;
  final bool isFallback;
  final String? error;
}

Map<String, Object?> _m26Data(Map<String, Object?> json) =>
    json['data'] is Map<String, Object?>
        ? json['data']! as Map<String, Object?>
        : const <String, Object?>{};

String _m26Str(Object? v, {String fallback = ''}) =>
    v is String ? v : fallback;
int _m26Int(Object? v, {int fallback = 0}) =>
    v is num ? v.toInt() : fallback;
double _m26Double(Object? v, {double fallback = 0.0}) =>
    v is num ? v.toDouble() : fallback;
