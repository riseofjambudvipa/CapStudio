// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 lens distortion, guided matte, phase vocoder, reconform diff, and BWF/iXML C-ABI FFI endpoints (`#87–#91`).
class LensDistortionFfiResult {
  const LensDistortionFfiResult({
    required this.ok,
    this.wgslValidated = false,
    this.width = 0,
    this.height = 0,
    this.mode = '',
    this.effectiveZoom = 1.0,
    this.maxRoundtripError = 0.0,
    this.outOfBoundsPixels = 0,
    this.validPixelRatio = 0.0,
    this.autoCropApplied = false,
    this.error,
  });

  factory LensDistortionFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m24Data(json);
    return LensDistortionFfiResult(
      ok: json['ok'] == true,
      wgslValidated: d['wgsl_validated'] == true,
      width: _m24Int(d['width']),
      height: _m24Int(d['height']),
      mode: _m24Str(d['mode']),
      effectiveZoom: _m24Double(d['effective_zoom'], fallback: 1.0),
      maxRoundtripError: _m24Double(d['max_roundtrip_error']),
      outOfBoundsPixels: _m24Int(d['out_of_bounds_pixels']),
      validPixelRatio: _m24Double(d['valid_pixel_ratio']),
      autoCropApplied: d['auto_crop_applied'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final bool wgslValidated;
  final int width;
  final int height;
  final String mode;
  final double effectiveZoom;
  final double maxRoundtripError;
  final int outOfBoundsPixels;
  final double validPixelRatio;
  final bool autoCropApplied;
  final String? error;
}

class GuidedMatteFfiResult {
  const GuidedMatteFfiResult({
    required this.ok,
    this.width = 0,
    this.height = 0,
    this.radius = 0,
    this.eps = 0.0,
    this.guidanceMode = '',
    this.meanAlphaBefore = 0.0,
    this.meanAlphaAfter = 0.0,
    this.meanAbsDelta = 0.0,
    this.softEdgeRatio = 0.0,
    this.error,
  });

  factory GuidedMatteFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m24Data(json);
    return GuidedMatteFfiResult(
      ok: json['ok'] == true,
      width: _m24Int(d['width']),
      height: _m24Int(d['height']),
      radius: _m24Int(d['radius']),
      eps: _m24Double(d['eps']),
      guidanceMode: _m24Str(d['guidance_mode']),
      meanAlphaBefore: _m24Double(d['mean_alpha_before']),
      meanAlphaAfter: _m24Double(d['mean_alpha_after']),
      meanAbsDelta: _m24Double(d['mean_abs_delta']),
      softEdgeRatio: _m24Double(d['soft_edge_ratio']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int width;
  final int height;
  final int radius;
  final double eps;
  final String guidanceMode;
  final double meanAlphaBefore;
  final double meanAlphaAfter;
  final double meanAbsDelta;
  final double softEdgeRatio;
  final String? error;
}

class PhaseVocoderFfiResult {
  const PhaseVocoderFfiResult({
    required this.ok,
    this.inputLen = 0,
    this.outputLen = 0,
    this.targetLen = 0,
    this.fftSize = 0,
    this.stftFramesProcessed = 0,
    this.transientResets = 0,
    this.inputPeakAbs = 0.0,
    this.outputPeakAbs = 0.0,
    this.peakClamped = false,
    this.error,
  });

  factory PhaseVocoderFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m24Data(json);
    return PhaseVocoderFfiResult(
      ok: json['ok'] == true,
      inputLen: _m24Int(d['input_len']),
      outputLen: _m24Int(d['output_len']),
      targetLen: _m24Int(d['target_len']),
      fftSize: _m24Int(d['fft_size']),
      stftFramesProcessed: _m24Int(d['stft_frames_processed']),
      transientResets: _m24Int(d['transient_resets']),
      inputPeakAbs: _m24Double(d['input_peak_abs']),
      outputPeakAbs: _m24Double(d['output_peak_abs']),
      peakClamped: d['peak_clamped'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int inputLen;
  final int outputLen;
  final int targetLen;
  final int fftSize;
  final int stftFramesProcessed;
  final int transientResets;
  final double inputPeakAbs;
  final double outputPeakAbs;
  final bool peakClamped;
  final String? error;
}

class ReconformDiffFfiResult {
  const ReconformDiffFfiResult({
    required this.ok,
    this.myersDistance = 0,
    this.oldDuration = 0,
    this.newDuration = 0,
    this.netFrameDelta = 0,
    this.frameConservationOk = false,
    this.eventCount = 0,
    this.changedEvents = 0,
    this.error,
  });

  factory ReconformDiffFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m24Data(json);
    return ReconformDiffFfiResult(
      ok: json['ok'] == true,
      myersDistance: _m24Int(d['myers_distance']),
      oldDuration: _m24Int(d['old_duration']),
      newDuration: _m24Int(d['new_duration']),
      netFrameDelta: _m24Int(d['net_frame_delta']),
      frameConservationOk: d['frame_conservation_ok'] == true,
      eventCount: _m24Int(d['event_count']),
      changedEvents: _m24Int(d['changed_events']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int myersDistance;
  final int oldDuration;
  final int newDuration;
  final int netFrameDelta;
  final bool frameConservationOk;
  final int eventCount;
  final int changedEvents;
  final String? error;
}

class BwfIxmlMetaFfiResult {
  const BwfIxmlMetaFfiResult({
    required this.ok,
    this.bextVersion = 0,
    this.timeReference = 0,
    this.loudnessValue = 0,
    this.scene = '',
    this.take = '',
    this.trackCount = 0,
    this.chunkCount = 0,
    this.totalBytes = 0,
    this.roundtripOk = false,
    this.error,
  });

  factory BwfIxmlMetaFfiResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m24Data(json);
    return BwfIxmlMetaFfiResult(
      ok: json['ok'] == true,
      bextVersion: _m24Int(d['bext_version']),
      timeReference: _m24Int(d['time_reference']),
      loudnessValue: _m24Int(d['loudness_value']),
      scene: _m24Str(d['scene']),
      take: _m24Str(d['take']),
      trackCount: _m24Int(d['track_count']),
      chunkCount: _m24Int(d['chunk_count']),
      totalBytes: _m24Int(d['total_bytes']),
      roundtripOk: d['roundtrip_ok'] == true,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int bextVersion;
  final int timeReference;
  final int loudnessValue;
  final String scene;
  final String take;
  final int trackCount;
  final int chunkCount;
  final int totalBytes;
  final bool roundtripOk;
  final String? error;
}

Map<String, Object?> _m24Data(Map<String, Object?> json) =>
    json['data'] is Map<String, Object?>
        ? json['data']! as Map<String, Object?>
        : const <String, Object?>{};

String _m24Str(Object? v) => v is String ? v : '';
int _m24Int(Object? v) => v is num ? v.toInt() : 0;
double _m24Double(Object? v, {double fallback = 0.0}) =>
    v is num ? v.toDouble() : fallback;
