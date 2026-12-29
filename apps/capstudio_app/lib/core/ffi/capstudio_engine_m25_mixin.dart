// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models_m25.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m25.dart';

/// Mixin exposing the 5 hue curves, Bezier roto mask, FDN reverb, take comping, and ALE dailies C-ABI FFI endpoints on [CapStudioEngineService].
mixin CapStudioEngineM25Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m25Bindings;
  CapStudioFfiMarshaler? _m25Marshaler;
  String? _m25BoundPath;

  /// Runs periodic cubic spline Hue/Sat/Lum secondary grading curves + WGSL parity.
  HueCurvesGradeFfiResult applyHueCurvesGrade(Map<String, Object?> request) =>
      HueCurvesGradeFfiResult.fromJson(
        _callM25Json((CapStudioFfiBindings b) => b.hueCurvesGradeJson, request),
      );

  /// Runs closed multi-subpath cubic Bézier rotoscoping mask & SDF feather rasterizer.
  RotoBezierMaskFfiResult rasterizeRotoBezierMask(Map<String, Object?> request) =>
      RotoBezierMaskFfiResult.fromJson(
        _callM25Json((CapStudioFfiBindings b) => b.rotoBezierMaskJson, request),
      );

  /// Runs true-stereo 8-line Householder FDN reverb & early reflections processor.
  FdnReverbFfiResult processFdnReverb(Map<String, Object?> request) =>
      FdnReverbFfiResult.fromJson(
        _callM25Json((CapStudioFfiBindings b) => b.fdnReverbJson, request),
      );

  /// Runs non-destructive multi-version take-lane quick-swipe comping & flatten plan.
  TakeCompingFfiResult evaluateTakeComping(Map<String, Object?> request) =>
      TakeCompingFfiResult.fromJson(
        _callM25Json((CapStudioFfiBindings b) => b.takeCompingJson, request),
      );

  /// Runs Avid Log Exchange (ALE) dailies metadata & ASC CDL sidecar inspection/roundtrip.
  AleDailiesFfiResult inspectAleDailies(Map<String, Object?> request) =>
      AleDailiesFfiResult.fromJson(
        _callM25Json((CapStudioFfiBindings b) => b.aleDailiesJson, request),
      );

  Map<String, Object?> _callM25Json(
    CapStudioJsonFn Function(CapStudioFfiBindings) selector,
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
    }
    final String? path = engineInfo.libraryPath;
    if (_m25Bindings == null || _m25BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings bindings = CapStudioFfiBindings(lib);
      _m25Bindings = bindings;
      _m25Marshaler = CapStudioFfiMarshaler(bindings);
      _m25BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m25Bindings!);
    return _m25Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m25Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
