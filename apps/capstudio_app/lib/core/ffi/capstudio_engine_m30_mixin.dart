// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m30.dart';
import 'capstudio_ffi_models_m30.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m30.dart';
export 'capstudio_ffi_models_m30.dart';

/// Mixin exposing the 5 transitions, speed ramp, V-Roll safe-zone, voice FX, and S-Roll foley C-ABI FFI endpoints (`#115–#119`)
/// on [CapStudioEngineService] with deterministic offline fallback.
mixin CapStudioEngineM30Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m30CoreBindings;
  CapStudioFfiBindingsM30? _m30Bindings;
  CapStudioFfiMarshaler? _m30Marshaler;
  String? _m30BoundPath;

  /// `#115` Evaluates an M30.1 pro linear-light GPU transition preset.
  ProTransitionEvalResult evaluateProTransition({
    String preset = 'zoom_through',
    double progress = 0.5,
  }) {
    if (!isNativeLoaded) {
      return ProTransitionEvalResult.fallback(preset, progress);
    }
    try {
      return ProTransitionEvalResult.fromJson(
        _callM30Json(
          (CapStudioFfiBindingsM30 b) => b.proTransitionEval,
          <String, Object?>{'preset': preset, 't': progress},
        ),
      );
    } catch (_) {
      return ProTransitionEvalResult.fallback(preset, progress);
    }
  }

  /// `#116` Evaluates an M30.2 speed-ramp preset and shutter-blur coupling.
  SpeedRampEvalResult evaluateSpeedRamp({
    String preset = 'hero_time',
    int durationMs = 4000,
    double fps = 30.0,
  }) {
    if (!isNativeLoaded) {
      return SpeedRampEvalResult.fallback(preset, durationMs);
    }
    try {
      return SpeedRampEvalResult.fromJson(
        _callM30Json(
          (CapStudioFfiBindingsM30 b) => b.speedRampEval,
          <String, Object?>{
            'preset': preset,
            'duration_ms': durationMs,
            'fps': fps,
          },
        ),
      );
    } catch (_) {
      return SpeedRampEvalResult.fallback(preset, durationMs);
    }
  }

  /// `#117` Clamps a 9:16 V-Roll overlay rect to the cross-platform safe zone.
  VRollSafeZoneResult validateVRollSafeZone({
    double x = 0.08,
    double y = 0.72,
    double width = 0.84,
    double height = 0.16,
    String platform = 'reels_shorts_tiktok',
  }) {
    if (!isNativeLoaded) {
      return VRollSafeZoneResult.fallback(platform);
    }
    try {
      return VRollSafeZoneResult.fromJson(
        _callM30Json(
          (CapStudioFfiBindingsM30 b) => b.vrollSafeZoneLayout,
          <String, Object?>{
            'x': x,
            'y': y,
            'width': width,
            'height': height,
            'platform': platform,
          },
        ),
      );
    } catch (_) {
      return VRollSafeZoneResult.fallback(platform);
    }
  }

  /// `#118` Applies an M30.4 pure-Rust Voice FX preset.
  VoiceFxResult applyVoiceFx({
    String preset = 'podcast_warm',
    int sampleRateHz = 48000,
  }) {
    if (!isNativeLoaded) {
      return VoiceFxResult.fallback(preset);
    }
    try {
      return VoiceFxResult.fromJson(
        _callM30Json(
          (CapStudioFfiBindingsM30 b) => b.voiceFxApply,
          <String, Object?>{
            'preset': preset,
            'sample_rate_hz': sampleRateHz,
          },
        ),
      );
    } catch (_) {
      return VoiceFxResult.fallback(preset);
    }
  }

  /// `#119` Renders the M30.4 3-layer procedural S-Roll auto-foley bed.
  SRollFoleyResult renderSRollFoley({
    int durationMs = 1000,
    double lpfCutoffHz = 12000.0,
  }) {
    if (!isNativeLoaded) {
      return SRollFoleyResult.fallback();
    }
    try {
      return SRollFoleyResult.fromJson(
        _callM30Json(
          (CapStudioFfiBindingsM30 b) => b.srollFoleyRender,
          <String, Object?>{
            'duration_ms': durationMs,
            'lpf_cutoff_hz': lpfCutoffHz,
          },
        ),
      );
    } catch (_) {
      return SRollFoleyResult.fallback();
    }
  }

  Map<String, Object?> _callM30Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM30) selector,
    Map<String, Object?> request,
  ) {
    final String? path = engineInfo.libraryPath;
    if (_m30Bindings == null || _m30BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings core = CapStudioFfiBindings(lib);
      _m30CoreBindings = core;
      _m30Bindings = CapStudioFfiBindingsM30(lib);
      _m30Marshaler = CapStudioFfiMarshaler(_m30CoreBindings!);
      _m30BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m30Bindings!);
    return _m30Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m30Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
