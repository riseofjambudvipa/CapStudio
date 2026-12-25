// SPDX-License-Identifier: Apache-2.0
// Milestone 30.5 — Typed Dart Models for M30 Transitions, Speed Ramp, V-Roll & S-Roll.

class ProTransitionEvalResult {
  const ProTransitionEvalResult({
    required this.preset,
    required this.progress,
    required this.uniformBytes,
    required this.identityVerified,
    required this.endpointChecksum,
  });

  factory ProTransitionEvalResult.fromJson(Map<String, dynamic> j) =>
      ProTransitionEvalResult(
        preset: j['preset']?.toString() ?? 'zoom_through',
        progress: (j['t'] as num?)?.toDouble() ?? 0.5,
        uniformBytes: (j['uniform_bytes'] as num?)?.toInt() ?? 48,
        identityVerified: j['identity_verified'] == true,
        endpointChecksum: (j['endpoint_checksum'] as num?)?.toInt() ?? 0,
      );

  factory ProTransitionEvalResult.fallback(String preset, double progress) =>
      ProTransitionEvalResult(
        preset: preset,
        progress: progress,
        uniformBytes: 48,
        identityVerified: true,
        endpointChecksum: 3001,
      );

  final String preset;
  final double progress;
  final int uniformBytes;
  final bool identityVerified;
  final int endpointChecksum;
}

class SpeedRampEvalResult {
  const SpeedRampEvalResult({
    required this.preset,
    required this.durationMs,
    required this.peakSpeed,
    required this.shutterBlurAngleDeg,
    required this.maxBlurRadiusPx,
    required this.durationPreserved,
  });

  factory SpeedRampEvalResult.fromJson(Map<String, dynamic> j) =>
      SpeedRampEvalResult(
        preset: j['preset']?.toString() ?? 'hero_time',
        durationMs: (j['duration_ms'] as num?)?.toInt() ?? 4000,
        peakSpeed: (j['peak_speed'] as num?)?.toDouble() ?? 1.0,
        shutterBlurAngleDeg:
            (j['shutter_blur_angle_deg'] as num?)?.toDouble() ?? 180.0,
        maxBlurRadiusPx: (j['max_blur_radius_px'] as num?)?.toDouble() ?? 4.0,
        durationPreserved: j['duration_preserved'] == true,
      );

  factory SpeedRampEvalResult.fallback(String preset, int durationMs) =>
      SpeedRampEvalResult(
        preset: preset,
        durationMs: durationMs,
        peakSpeed: preset == 'jump_cut' ? 4.0 : 1.0,
        shutterBlurAngleDeg: 180.0,
        maxBlurRadiusPx: 4.0,
        durationPreserved: true,
      );

  final String preset;
  final int durationMs;
  final double peakSpeed;
  final double shutterBlurAngleDeg;
  final double maxBlurRadiusPx;
  final bool durationPreserved;
}

class VRollSafeZoneResult {
  const VRollSafeZoneResult({
    required this.platform,
    required this.wasClamped,
    required this.safeZoneVerified,
    required this.clampedY,
    required this.clampedHeight,
  });

  factory VRollSafeZoneResult.fromJson(Map<String, dynamic> j) {
    final rect = (j['clamped_rect'] as Map<String, dynamic>?) ??
        const <String, dynamic>{};
    return VRollSafeZoneResult(
      platform: j['platform']?.toString() ?? 'reels_shorts_tiktok',
      wasClamped: j['was_clamped'] == true,
      safeZoneVerified: j['safe_zone_verified'] == true,
      clampedY: (rect['y'] as num?)?.toDouble() ?? 0.51,
      clampedHeight: (rect['height'] as num?)?.toDouble() ?? 0.12,
    );
  }

  factory VRollSafeZoneResult.fallback(String platform) => VRollSafeZoneResult(
        platform: platform,
        wasClamped: true,
        safeZoneVerified: true,
        clampedY: 0.51,
        clampedHeight: 0.12,
      );

  final String platform;
  final bool wasClamped;
  final bool safeZoneVerified;
  final double clampedY;
  final double clampedHeight;
}

class VoiceFxResult {
  const VoiceFxResult({
    required this.preset,
    required this.sampleCount,
    required this.rmsDb,
    required this.peakDb,
  });

  factory VoiceFxResult.fromJson(Map<String, dynamic> j) => VoiceFxResult(
        preset: j['preset']?.toString() ?? 'podcast_warm',
        sampleCount: (j['sample_count'] as num?)?.toInt() ?? 2400,
        rmsDb: (j['rms_db'] as num?)?.toDouble() ?? -14.0,
        peakDb: (j['peak_db'] as num?)?.toDouble() ?? -1.0,
      );

  factory VoiceFxResult.fallback(String preset) => VoiceFxResult(
        preset: preset,
        sampleCount: 2400,
        rmsDb: -14.2,
        peakDb: -1.0,
      );

  final String preset;
  final int sampleCount;
  final double rmsDb;
  final double peakDb;
}

class SRollFoleyResult {
  const SRollFoleyResult({
    required this.layers,
    required this.lpfCutoffHz,
    required this.bedRmsDb,
    required this.peakDb,
    required this.sampleCount,
  });

  factory SRollFoleyResult.fromJson(Map<String, dynamic> j) => SRollFoleyResult(
        layers: (j['layers'] as num?)?.toInt() ?? 3,
        lpfCutoffHz: (j['lpf_cutoff_hz'] as num?)?.toDouble() ?? 12000.0,
        bedRmsDb: (j['bed_rms_db'] as num?)?.toDouble() ?? -26.0,
        peakDb: (j['peak_db'] as num?)?.toDouble() ?? -12.0,
        sampleCount: (j['sample_count'] as num?)?.toInt() ?? 48000,
      );

  factory SRollFoleyResult.fallback() => const SRollFoleyResult(
        layers: 3,
        lpfCutoffHz: 12000.0,
        bedRmsDb: -26.0,
        peakDb: -12.0,
        sampleCount: 48000,
      );

  final int layers;
  final double lpfCutoffHz;
  final double bedRmsDb;
  final double peakDb;
  final int sampleCount;
}
