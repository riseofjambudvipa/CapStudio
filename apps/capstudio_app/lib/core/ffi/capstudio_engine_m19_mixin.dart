// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models_m19.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m19.dart';

/// Mixin exposing the 4 film emulation, overlay, multiband dynamics, and smart cache C-ABI FFI endpoints on [CapStudioEngineService].
mixin CapStudioEngineM19Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m19Bindings;
  CapStudioFfiMarshaler? _m19Marshaler;
  String? _m19BoundPath;

  /// Validates WGSL and applies film emulation preview on RGBA8 pixels.
  FilmEmulationPreviewResult previewFilmEmulation(Map<String, Object?> request) =>
      FilmEmulationPreviewResult.fromJson(
        _callM19Json((CapStudioFfiBindings b) => b.filmEmulationPreviewJson, request),
      );

  /// Renders exposure/focus assist overlays (`false_color`, `zebra`, `focus_peaking`).
  AssistOverlayResult renderAssistOverlay(Map<String, Object?> request) =>
      AssistOverlayResult.fromJson(
        _callM19Json((CapStudioFfiBindings b) => b.renderAssistOverlayJson, request),
      );

  /// Runs 3-band LR4 multiband dynamics processing on mono PCM samples.
  MultibandDynamicsResult processMultibandDynamics(Map<String, Object?> request) =>
      MultibandDynamicsResult.fromJson(
        _callM19Json((CapStudioFfiBindings b) => b.audioMultibandDynamicsJson, request),
      );

  /// Plans smart render-cache reuse, dirty invalidation, and budget eviction.
  SmartCachePlanResult planSmartRenderCache(Map<String, Object?> request) =>
      SmartCachePlanResult.fromJson(
        _callM19Json((CapStudioFfiBindings b) => b.smartCachePlanJson, request),
      );

  Map<String, Object?> _callM19Json(
    CapStudioJsonFn Function(CapStudioFfiBindings) selector,
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
    }
    final String? path = engineInfo.libraryPath;
    if (_m19Bindings == null || _m19BoundPath != path) {
      final DynamicLibrary lib = (path == null || path.isEmpty || path == 'process')
          ? DynamicLibrary.process()
          : DynamicLibrary.open(path);
      final CapStudioFfiBindings bindings = CapStudioFfiBindings(lib);
      _m19Bindings = bindings;
      _m19Marshaler = CapStudioFfiMarshaler(bindings);
      _m19BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m19Bindings!);
    return _m19Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m19Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
