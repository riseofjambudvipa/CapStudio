// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 optical flow, loudness compliance, audio-reactive FFT, trim, and proxy relink C-ABI FFI endpoints.
class OpticalFlowWarpResult {
  const OpticalFlowWarpResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.wgslValidated = false,
    this.interpolationFactor = 0.5,
    this.flowMagnitudeMean = 0.0,
    this.occlusionPct = 0.0,
    this.outputRgbaLen = 0,
    this.error,
  });

  factory OpticalFlowWarpResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m21Data(json);
    return OpticalFlowWarpResult(
      ok: json['ok'] == true,
      width: _m21Int(data['width']),
      height: _m21Int(data['height']),
      wgslValidated: data['wgsl_validated'] == true,
      interpolationFactor: _m21Double(data['interpolation_factor'], 0.5),
      flowMagnitudeMean: _m21Double(data['flow_magnitude_mean']),
      occlusionPct: _m21Double(data['occlusion_pct']),
      outputRgbaLen: _m21Int(data['output_rgba_len']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final bool wgslValidated;
  final double interpolationFactor;
  final double flowMagnitudeMean;
  final double occlusionPct;
  final int outputRgbaLen;
  final String? error;
}

class LoudnessComplianceResult {
  const LoudnessComplianceResult({
    required this.ok,
    this.profile = 'ebu_r128',
    this.integratedLufs = -23.0,
    this.targetLufs = -23.0,
    this.truePeakDbtp = -1.0,
    this.loudnessRangeLu = 0.0,
    this.compliant = false,
    this.gainOffsetDb = 0.0,
    this.error,
  });

  factory LoudnessComplianceResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m21Data(json);
    return LoudnessComplianceResult(
      ok: json['ok'] == true,
      profile: (data['profile'] as String?) ?? 'ebu_r128',
      integratedLufs: _m21Double(data['integrated_lufs'], -23.0),
      targetLufs: _m21Double(data['target_lufs'], -23.0),
      truePeakDbtp: _m21Double(data['true_peak_dbtp'], -1.0),
      loudnessRangeLu: _m21Double(data['loudness_range_lu']),
      compliant: data['compliant'] == true,
      gainOffsetDb: _m21Double(data['gain_offset_db']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String profile;
  final double integratedLufs;
  final double targetLufs;
  final double truePeakDbtp;
  final double loudnessRangeLu;
  final bool compliant;
  final double gainOffsetDb;
  final String? error;
}

class AudioReactiveFftResult {
  const AudioReactiveFftResult({
    required this.ok,
    this.fftSize = 1024,
    this.bandCount = 3,
    this.bassEnergy = 0.0,
    this.midEnergy = 0.0,
    this.highEnergy = 0.0,
    this.peakHz = 0.0,
    this.envelopeValue = 0.0,
    this.bands = const <double>[],
    this.error,
  });

  factory AudioReactiveFftResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m21Data(json);
    return AudioReactiveFftResult(
      ok: json['ok'] == true,
      fftSize: _m21Int(data['fft_size'], 1024),
      bandCount: _m21Int(data['band_count'], 3),
      bassEnergy: _m21Double(data['bass_energy']),
      midEnergy: _m21Double(data['mid_energy']),
      highEnergy: _m21Double(data['high_energy']),
      peakHz: _m21Double(data['peak_hz']),
      envelopeValue: _m21Double(data['envelope_value']),
      bands: _m21DoubleList(data['bands']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int fftSize;
  final int bandCount;
  final double bassEnergy;
  final double midEnergy;
  final double highEnergy;
  final double peakHz;
  final double envelopeValue;
  final List<double> bands;
  final String? error;
}

class TimelineTrimOpResult {
  const TimelineTrimOpResult({
    required this.ok,
    this.mode = 'ripple',
    this.clipCount = 0,
    this.deltaMs = 0,
    this.totalDurationMs = 0,
    this.magneticSnapped = false,
    this.syncPreserved = true,
    this.error,
  });

  factory TimelineTrimOpResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m21Data(json);
    return TimelineTrimOpResult(
      ok: json['ok'] == true,
      mode: (data['mode'] as String?) ?? 'ripple',
      clipCount: _m21Int(data['clip_count']),
      deltaMs: _m21Int(data['delta_ms']),
      totalDurationMs: _m21Int(data['total_duration_ms']),
      magneticSnapped: data['magnetic_snapped'] == true,
      syncPreserved: data['sync_preserved'] != false,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String mode;
  final int clipCount;
  final int deltaMs;
  final int totalDurationMs;
  final bool magneticSnapped;
  final bool syncPreserved;
  final String? error;
}

class ProxyPlanRelinkResult {
  const ProxyPlanRelinkResult({
    required this.ok,
    this.proxyProfile = '540p_h264',
    this.assetCount = 0,
    this.relinkedCount = 0,
    this.missingCount = 0,
    this.estimatedBytesSaved = 0,
    this.planItems = const <Map<String, Object?>>[],
    this.error,
  });

  factory ProxyPlanRelinkResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m21Data(json);
    return ProxyPlanRelinkResult(
      ok: json['ok'] == true,
      proxyProfile: (data['proxy_profile'] as String?) ?? '540p_h264',
      assetCount: _m21Int(data['asset_count']),
      relinkedCount: _m21Int(data['relinked_count']),
      missingCount: _m21Int(data['missing_count']),
      estimatedBytesSaved: _m21Int(data['estimated_bytes_saved']),
      planItems: _m21MapList(data['plan_items']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String proxyProfile;
  final int assetCount;
  final int relinkedCount;
  final int missingCount;
  final int estimatedBytesSaved;
  final List<Map<String, Object?>> planItems;
  final String? error;
}

Map<String, Object?> _m21Data(Map<String, Object?> json) =>
    (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};

int _m21Int(Object? value, [int fallback = 0]) =>
    value is num ? value.toInt() : fallback;

double _m21Double(Object? value, [double fallback = 0.0]) =>
    value is num ? value.toDouble() : fallback;

List<double> _m21DoubleList(Object? value) {
  if (value is! List<Object?>) {
    return const <double>[];
  }
  return value
      .whereType<num>()
      .map((num n) => n.toDouble())
      .toList(growable: false);
}

List<Map<String, Object?>> _m21MapList(Object? value) {
  if (value is! List<Object?>) {
    return const <Map<String, Object?>>[];
  }
  return value.whereType<Map<String, Object?>>().toList(growable: false);
}
