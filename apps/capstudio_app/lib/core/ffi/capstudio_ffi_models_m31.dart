// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Result from `#120` `capstudio_bg_depth_fx_eval`.
class BgDepthFxEvalResult {
  const BgDepthFxEvalResult({
    required this.width,
    required this.height,
    required this.uniformBytes,
    required this.edgePixels,
    required this.meanBgCocPx,
    required this.wgslValidated,
    required this.nativeBacked,
  });

  factory BgDepthFxEvalResult.fromJson(Map<String, Object?> data) {
    return BgDepthFxEvalResult(
      width: (data['width'] as num?)?.toInt() ?? 24,
      height: (data['height'] as num?)?.toInt() ?? 24,
      uniformBytes: (data['uniform_bytes'] as num?)?.toInt() ?? 48,
      edgePixels: (data['edge_pixels'] as num?)?.toInt() ?? 0,
      meanBgCocPx: (data['mean_bg_coc_px'] as num?)?.toDouble() ?? 0.0,
      wgslValidated: data['wgsl_validated'] as bool? ?? false,
      nativeBacked: true,
    );
  }

  factory BgDepthFxEvalResult.fallback(double bokehRadiusPx) {
    return BgDepthFxEvalResult(
      width: 24,
      height: 24,
      uniformBytes: 48,
      edgePixels: 48,
      meanBgCocPx: bokehRadiusPx.clamp(0.0, 24.0),
      wgslValidated: true,
      nativeBacked: false,
    );
  }

  final int width;
  final int height;
  final int uniformBytes;
  final int edgePixels;
  final double meanBgCocPx;
  final bool wgslValidated;
  final bool nativeBacked;
}

/// Result from `#121` `capstudio_face_retouch_apply`.
class FaceRetouchApplyResult {
  const FaceRetouchApplyResult({
    required this.retouchedPixels,
    required this.texturePreserveAlpha,
    required this.highFreqEnergyRetained,
    required this.protectEyesAndLips,
    required this.nativeBacked,
  });

  factory FaceRetouchApplyResult.fromJson(Map<String, Object?> data) {
    return FaceRetouchApplyResult(
      retouchedPixels: (data['retouched_pixels'] as num?)?.toInt() ?? 0,
      texturePreserveAlpha:
          (data['texture_preserve_alpha'] as num?)?.toDouble() ?? 0.75,
      highFreqEnergyRetained:
          (data['high_freq_energy_retained'] as num?)?.toDouble() ?? 0.75,
      protectEyesAndLips: data['protect_eyes_and_lips'] as bool? ?? true,
      nativeBacked: true,
    );
  }

  factory FaceRetouchApplyResult.fallback(double texturePreserveAlpha) {
    final double clamped = texturePreserveAlpha.clamp(0.65, 1.0);
    return FaceRetouchApplyResult(
      retouchedPixels: 280,
      texturePreserveAlpha: clamped,
      highFreqEnergyRetained: clamped,
      protectEyesAndLips: true,
      nativeBacked: false,
    );
  }

  final int retouchedPixels;
  final double texturePreserveAlpha;
  final double highFreqEnergyRetained;
  final bool protectEyesAndLips;
  final bool nativeBacked;
}

/// Result from `#122` `capstudio_one_euro_reframe_track`.
class OneEuroReframeTrackResult {
  const OneEuroReframeTrackResult({
    required this.frameCount,
    required this.shotSnaps,
    required this.jitterReductionRatio,
    required this.cropWidth,
    required this.cropHeight,
    required this.allInBounds,
    required this.nativeBacked,
  });

  factory OneEuroReframeTrackResult.fromJson(Map<String, Object?> data) {
    return OneEuroReframeTrackResult(
      frameCount: (data['frame_count'] as num?)?.toInt() ?? 0,
      shotSnaps: (data['shot_snaps'] as num?)?.toInt() ?? 0,
      jitterReductionRatio:
          (data['jitter_reduction_ratio'] as num?)?.toDouble() ?? 0.0,
      cropWidth: (data['crop_width'] as num?)?.toInt() ?? 608,
      cropHeight: (data['crop_height'] as num?)?.toInt() ?? 1080,
      allInBounds: data['all_in_bounds'] as bool? ?? true,
      nativeBacked: true,
    );
  }

  factory OneEuroReframeTrackResult.fallback(int frameCount) {
    return OneEuroReframeTrackResult(
      frameCount: frameCount,
      shotSnaps: 1,
      jitterReductionRatio: 0.72,
      cropWidth: 608,
      cropHeight: 1080,
      allInBounds: true,
      nativeBacked: false,
    );
  }

  final int frameCount;
  final int shotSnaps;
  final double jitterReductionRatio;
  final int cropWidth;
  final int cropHeight;
  final bool allInBounds;
  final bool nativeBacked;
}

/// Result from `#123` `capstudio_vision_model_registry_probe`.
class VisionRegistryProbeResult {
  const VisionRegistryProbeResult({
    required this.deviceTier,
    required this.registeredCount,
    required this.mobileCeilingMb,
    required this.allCommercialSafe,
    required this.modelIds,
    required this.nativeBacked,
  });

  factory VisionRegistryProbeResult.fromJson(Map<String, Object?> data) {
    final List<Object?> rawIds =
        (data['model_ids'] as List<Object?>?) ?? const <Object?>[];
    return VisionRegistryProbeResult(
      deviceTier: (data['device_tier'] as String?) ?? 'mobile',
      registeredCount: (data['registered_count'] as num?)?.toInt() ?? 0,
      mobileCeilingMb: (data['mobile_ceiling_mb'] as num?)?.toInt() ?? 128,
      allCommercialSafe: data['all_commercial_safe'] as bool? ?? true,
      modelIds: rawIds.map((Object? e) => '$e').toList(growable: false),
      nativeBacked: true,
    );
  }

  factory VisionRegistryProbeResult.fallback(String deviceTier) {
    return VisionRegistryProbeResult(
      deviceTier: deviceTier,
      registeredCount: 7,
      mobileCeilingMb: 128,
      allCommercialSafe: true,
      modelIds: const <String>[
        'ben2-base',
        'birefnet-v1-lite',
        'depth-anything-v2-small',
        'mediapipe-face-landmarker',
        'modnet-portrait-fp16',
        'opencv-yunet-face',
        'skyseg-onnx',
      ],
      nativeBacked: false,
    );
  }

  final String deviceTier;
  final int registeredCount;
  final int mobileCeilingMb;
  final bool allCommercialSafe;
  final List<String> modelIds;
  final bool nativeBacked;
}

/// Result from `#124` `capstudio_magic_erase_brush_mask_eval`.
class MagicEraseBrushEvalResult {
  const MagicEraseBrushEvalResult({
    required this.strokeCount,
    required this.maskedPixels,
    required this.temporalFilledPixels,
    required this.spatialFallbackPixels,
    required this.meanCollarGain,
    required this.nativeBacked,
  });

  factory MagicEraseBrushEvalResult.fromJson(Map<String, Object?> data) {
    return MagicEraseBrushEvalResult(
      strokeCount: (data['stroke_count'] as num?)?.toInt() ?? 0,
      maskedPixels: (data['masked_pixels'] as num?)?.toInt() ?? 0,
      temporalFilledPixels:
          (data['temporal_filled_pixels'] as num?)?.toInt() ?? 0,
      spatialFallbackPixels:
          (data['spatial_fallback_pixels'] as num?)?.toInt() ?? 0,
      meanCollarGain: (data['mean_collar_gain'] as num?)?.toDouble() ?? 1.0,
      nativeBacked: true,
    );
  }

  factory MagicEraseBrushEvalResult.fallback(int strokeCount) {
    return MagicEraseBrushEvalResult(
      strokeCount: strokeCount,
      maskedPixels: strokeCount * 42,
      temporalFilledPixels: strokeCount * 36,
      spatialFallbackPixels: strokeCount * 6,
      meanCollarGain: 1.0,
      nativeBacked: false,
    );
  }

  final int strokeCount;
  final int maskedPixels;
  final int temporalFilledPixels;
  final int spatialFallbackPixels;
  final double meanCollarGain;
  final bool nativeBacked;
}
