// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models_m23.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m23.dart';

/// Mixin exposing the 5 multicam sync, CIE LUT, gyro stabilize, dynamic EQ isolate, and caption compliance C-ABI FFI endpoints on [CapStudioEngineService].
mixin CapStudioEngineM23Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m23Bindings;
  CapStudioFfiMarshaler? _m23Marshaler;
  String? _m23BoundPath;

  /// Runs GCC-PHAT multi-camera audio sync with drift estimation.
  MulticamSyncFfiResult syncMulticamAudio(Map<String, Object?> request) =>
      MulticamSyncFfiResult.fromJson(
        _callM23Json(
          (CapStudioFfiBindings b) => b.multicamSyncJson,
          request,
        ),
      );

  /// Parses/validates a 3D `.cube` LUT and computes CIE xy/uv gamut scopes.
  LutCubeCieFfiResult validateLutCubeCie(Map<String, Object?> request) =>
      LutCubeCieFfiResult.fromJson(
        _callM23Json(
          (CapStudioFfiBindings b) => b.lutCubeCieJson,
          request,
        ),
      );

  /// Solves quaternion gyro stabilization and rolling-shutter scanline warps.
  GyroStabilizeFfiResult stabilizeGyroRollingShutter(
    Map<String, Object?> request,
  ) =>
      GyroStabilizeFfiResult.fromJson(
        _callM23Json(
          (CapStudioFfiBindings b) => b.gyroStabilizeJson,
          request,
        ),
      );

  /// Runs dynamic EQ, split-band de-esser, and dialogue isolation.
  DynamicEqIsolateFfiResult processDynamicEqIsolate(
    Map<String, Object?> request,
  ) =>
      DynamicEqIsolateFfiResult.fromJson(
        _callM23Json(
          (CapStudioFfiBindings b) => b.dynamicEqIsolateJson,
          request,
        ),
      );

  /// Audits and auto-fixes broadcast captions (BBC/Netflix/FCC/EBU-TT).
  CaptionComplianceFfiResult checkCaptionCompliance(
    Map<String, Object?> request,
  ) =>
      CaptionComplianceFfiResult.fromJson(
        _callM23Json(
          (CapStudioFfiBindings b) => b.captionComplianceJson,
          request,
        ),
      );

  Map<String, Object?> _callM23Json(
    CapStudioJsonFn Function(CapStudioFfiBindings) selector,
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
    }
    final String? path = engineInfo.libraryPath;
    if (_m23Bindings == null || _m23BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings bindings = CapStudioFfiBindings(lib);
      _m23Bindings = bindings;
      _m23Marshaler = CapStudioFfiMarshaler(bindings);
      _m23BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m23Bindings!);
    return _m23Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m23Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
