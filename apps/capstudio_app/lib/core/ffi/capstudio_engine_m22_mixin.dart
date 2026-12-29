// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_models_m22.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_models_m22.dart';

/// Mixin exposing the 5 ASC-CDL/RGC, planar homography, Ambisonics FOA, script-to-timeline, and HDR10+ EDL C-ABI FFI endpoints on [CapStudioEngineService].
mixin CapStudioEngineM22Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m22Bindings;
  CapStudioFfiMarshaler? _m22Marshaler;
  String? _m22BoundPath;

  /// Applies ASC CDL + ACES Reference Gamut Compression and validates WGSL.
  AscCdlRgcFfiResult applyAscCdlRgc(Map<String, Object?> request) =>
      AscCdlRgcFfiResult.fromJson(
        _callM22Json(
          (CapStudioFfiBindings b) => b.ascCdlRgcJson,
          request,
        ),
      );

  /// Solves planar homography via RANSAC with optional inlier refinement.
  PlanarHomographyFfiResult solvePlanarHomography(
    Map<String, Object?> request,
  ) =>
      PlanarHomographyFfiResult.fromJson(
        _callM22Json(
          (CapStudioFfiBindings b) => b.planarHomographyJson,
          request,
        ),
      );

  /// Encodes/rotates First-Order Ambisonics (FOA) spatial audio frames.
  AmbisonicsFoaFfiResult processAmbisonicsFoa(Map<String, Object?> request) =>
      AmbisonicsFoaFfiResult.fromJson(
        _callM22Json(
          (CapStudioFfiBindings b) => b.ambisonicsFoaJson,
          request,
        ),
      );

  /// Matches script lines to transcript takes and builds timeline segments.
  ScriptToTimelineFfiResult buildScriptToTimeline(
    Map<String, Object?> request,
  ) =>
      ScriptToTimelineFfiResult.fromJson(
        _callM22Json(
          (CapStudioFfiBindings b) => b.scriptToTimelineJson,
          request,
        ),
      );

  /// Round-trips CMX 3600 EDL, FCPXML 1.14, and HDR10+ SMPTE ST 2094-40 T.35.
  EdlHdr10PlusFfiResult exportEdlHdr10Plus(Map<String, Object?> request) =>
      EdlHdr10PlusFfiResult.fromJson(
        _callM22Json(
          (CapStudioFfiBindings b) => b.edlHdr10PlusJson,
          request,
        ),
      );

  Map<String, Object?> _callM22Json(
    CapStudioJsonFn Function(CapStudioFfiBindings) selector,
    Map<String, Object?> request,
  ) {
    if (!isNativeLoaded) {
      throw StateError(
        'CapStudioEngineService is not initialized; call initialize() first.',
      );
    }
    final String? path = engineInfo.libraryPath;
    if (_m22Bindings == null || _m22BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      final CapStudioFfiBindings bindings = CapStudioFfiBindings(lib);
      _m22Bindings = bindings;
      _m22Marshaler = CapStudioFfiMarshaler(bindings);
      _m22BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m22Bindings!);
    return _m22Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m22Marshaler!.decodeRustJson(fn(ptr)),
    );
  }
}
