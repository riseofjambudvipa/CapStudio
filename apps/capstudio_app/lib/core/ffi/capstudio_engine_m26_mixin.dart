// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m26.dart';
import 'capstudio_ffi_models_m26.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m26.dart';

/// Mixin exposing the 5 color wheels, inpaint, audio restore, tempo map, and IMF C-ABI FFI endpoints (`#97–#101`)
/// on [CapStudioEngineService] with deterministic offline fallback.
mixin CapStudioEngineM26Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m26CoreBindings;
  CapStudioFfiBindingsM26? _m26Bindings;
  CapStudioFfiMarshaler? _m26Marshaler;
  String? _m26BoundPath;

  /// Evaluates chromatic-adaptation temperature/tint & LGG/Log color wheels.
  ColorWheelsGradeResult applyColorWheelsGrade(Map<String, Object?> request) {
    if (!isNativeLoaded) return ColorWheelsGradeResult.fallback(request);
    try {
      return ColorWheelsGradeResult.fromJson(
        _callM26Json((CapStudioFfiBindingsM26 b) => b.colorWheelsGradeJson, request),
      );
    } catch (_) {
      return ColorWheelsGradeResult.fallback(request);
    }
  }

  /// Runs Telea Fast Marching Method (FMM) ROI inpainting.
  TeleaInpaintResult runTeleaInpaint(Map<String, Object?> request) {
    if (!isNativeLoaded) return TeleaInpaintResult.fallback(request);
    try {
      return TeleaInpaintResult.fromJson(
        _callM26Json((CapStudioFfiBindingsM26 b) => b.teleaInpaintJson, request),
      );
    } catch (_) {
      return TeleaInpaintResult.fallback(request);
    }
  }

  /// Runs audio restoration (De-Hum, De-Plosive, De-Click, De-Clip).
  AudioRestoreResult runAudioRestore(Map<String, Object?> request) {
    if (!isNativeLoaded) return AudioRestoreResult.fallback(request);
    try {
      return AudioRestoreResult.fromJson(
        _callM26Json((CapStudioFfiBindingsM26 b) => b.audioRestoreJson, request),
      );
    } catch (_) {
      return AudioRestoreResult.fallback(request);
    }
  }

  /// Evaluates variable-BPM tempo map ramp and musical grid snap.
  TempoMapEvalResult evaluateTempoMap(Map<String, Object?> request) {
    if (!isNativeLoaded) return TempoMapEvalResult.fallback(request);
    try {
      return TempoMapEvalResult.fromJson(
        _callM26Json((CapStudioFfiBindingsM26 b) => b.tempoMapEvalJson, request),
      );
    } catch (_) {
      return TempoMapEvalResult.fallback(request);
    }
  }

  /// Validates a SMPTE ST 2067 Interoperable Master Format (IMF) package.
  ImfPackageValidateResult validateImfPackage(Map<String, Object?> request) {
    if (!isNativeLoaded) return ImfPackageValidateResult.fallback(request);
    try {
      return ImfPackageValidateResult.fromJson(
        _callM26Json(
          (CapStudioFfiBindingsM26 b) => b.imfPackageValidateJson,
          request,
        ),
      );
    } catch (_) {
      return ImfPackageValidateResult.fallback(request);
    }
  }

  Map<String, Object?> _callM26Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM26) selector,
    Map<String, Object?> request,
  ) {
    final String? path = engineInfo.libraryPath;
    if (_m26Bindings == null || _m26BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings core = CapStudioFfiBindings(lib);
      _m26CoreBindings = core;
      _m26Bindings = CapStudioFfiBindingsM26(lib);
      _m26Marshaler = CapStudioFfiMarshaler(_m26CoreBindings!);
      _m26BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m26Bindings!);
    return _m26Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m26Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
