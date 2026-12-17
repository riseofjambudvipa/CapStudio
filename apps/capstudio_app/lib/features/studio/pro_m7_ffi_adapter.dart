// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_models.dart';
import 'pro_m7_painters.dart';

/// Live Rust FFI telemetry for the Curves tab.
class ProM7CurveTelemetry {
  const ProM7CurveTelemetry({
    required this.usedNativeFfi,
    required this.midpointValue,
    required this.statusLabel,
  });

  final bool usedNativeFfi;
  final double midpointValue;
  final String statusLabel;
}

/// Live Rust FFI telemetry for the LUT & WGSL Transitions tab.
class ProM7LutFxTelemetry {
  const ProM7LutFxTelemetry({
    required this.usedNativeFfi,
    required this.validatedTitle,
    required this.transitionCount,
    required this.activeWgslBytes,
    required this.fitsMobileVram,
    required this.statusLabel,
  });

  final bool usedNativeFfi;
  final String validatedTitle;
  final int transitionCount;
  final int activeWgslBytes;
  final bool fitsMobileVram;
  final String statusLabel;
}

/// Live Rust FFI telemetry for the EBU R128 Audio Mastering tab.
class ProM7AudioTelemetry {
  const ProM7AudioTelemetry({
    required this.usedNativeFfi,
    required this.targetLufs,
    required this.statusLabel,
  });

  final bool usedNativeFfi;
  final double targetLufs;
  final String statusLabel;
}

/// Live Rust FFI telemetry for the 9:16 Smart Auto-Reframe tab.
class ProM7ReframeTelemetry {
  const ProM7ReframeTelemetry({
    required this.usedNativeFfi,
    required this.cropWidth,
    required this.cropHeight,
    required this.normalizedCenterX,
    required this.statusLabel,
  });

  final bool usedNativeFfi;
  final int cropWidth;
  final int cropHeight;
  final double normalizedCenterX;
  final String statusLabel;
}

/// Adapter wiring ProM7Inspector tabs to live Rust C-ABI FFI endpoints.
class ProM7FfiAdapter {
  const ProM7FfiAdapter(this.engineService);

  final CapStudioEngineService? engineService;

  bool get isNativeReady =>
      engineService != null && engineService!.isNativeLoaded;

  ProM7CurveTelemetry evalCurve(ProM7CurvePreset preset, double tension) {
    if (!isNativeReady) {
      return const ProM7CurveTelemetry(
        usedNativeFfi: false,
        midpointValue: 0.5,
        statusLabel: 'Offline curve preview',
      );
    }
    try {
      final double clamped = tension.clamp(0.1, 1.0);
      final Map<String, Object?> easing = preset.isSpring
          ? <String, Object?>{
              'Spring': <String, Object?>{
                'stiffness': preset.k * (0.6 + clamped * 0.8),
                'damping': preset.c,
                'mass': 1.0,
                'initial_velocity': 0.0,
              },
            }
          : <String, Object?>{
              'CubicBezier': <String, Object?>{
                'x1': (0.1 + clamped * 0.35).clamp(0.0, 1.0),
                'y1': preset.y1,
                'x2': (0.9 - clamped * 0.35).clamp(0.0, 1.0),
                'y2': preset.y2,
              },
            };
      final Map<String, Object?> resp = engineService!.evalKeyframeCurve(
        <String, Object?>{
          'keyframes': <Map<String, Object?>>[
            <String, Object?>{
              'time': const <String, Object?>{'num': 0, 'den': 1},
              'value': 0.0,
              'easing': easing,
            },
            <String, Object?>{
              'time': const <String, Object?>{'num': 1, 'den': 1},
              'value': 1.0,
              'easing': 'Hold',
            },
          ],
          'sample_times': const <Map<String, Object?>>[
            <String, Object?>{'num': 0, 'den': 1},
            <String, Object?>{'num': 1, 'den': 2},
            <String, Object?>{'num': 1, 'den': 1},
          ],
        },
      );
      if (resp['ok'] == true) {
        final List<Object?> samples =
            (resp['samples'] as List<Object?>?) ?? const <Object?>[];
        final double mid = samples.length >= 2 && samples[1] is num
            ? (samples[1]! as num).toDouble()
            : 0.5;
        return ProM7CurveTelemetry(
          usedNativeFfi: true,
          midpointValue: mid,
          statusLabel:
              'Rust FFI · mid ${mid.toStringAsFixed(2)} (${resp['keyframe_count'] ?? 2} kf)',
        );
      }
    } catch (_) {
      // Fail closed to offline preview below.
    }
    return const ProM7CurveTelemetry(
      usedNativeFfi: false,
      midpointValue: 0.5,
      statusLabel: 'Offline curve preview',
    );
  }

  CubeLutValidationResult validateCustomCubeLut(String cubeText) {
    if (!isNativeReady) {
      return const CubeLutValidationResult(
        ok: false,
        error: 'Native Rust FFI engine not initialized',
      );
    }
    return engineService!.applyLutPreview(cubeText);
  }

  ProM7LutFxTelemetry evaluateLutAndTransitions({
    required String lutTitle,
    required double intensity,
    required String transitionId,
  }) {
    if (!isNativeReady) {
      return ProM7LutFxTelemetry(
        usedNativeFfi: false,
        validatedTitle: lutTitle,
        transitionCount: 4,
        activeWgslBytes: 0,
        fitsMobileVram: true,
        statusLabel: 'Offline LUT/WGSL preview',
      );
    }
    try {
      final CubeLutValidationResult lut =
          engineService!.applyLutPreview(_buildCubeLut(lutTitle, intensity));
      final List<GpuTransitionDescriptor> transitions =
          engineService!.listGpuTransitions();
      int wgslBytes = 0;
      for (final GpuTransitionDescriptor t in transitions) {
        if (t.shaderId.endsWith(transitionId) || t.shaderId == transitionId) {
          wgslBytes = t.wgslBytes;
          break;
        }
      }
      if (lut.ok) {
        final String vramTag = lut.fitsMobileVramBudget ? 'Mobile VRAM OK' : 'Desktop VRAM';
        return ProM7LutFxTelemetry(
          usedNativeFfi: true,
          validatedTitle: lut.title ?? lutTitle,
          transitionCount: transitions.length,
          activeWgslBytes: wgslBytes,
          fitsMobileVram: lut.fitsMobileVramBudget,
          statusLabel:
              'Rust FFI · ${transitions.length} WGSL (${wgslBytes}B) · $vramTag',
        );
      }
    } catch (_) {
      // Fail closed to offline preview below.
    }
    return ProM7LutFxTelemetry(
      usedNativeFfi: false,
      validatedTitle: lutTitle,
      transitionCount: 4,
      activeWgslBytes: 0,
      fitsMobileVram: true,
      statusLabel: 'Offline LUT/WGSL preview',
    );
  }

  ProM7AudioTelemetry previewAudioMastering({
    required int lufsTarget,
    required double duckingDb,
  }) {
    if (!isNativeReady) {
      return ProM7AudioTelemetry(
        usedNativeFfi: false,
        targetLufs: lufsTarget.toDouble(),
        statusLabel: 'Offline audio preview',
      );
    }
    try {
      final String targetName = switch (lufsTarget) {
        -16 => 'Podcast',
        -23 => 'BroadcastEbuR128',
        _ => 'YouTubeTikTokReels',
      };
      final Map<String, Object?> resp = engineService!.masterAudioPreview(
        <String, Object?>{
          'target': targetName,
          'sample_rate': 48000,
          'channels': 2,
          'ducking': <String, Object?>{
            'threshold_dbfs': -30.0,
            'duck_depth_db': duckingDb.clamp(-24.0, -0.5),
            'lookahead_ms': 15.0,
            'attack_ms': 20.0,
            'hold_ms': 150.0,
            'release_ms': 300.0,
            'enable_voice_band_carve': true,
          },
        },
      );
      if (resp['ok'] == true) {
        final double target =
            (resp['target_lufs'] as num?)?.toDouble() ?? lufsTarget.toDouble();
        return ProM7AudioTelemetry(
          usedNativeFfi: true,
          targetLufs: target,
          statusLabel:
              'Rust FFI · ${target.toStringAsFixed(1)} LUFS · duck ${duckingDb.toStringAsFixed(0)} dB',
        );
      }
    } catch (_) {
      // Fail closed to offline preview below.
    }
    return ProM7AudioTelemetry(
      usedNativeFfi: false,
      targetLufs: lufsTarget.toDouble(),
      statusLabel: 'Offline audio preview',
    );
  }

  ProM7ReframeTelemetry previewAutoReframe({
    required bool enabled,
    required double smoothness,
    required bool shotSnap,
  }) {
    final double fallbackCx = 0.5 + ((smoothness - 0.5) * 0.25);
    if (!isNativeReady || !enabled) {
      return ProM7ReframeTelemetry(
        usedNativeFfi: false,
        cropWidth: 608,
        cropHeight: 1080,
        normalizedCenterX: fallbackCx,
        statusLabel: enabled ? 'Offline reframe preview' : 'Auto-Reframe bypassed',
      );
    }
    try {
      final double minCutoff = (2.1 - smoothness.clamp(0.1, 1.0) * 1.6).clamp(0.2, 2.0);
      final Map<String, Object?> resp = engineService!.autoReframePreview(
        <String, Object?>{
          'config': <String, Object?>{
            'frame_width': 1920,
            'frame_height': 1080,
            'min_cutoff_hz': minCutoff,
            'beta': 0.005,
            'd_cutoff_hz': 1.0,
            'deadzone_px': 14.0,
            'shot_snap_ratio': shotSnap ? 0.35 : 0.95,
            'min_confidence': 0.25,
          },
          'dt_seconds': 0.0333333,
          'frames': const <Map<String, Object?>>[
            <String, Object?>{
              'detection': <String, Object?>{
                'x': 760.0,
                'y': 180.0,
                'width': 320.0,
                'height': 420.0,
                'confidence': 0.94,
              },
            },
          ],
        },
      );
      if (resp['ok'] == true) {
        final int w = (resp['crop_width'] as num?)?.toInt() ?? 608;
        final int h = (resp['crop_height'] as num?)?.toInt() ?? 1080;
        double cx = fallbackCx;
        final List<Object?> crops =
            (resp['crops'] as List<Object?>?) ?? const <Object?>[];
        if (crops.isNotEmpty && crops.first is Map<Object?, Object?>) {
          final Map<Object?, Object?> first = crops.first! as Map<Object?, Object?>;
          final double? x = (first['x'] as num?)?.toDouble();
          if (x != null) {
            cx = ((x + w / 2.0) / 1920.0).clamp(0.15, 0.85);
          }
        }
        return ProM7ReframeTelemetry(
          usedNativeFfi: true,
          cropWidth: w,
          cropHeight: h,
          normalizedCenterX: cx,
          statusLabel: 'Rust FFI · ${w}x$h 9:16 crop (cx=${cx.toStringAsFixed(2)})',
        );
      }
    } catch (_) {
      // Fail closed to offline preview below.
    }
    return ProM7ReframeTelemetry(
      usedNativeFfi: false,
      cropWidth: 608,
      cropHeight: 1080,
      normalizedCenterX: fallbackCx,
      statusLabel: 'Offline reframe preview',
    );
  }

  static String _buildCubeLut(String title, double intensity) {
    final String safeTitle = title.replaceAll('"', '');
    final double hi = (0.75 + intensity.clamp(0.0, 1.0) * 0.25).clamp(0.0, 1.0);
    final String h = hi.toStringAsFixed(4);
    return '''
TITLE "$safeTitle"
LUT_3D_SIZE 2
0.0000 0.0000 0.0000
$h 0.0000 0.0000
0.0000 $h 0.0000
$h $h 0.0000
0.0000 0.0000 $h
$h 0.0000 $h
0.0000 $h $h
$h $h $h
''';
  }
}
