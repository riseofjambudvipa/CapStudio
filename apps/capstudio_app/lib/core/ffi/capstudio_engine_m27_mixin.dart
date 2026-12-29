// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m27.dart';
import 'capstudio_ffi_models_m27.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m27.dart';

/// Mixin exposing the 5 anamorphic glow, Kalman tracking, true-peak limiter, chapter sync, and ADM BWF C-ABI FFI endpoints (`#102–#106`)
/// on [CapStudioEngineService] with deterministic offline fallback.
mixin CapStudioEngineM27Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m27CoreBindings;
  CapStudioFfiBindingsM27? _m27Bindings;
  CapStudioFfiMarshaler? _m27Marshaler;
  String? _m27BoundPath;

  /// Applies anamorphic glow/bloom & directional motion blur WGSL pass.
  AnamorphicGlowBlurResult applyAnamorphicGlowBlur(
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) return AnamorphicGlowBlurResult.fallback(request);
    try {
      return AnamorphicGlowBlurResult.fromJson(
        _callM27Json(
          (CapStudioFfiBindingsM27 b) => b.anamorphicGlowBlurJson,
          request,
        ),
      );
    } catch (_) {
      return AnamorphicGlowBlurResult.fallback(request);
    }
  }

  /// Runs Kalman bounding-box tracking with occlusion coasting & privacy blur.
  KalmanBoxTrackResult runKalmanBoxTrack(Map<String, Object?> request) {
    if (!isNativeLoaded) return KalmanBoxTrackResult.fallback(request);
    try {
      return KalmanBoxTrackResult.fromJson(
        _callM27Json(
          (CapStudioFfiBindingsM27 b) => b.kalmanBoxTrackJson,
          request,
        ),
      );
    } catch (_) {
      return KalmanBoxTrackResult.fallback(request);
    }
  }

  /// Runs ITU-R BS.1770 4x oversampled lookahead true-peak brickwall limiter.
  TruePeakLimiterResult runTruePeakLimiter(Map<String, Object?> request) {
    if (!isNativeLoaded) return TruePeakLimiterResult.fallback(request);
    try {
      return TruePeakLimiterResult.fromJson(
        _callM27Json(
          (CapStudioFfiBindingsM27 b) => b.truePeakLimiterJson,
          request,
        ),
      );
    } catch (_) {
      return TruePeakLimiterResult.fallback(request);
    }
  }

  /// Syncs timeline markers to ripple edits and validates YouTube/CSV/EDL chapters.
  MarkerChapterSyncResult syncMarkerChapters(Map<String, Object?> request) {
    if (!isNativeLoaded) return MarkerChapterSyncResult.fallback(request);
    try {
      return MarkerChapterSyncResult.fromJson(
        _callM27Json(
          (CapStudioFfiBindingsM27 b) => b.markerChapterSyncJson,
          request,
        ),
      );
    } catch (_) {
      return MarkerChapterSyncResult.fallback(request);
    }
  }

  /// Validates an ADM/BWF spatial audio package (`axml` + `chna` + WAV roundtrip).
  AdmBwfValidateResult validateAdmBwf(Map<String, Object?> request) {
    if (!isNativeLoaded) return AdmBwfValidateResult.fallback(request);
    try {
      return AdmBwfValidateResult.fromJson(
        _callM27Json(
          (CapStudioFfiBindingsM27 b) => b.admBwfValidateJson,
          request,
        ),
      );
    } catch (_) {
      return AdmBwfValidateResult.fallback(request);
    }
  }

  Map<String, Object?> _callM27Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM27) selector,
    Map<String, Object?> request,
  ) {
    final String? path = engineInfo.libraryPath;
    if (_m27Bindings == null || _m27BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings core = CapStudioFfiBindings(lib);
      _m27CoreBindings = core;
      _m27Bindings = CapStudioFfiBindingsM27(lib);
      _m27Marshaler = CapStudioFfiMarshaler(_m27CoreBindings!);
      _m27BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m27Bindings!);
    return _m27Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m27Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
