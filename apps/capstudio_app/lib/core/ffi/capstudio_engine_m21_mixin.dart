// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models_m21.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m21.dart';

/// Mixin exposing the 5 optical flow, loudness compliance, audio-reactive FFT, trim, and proxy relink C-ABI FFI endpoints on [CapStudioEngineService].
mixin CapStudioEngineM21Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m21Bindings;
  CapStudioFfiMarshaler? _m21Marshaler;
  String? _m21BoundPath;

  /// Warps intermediate slow-motion frames via optical flow and validates WGSL.
  OpticalFlowWarpResult warpOpticalFlow(Map<String, Object?> request) =>
      OpticalFlowWarpResult.fromJson(
        _callM21Json(
          (CapStudioFfiBindings b) => b.opticalFlowWarpJson,
          request,
        ),
      );

  /// Evaluates EBU R128 / ATSC / Streaming LUFS and true-peak compliance.
  LoudnessComplianceResult checkLoudnessCompliance(
    Map<String, Object?> request,
  ) =>
      LoudnessComplianceResult.fromJson(
        _callM21Json(
          (CapStudioFfiBindings b) => b.audioLoudnessComplianceJson,
          request,
        ),
      );

  /// Computes multi-band FFT energies and envelope values for audio-reactive FX.
  AudioReactiveFftResult analyzeAudioReactiveFft(
    Map<String, Object?> request,
  ) =>
      AudioReactiveFftResult.fromJson(
        _callM21Json(
          (CapStudioFfiBindings b) => b.audioReactiveFftJson,
          request,
        ),
      );

  /// Executes ripple, roll, slip, or slide trim edits with magnetic snapping.
  TimelineTrimOpResult applyTimelineTrimOp(Map<String, Object?> request) =>
      TimelineTrimOpResult.fromJson(
        _callM21Json(
          (CapStudioFfiBindings b) => b.timelineTrimOpJson,
          request,
        ),
      );

  /// Plans proxy transcode profiles and safe hash-based media relinking.
  ProxyPlanRelinkResult planProxyRelink(Map<String, Object?> request) =>
      ProxyPlanRelinkResult.fromJson(
        _callM21Json(
          (CapStudioFfiBindings b) => b.proxyPlanRelinkJson,
          request,
        ),
      );

  Map<String, Object?> _callM21Json(
    CapStudioJsonFn Function(CapStudioFfiBindings) selector,
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
    }
    final String? path = engineInfo.libraryPath;
    if (_m21Bindings == null || _m21BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings bindings = CapStudioFfiBindings(lib);
      _m21Bindings = bindings;
      _m21Marshaler = CapStudioFfiMarshaler(bindings);
      _m21BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m21Bindings!);
    return _m21Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m21Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
