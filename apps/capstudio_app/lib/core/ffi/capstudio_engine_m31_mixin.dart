// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m31.dart';
import 'capstudio_ffi_models_m31.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m31.dart';
export 'capstudio_ffi_models_m31.dart';

/// Mixin exposing the 5 depth bokeh, face retouch, OneEuro reframe, vision registry, and erase brush C-ABI FFI endpoints (`#120–#124`)
/// on [CapStudioEngineService] with deterministic offline fallback.
mixin CapStudioEngineM31Mixin on ChangeNotifier {
  /// Provided by the host service to confirm native library readiness.
  bool get isNativeLoaded;

  /// Provided by the host service for resolving the loaded native library path.
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m31CoreBindings;
  CapStudioFfiBindingsM31? _m31Bindings;
  CapStudioFfiMarshaler? _m31Marshaler;
  String? _m31BoundPath;

  /// `#120` Evaluates M31.1 Foreground Decontamination, Light-Wrap & Depth Bokeh.
  BgDepthFxEvalResult evaluateBgDepthFx({
    double bokehRadiusPx = 8.0,
    double lightWrapStrength = 0.25,
    double decontamStrength = 0.35,
  }) {
    if (!isNativeLoaded) {
      return BgDepthFxEvalResult.fallback(bokehRadiusPx);
    }
    try {
      return BgDepthFxEvalResult.fromJson(
        _callM31Json(
          (CapStudioFfiBindingsM31 b) => b.bgDepthFxEval,
          <String, Object?>{
            'bokeh_radius_px': bokehRadiusPx,
            'light_wrap_strength': lightWrapStrength,
            'decontam_strength': decontamStrength,
          },
        ),
      );
    } catch (_) {
      return BgDepthFxEvalResult.fallback(bokehRadiusPx);
    }
  }

  /// `#121` Applies M31.2 Guided-Filter Frequency Separation Face Retouch.
  FaceRetouchApplyResult applyFaceRetouch({
    double smoothStrength = 0.45,
    double texturePreserveAlpha = 0.75,
    bool protectEyesAndLips = true,
  }) {
    if (!isNativeLoaded) {
      return FaceRetouchApplyResult.fallback(texturePreserveAlpha);
    }
    try {
      return FaceRetouchApplyResult.fromJson(
        _callM31Json(
          (CapStudioFfiBindingsM31 b) => b.faceRetouchApply,
          <String, Object?>{
            'smooth_strength': smoothStrength,
            'texture_preserve_alpha': texturePreserveAlpha,
            'protect_eyes_and_lips': protectEyesAndLips,
          },
        ),
      );
    } catch (_) {
      return FaceRetouchApplyResult.fallback(texturePreserveAlpha);
    }
  }

  /// `#122` Runs M31.3 OneEuro 9:16 Smart Auto-Reframe tracking with shot-cut snap.
  OneEuroReframeTrackResult trackOneEuroReframe({
    int frameWidth = 1920,
    int frameHeight = 1080,
    int frameCount = 24,
    double fps = 30.0,
  }) {
    if (!isNativeLoaded) {
      return OneEuroReframeTrackResult.fallback(frameCount);
    }
    try {
      return OneEuroReframeTrackResult.fromJson(
        _callM31Json(
          (CapStudioFfiBindingsM31 b) => b.oneEuroReframeTrack,
          <String, Object?>{
            'frame_width': frameWidth,
            'frame_height': frameHeight,
            'frame_count': frameCount,
            'fps': fps,
          },
        ),
      );
    } catch (_) {
      return OneEuroReframeTrackResult.fallback(frameCount);
    }
  }

  /// `#123` Probes M31.3 Commercial-Safe Vision ONNX Registry (`Apache-2.0`/`MIT`).
  VisionRegistryProbeResult probeVisionModelRegistry({
    String deviceTier = 'mobile',
  }) {
    if (!isNativeLoaded) {
      return VisionRegistryProbeResult.fallback(deviceTier);
    }
    try {
      return VisionRegistryProbeResult.fromJson(
        _callM31Json(
          (CapStudioFfiBindingsM31 b) => b.visionModelRegistryProbe,
          <String, Object?>{'device_tier': deviceTier},
        ),
      );
    } catch (_) {
      return VisionRegistryProbeResult.fallback(deviceTier);
    }
  }

  /// `#124` Evaluates interactive Magic Erase brush-stroke polylines.
  MagicEraseBrushEvalResult evaluateMagicEraseBrushMask({
    required List<Map<String, Object?>> strokes,
    bool useTemporalNeighbor = true,
  }) {
    if (strokes.isEmpty) {
      return MagicEraseBrushEvalResult.fallback(0);
    }
    if (!isNativeLoaded) {
      return MagicEraseBrushEvalResult.fallback(strokes.length);
    }
    try {
      return MagicEraseBrushEvalResult.fromJson(
        _callM31Json(
          (CapStudioFfiBindingsM31 b) => b.magicEraseBrushMaskEval,
          <String, Object?>{
            'strokes': strokes,
            'use_temporal_neighbor': useTemporalNeighbor,
          },
        ),
      );
    } catch (_) {
      return MagicEraseBrushEvalResult.fallback(strokes.length);
    }
  }

  Map<String, Object?> _callM31Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM31) selector,
    Map<String, Object?> request,
  ) {
    final String? path = engineInfo.libraryPath;
    if (_m31Bindings == null || _m31BoundPath != path) {
      final DynamicLibrary lib =
          (path == null || path.isEmpty || path == 'process')
              ? DynamicLibrary.process()
              : DynamicLibrary.open(path);
      _m31CoreBindings = CapStudioFfiBindings(lib);
      _m31Bindings = CapStudioFfiBindingsM31(lib);
      _m31Marshaler = CapStudioFfiMarshaler(_m31CoreBindings!);
      _m31BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m31Bindings!);
    final Map<String, Object?> decoded = _m31Marshaler!.withCString(
      jsonEncode(request),
      (Pointer<Uint8> ptr) => _m31Marshaler!.decodeRustJson(fn(ptr)),
    );
    final Object? data = decoded['data'];
    if (decoded['ok'] == true && data is Map<String, Object?>) {
      return data;
    }
    throw StateError('M31 native call failed');
  }
}
