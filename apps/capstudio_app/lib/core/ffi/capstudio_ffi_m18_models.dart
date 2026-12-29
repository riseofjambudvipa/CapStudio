// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 8 core pro pipeline (time remap, HSL, EQ, track, VFX, C2PA, conform, WASM) C-ABI FFI endpoints.
class TimeRemapPlanResult {
  const TimeRemapPlanResult({
    required this.ok,
    this.mode = '',
    this.fps = 0.0,
    this.totalOutputS = 0.0,
    this.totalSourceS = 0.0,
    this.sampleCount = 0,
    this.audioSegmentCount = 0,
    this.error,
  });

  factory TimeRemapPlanResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    final List<Object?> audio =
        (data['audio_segments'] as List<Object?>?) ?? const <Object?>[];
    return TimeRemapPlanResult(
      ok: json['ok'] == true,
      mode: (data['mode'] as String?) ?? '',
      fps: _m18Double(data['fps']),
      totalOutputS: _m18Double(data['total_output_s']),
      totalSourceS: _m18Double(data['total_source_s']),
      sampleCount: _m18Int(data['sample_count']),
      audioSegmentCount: audio.length,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String mode;
  final double fps;
  final double totalOutputS;
  final double totalSourceS;
  final int sampleCount;
  final int audioSegmentCount;
  final String? error;
}

class HslPowerWindowResult {
  const HslPowerWindowResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.qualifiedPixelRatio = 0.0,
    this.meanMatte = 0.0,
    this.wgslValidated = false,
    this.outputRgbaLen = 0,
    this.error,
  });

  factory HslPowerWindowResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    return HslPowerWindowResult(
      ok: json['ok'] == true,
      width: _m18Int(data['width']),
      height: _m18Int(data['height']),
      qualifiedPixelRatio: _m18Double(data['qualified_pixel_ratio']),
      meanMatte: _m18Double(data['mean_matte']),
      wgslValidated: data['wgsl_validated'] == true,
      outputRgbaLen: _m18Int(data['output_rgba_len']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final double qualifiedPixelRatio;
  final double meanMatte;
  final bool wgslValidated;
  final int outputRgbaLen;
  final String? error;
}

class AudioEqDeEsserResult {
  const AudioEqDeEsserResult({
    required this.ok,
    this.peakInDbfs = -120.0,
    this.peakOutDbfs = -120.0,
    this.maxDeEsserReductionDb = 0.0,
    this.matchedGainDb = 0.0,
    this.processedSampleCount = 0,
    this.error,
  });

  factory AudioEqDeEsserResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    return AudioEqDeEsserResult(
      ok: json['ok'] == true,
      peakInDbfs: _m18Double(data['peak_in_dbfs']),
      peakOutDbfs: _m18Double(data['peak_out_dbfs']),
      maxDeEsserReductionDb: _m18Double(data['max_deesser_reduction_db']),
      matchedGainDb: _m18Double(data['matched_gain_db']),
      processedSampleCount: _m18Int(data['processed_sample_count']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final double peakInDbfs;
  final double peakOutDbfs;
  final double maxDeEsserReductionDb;
  final double matchedGainDb;
  final int processedSampleCount;
  final String? error;
}

class MotionTrack2dResult {
  const MotionTrack2dResult({
    required this.ok,
    this.mode = '',
    this.occludedCount = 0,
    this.meanConfidence = 0.0,
    this.frameCount = 0,
    this.error,
  });

  factory MotionTrack2dResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    return MotionTrack2dResult(
      ok: json['ok'] == true,
      mode: (data['mode'] as String?) ?? '',
      occludedCount: _m18Int(data['occluded_count']),
      meanConfidence: _m18Double(data['mean_confidence']),
      frameCount: _m18Int(data['frame_count']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String mode;
  final int occludedCount;
  final double meanConfidence;
  final int frameCount;
  final String? error;
}

class VfxStabilizeResult {
  const VfxStabilizeResult({
    required this.ok,
    this.recommendedZoomScale = 1.0,
    this.peakCropRatio = 0.0,
    this.correctionCount = 0,
    this.error,
  });

  factory VfxStabilizeResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    final List<Object?> corrections =
        (data['corrections'] as List<Object?>?) ?? const <Object?>[];
    return VfxStabilizeResult(
      ok: json['ok'] == true,
      recommendedZoomScale: _m18Double(data['recommended_zoom_scale']),
      peakCropRatio: _m18Double(data['peak_crop_ratio']),
      correctionCount: corrections.length,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final double recommendedZoomScale;
  final double peakCropRatio;
  final int correctionCount;
  final String? error;
}

class C2paSignVerifyResult {
  const C2paSignVerifyResult({
    required this.ok,
    this.valid = false,
    this.specVersion = '',
    this.hashedBoxCount = 0,
    this.signerKeyFingerprint = '',
    this.signatureAlg = '',
    this.signedBmffBytes = 0,
    this.error,
  });

  factory C2paSignVerifyResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    final Map<String, Object?> verification =
        (data['verification'] as Map<String, Object?>?) ??
        const <String, Object?>{};
    return C2paSignVerifyResult(
      ok: json['ok'] == true,
      valid: verification['valid'] == true,
      specVersion: (verification['spec_version'] as String?) ?? '',
      hashedBoxCount: _m18Int(verification['hashed_box_count']),
      signerKeyFingerprint:
          (verification['signer_key_fingerprint'] as String?) ?? '',
      signatureAlg: (data['signature_alg'] as String?) ?? '',
      signedBmffBytes: _m18Int(data['signed_bmff_bytes']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final bool valid;
  final String specVersion;
  final int hashedBoxCount;
  final String signerKeyFingerprint;
  final String signatureAlg;
  final int signedBmffBytes;
  final String? error;
}

class InterchangeConformResult {
  const InterchangeConformResult({
    required this.ok,
    this.format = '',
    this.lossless = false,
    this.roundtripClipName,
    this.outputBytes = 0,
    this.output = '',
    this.error,
  });

  factory InterchangeConformResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    return InterchangeConformResult(
      ok: json['ok'] == true,
      format: (data['format'] as String?) ?? '',
      lossless: data['lossless'] == true,
      roundtripClipName: data['roundtrip_clip_name'] as String?,
      outputBytes: _m18Int(data['output_bytes']),
      output: (data['output'] as String?) ?? '',
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String format;
  final bool lossless;
  final String? roundtripClipName;
  final int outputBytes;
  final String output;
  final String? error;
}

class WasmDryRunResult {
  const WasmDryRunResult({
    required this.ok,
    this.pluginId = '',
    this.exportName = '',
    this.returnValue = 0,
    this.fuelConsumed = 0,
    this.fuelRemaining = 0,
    this.error,
  });

  factory WasmDryRunResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _m18Data(json);
    return WasmDryRunResult(
      ok: json['ok'] == true,
      pluginId: (data['plugin_id'] as String?) ?? '',
      exportName: (data['export_name'] as String?) ?? '',
      returnValue: _m18Int(data['return_value']),
      fuelConsumed: _m18Int(data['fuel_consumed']),
      fuelRemaining: _m18Int(data['fuel_remaining']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String pluginId;
  final String exportName;
  final int returnValue;
  final int fuelConsumed;
  final int fuelRemaining;
  final String? error;
}

Map<String, Object?> _m18Data(Map<String, Object?> json) =>
    (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};

int _m18Int(Object? value) => value is num ? value.toInt() : 0;

double _m18Double(Object? value) => value is num ? value.toDouble() : 0.0;
