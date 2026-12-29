// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models_m20.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m20.dart';

/// Mixin exposing the 5 camera IDT/LUT, compound clip, spatial binaural, scene cut, and 2.5D parallax C-ABI FFI endpoints on [CapStudioEngineService].
mixin CapStudioEngineM20Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m20Bindings;
  CapStudioFfiMarshaler? _m20Marshaler;
  String? _m20BoundPath;

  /// Validates WGSL and applies camera log-to-linear IDT + optional 1D/3D tetrahedral LUT.
  CameraIdtLutPreviewResult previewCameraIdtLut(Map<String, Object?> request) =>
      CameraIdtLutPreviewResult.fromJson(
        _callM20Json(
          (CapStudioFfiBindings b) => b.cameraIdtLutPreviewJson,
          request,
        ),
      );

  /// Validates acyclic compound clips, computes duration, and flattens instances.
  CompoundClipEvalResult evalCompoundClip(Map<String, Object?> request) =>
      CompoundClipEvalResult.fromJson(
        _callM20Json(
          (CapStudioFfiBindings b) => b.compoundClipEvalJson,
          request,
        ),
      );

  /// Applies Woodworth spherical-head binaural panning and reports stereo field correlation.
  SpatialBinauralResult processSpatialBinaural(Map<String, Object?> request) =>
      SpatialBinauralResult.fromJson(
        _callM20Json(
          (CapStudioFfiBindings b) => b.audioSpatialBinauralJson,
          request,
        ),
      );

  /// Detects hard cuts, suppressed flashes, and gradual transitions across RGBA8 frames.
  SceneCutDetectResult detectSceneCuts(Map<String, Object?> request) =>
      SceneCutDetectResult.fromJson(
        _callM20Json(
          (CapStudioFfiBindings b) => b.vfxSceneCutDetectJson,
          request,
        ),
      );

  /// Validates WGSL and composites 2.5D parallax layers with near-plane culling and CoC blur.
  Parallax25DResult renderParallax25D(Map<String, Object?> request) =>
      Parallax25DResult.fromJson(
        _callM20Json(
          (CapStudioFfiBindings b) => b.renderParallax25dJson,
          request,
        ),
      );

  Map<String, Object?> _callM20Json(
    CapStudioJsonFn Function(CapStudioFfiBindings) selector,
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
    }
    final String? path = engineInfo.libraryPath;
    if (_m20Bindings == null || _m20BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings bindings = CapStudioFfiBindings(lib);
      _m20Bindings = bindings;
      _m20Marshaler = CapStudioFfiMarshaler(bindings);
      _m20BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m20Bindings!);
    return _m20Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m20Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
