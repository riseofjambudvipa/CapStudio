// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m40.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m40.dart';

/// Motion-Compensated Temporal Denoise + 3D Tetrahedral LUT,
/// Dugan Automixer + Dubbing Isochrony, Retention Pacing Repair, and Pure-Rust
/// Perceptual Quality (SSIMULACRA2/XPSNR) + 2-Pass Rate-Control mixin (`#155–#158`).
mixin CapStudioEngineM40Mixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m40CoreBindings;
  CapStudioFfiBindingsM40? _m40Bindings;
  CapStudioFfiMarshaler? _m40Marshaler;
  String? _m40BoundPath;

  Map<String, Object?> evalTemporalDenoiseLut({
    int width = 1920,
    int height = 1080,
    double blendAlpha = 0.25,
  }) =>
      _callM40Json(
        (CapStudioFfiBindingsM40 b) => b.temporalDenoiseLutJson,
        <String, Object?>{
          'width': width,
          'height': height,
          'blend_alpha': blendAlpha,
        },
      );

  Map<String, Object?> evalDuganDubbingDsp({
    int channels = 4,
    double targetDurationMs = 1000.0,
  }) =>
      _callM40Json(
        (CapStudioFfiBindingsM40 b) => b.duganDubbingDspJson,
        <String, Object?>{
          'channels': channels,
          'target_duration_ms': targetDurationMs,
        },
      );

  Map<String, Object?> evalRetentionPacingRepair({
    int durationMs = 20000,
    bool autoTrimDeadZones = true,
  }) =>
      _callM40Json(
        (CapStudioFfiBindingsM40 b) => b.retentionPacingRepairJson,
        <String, Object?>{
          'duration_ms': durationMs,
          'auto_trim_dead_zones': autoTrimDeadZones,
        },
      );

  Map<String, Object?> evalPerceptualRateControl({
    double targetSsimulacra2 = 85.0,
    double maxBitrateKbps = 8000.0,
  }) =>
      _callM40Json(
        (CapStudioFfiBindingsM40 b) => b.perceptualRateControlJson,
        <String, Object?>{
          'target_ssimulacra2': targetSsimulacra2,
          'max_bitrate_kbps': maxBitrateKbps,
        },
      );

  Map<String, Object?> _callM40Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM40) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m40Bindings == null || _m40BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m40CoreBindings = CapStudioFfiBindings(lib);
      _m40Bindings = CapStudioFfiBindingsM40(lib);
      _m40Marshaler = CapStudioFfiMarshaler(_m40CoreBindings!);
      _m40BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m40Bindings!);
    final Map<String, Object?> decoded = _m40Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m40Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M40 native call failed');
  }
}
