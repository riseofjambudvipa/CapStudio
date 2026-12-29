// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models_m24.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m24.dart';

/// Mixin exposing the 5 lens distortion, guided matte, phase vocoder, reconform diff, and BWF/iXML C-ABI FFI endpoints on [CapStudioEngineService].
mixin CapStudioEngineM24Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m24Bindings;
  CapStudioFfiMarshaler? _m24Marshaler;
  String? _m24BoundPath;

  /// Runs Brown-Conrady radial/tangential lens distortion or undistortion.
  LensDistortionFfiResult applyLensDistortion(Map<String, Object?> request) =>
      LensDistortionFfiResult.fromJson(
        _callM24Json((CapStudioFfiBindings b) => b.lensDistortionJson, request),
      );

  /// Runs Fast O(N) Guided Image Filter alpha matte refinement.
  GuidedMatteFfiResult refineGuidedMatte(Map<String, Object?> request) =>
      GuidedMatteFfiResult.fromJson(
        _callM24Json((CapStudioFfiBindings b) => b.guidedMatteRefineJson, request),
      );

  /// Runs Laroche-Dolson phase-locked STFT phase vocoder time-stretch/pitch-shift.
  PhaseVocoderFfiResult processPhaseVocoder(Map<String, Object?> request) =>
      PhaseVocoderFfiResult.fromJson(
        _callM24Json((CapStudioFfiBindings b) => b.phaseVocoderStretchJson, request),
      );

  /// Runs Myers O((N+M)D) picture-lock timeline reconform diff.
  ReconformDiffFfiResult computeReconformDiff(Map<String, Object?> request) =>
      ReconformDiffFfiResult.fromJson(
        _callM24Json((CapStudioFfiBindings b) => b.reconformDiffJson, request),
      );

  /// Runs Broadcast Wave `bext` v2 + `iXML` metadata encode/decode probe.
  BwfIxmlMetaFfiResult inspectBwfIxmlMeta(Map<String, Object?> request) =>
      BwfIxmlMetaFfiResult.fromJson(
        _callM24Json((CapStudioFfiBindings b) => b.bwfIxmlMetaJson, request),
      );

  Map<String, Object?> _callM24Json(
    CapStudioJsonFn Function(CapStudioFfiBindings) selector,
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
    }
    final String? path = engineInfo.libraryPath;
    if (_m24Bindings == null || _m24BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings bindings = CapStudioFfiBindings(lib);
      _m24Bindings = bindings;
      _m24Marshaler = CapStudioFfiMarshaler(bindings);
      _m24BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m24Bindings!);
    return _m24Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m24Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
