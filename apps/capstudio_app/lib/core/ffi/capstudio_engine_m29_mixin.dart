// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m29.dart';
import 'capstudio_ffi_models_m29.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m29.dart';

/// Mixin exposing the 3 multi-roll plan, temporal magic erase, and viral FX pack C-ABI FFI endpoints (`#112–#114`)
/// on [CapStudioEngineService] with deterministic offline fallback.
mixin CapStudioEngineM29Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m29CoreBindings;
  CapStudioFfiBindingsM29? _m29Bindings;
  CapStudioFfiMarshaler? _m29Marshaler;
  String? _m29BoundPath;

  /// Compiles a deterministic A/B/C/V/S-Roll + J/L-Cut editorial plan (`#112`).
  MultiRollPlanResult planMultiRoll(Map<String, Object?> request) {
    if (!isNativeLoaded) return MultiRollPlanResult.fallback(request);
    try {
      return MultiRollPlanResult.fromJson(
        _callM29Json(
          (CapStudioFfiBindingsM29 b) => b.multiRollPlanJson,
          request,
        ),
      );
    } catch (_) {
      return MultiRollPlanResult.fallback(request);
    }
  }

  /// Runs Temporal Magic Erase (collar photometric propagation + Telea fallback) (`#113`).
  TemporalMagicEraseResult runTemporalMagicErase(Map<String, Object?> request) {
    if (!isNativeLoaded) return TemporalMagicEraseResult.fallback();
    try {
      return TemporalMagicEraseResult.fromJson(
        _callM29Json(
          (CapStudioFfiBindingsM29 b) => b.temporalMagicEraseJson,
          request,
        ),
      );
    } catch (_) {
      return TemporalMagicEraseResult.fallback();
    }
  }

  /// Evaluates the naga-validated 10-effect Viral FX Pack preview (`#114`).
  ViralFxPackResult previewViralFxPack(Map<String, Object?> request) {
    final String preset = (request['preset'] ?? 'vhs_retro').toString();
    if (!isNativeLoaded) return ViralFxPackResult.fallback(preset);
    try {
      return ViralFxPackResult.fromJson(
        _callM29Json(
          (CapStudioFfiBindingsM29 b) => b.viralFxPackJson,
          request,
        ),
        preset,
      );
    } catch (_) {
      return ViralFxPackResult.fallback(preset);
    }
  }

  Map<String, Object?> _callM29Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM29) selector,
    Map<String, Object?> request,
  ) {
    final String? path = engineInfo.libraryPath;
    if (_m29Bindings == null || _m29BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings core = CapStudioFfiBindings(lib);
      _m29CoreBindings = core;
      _m29Bindings = CapStudioFfiBindingsM29(lib);
      _m29Marshaler = CapStudioFfiMarshaler(_m29CoreBindings!);
      _m29BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m29Bindings!);
    return _m29Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m29Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
