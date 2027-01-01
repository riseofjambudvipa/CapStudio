// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_nextgen_vision.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_nextgen_vision.dart';

/// Next-Gen Vision Studio engine mixin exposing CineFocus Depth-of-Field,
/// IntelliSearch Hybrid RRF, and Prompt-to-Mask Object Segmentation (`#159–#161`).
mixin CapStudioEngineNextGenVisionMixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _visionCoreBindings;
  CapStudioFfiBindingsNextGenVision? _visionBindings;
  CapStudioFfiMarshaler? _visionMarshaler;
  String? _visionBoundPath;

  Map<String, Object?> evalCineFocus({
    double focusDepth = 0.35,
    double apertureFstop = 2.0,
    double maxCocPx = 14.0,
    bool bypass = false,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.cineFocusJson,
        <String, Object?>{
          'focus_depth': focusDepth,
          'aperture_fstop': apertureFstop,
          'max_coc_px': maxCocPx,
          'bypass': bypass,
        },
      );

  Map<String, Object?> evalIntelliSearch({
    String query = 'sunset beach',
    int topK = 5,
    String mode = 'hybrid',
    bool includeDryRunPatch = true,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.intelliSearchJson,
        <String, Object?>{
          'query': query,
          'top_k': topK,
          'mode': mode,
          'include_dry_run_patch': includeDryRunPatch,
        },
      );

  Map<String, Object?> evalPromptToMask({
    double pointXNorm = 0.5,
    double pointYNorm = 0.5,
    int frames = 3,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.promptToMaskJson,
        <String, Object?>{
          'point_x_norm': pointXNorm,
          'point_y_norm': pointYNorm,
          'frames': frames,
        },
      );


  Map<String, Object?> evalCineFocusRack({
    String modelId = 'video-depth-anything-small-int8',
    String license = 'Apache-2.0',
    int width = 1920,
    int height = 1080,
    int fps = 30,
    int frameCount = 12,
    double startFocusDepth = 0.25,
    double endFocusDepth = 0.78,
    double apertureFstop = 2.0,
    double startAzimuthDeg = 35.0,
    double endAzimuthDeg = 115.0,
    double relightIntensity = 0.55,
    bool bypass = false,
    bool sceneCutReset = false,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.cineFocusRackJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'width': width,
          'height': height,
          'fps': fps,
          'frame_count': frameCount,
          'start_focus_depth': startFocusDepth,
          'end_focus_depth': endFocusDepth,
          'aperture_fstop': apertureFstop,
          'start_azimuth_deg': startAzimuthDeg,
          'end_azimuth_deg': endAzimuthDeg,
          'relight_intensity': relightIntensity,
          'bypass': bypass,
          'scene_cut_reset': sceneCutReset,
        },
      );

  Map<String, Object?> evalPromptMaskTrack({
    String modelId = 'sam2.1-hiera-tiny-int8',
    String license = 'Apache-2.0',
    int width = 1280,
    int height = 720,
    int frameCount = 16,
    double pointXNorm = 0.5,
    double pointYNorm = 0.5,
    bool positivePrompt = true,
    double occlusionReinvokeRatio = 0.15,
    int guidedRadius = 4,
    bool sceneCutReset = false,
    bool bypass = false,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.promptMaskTrackJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'width': width,
          'height': height,
          'frame_count': frameCount,
          'point_x_norm': pointXNorm,
          'point_y_norm': pointYNorm,
          'positive_prompt': positivePrompt,
          'occlusion_reinvoke_ratio': occlusionReinvokeRatio,
          'guided_radius': guidedRadius,
          'scene_cut_reset': sceneCutReset,
          'bypass': bypass,
        },
      );

  Map<String, Object?> evalSemanticBrollPlan({
    String modelId = 'google/siglip2-base-patch16-224',
    String license = 'Apache-2.0',
    int estimatedRamMib = 92,
    int minCutawayMs = 1200,
    int maxCutawayMs = 4500,
    int minGapMs = 500,
    int snapToleranceMs = 180,
    int maxCutaways = 16,
    bool allowRepeatMedia = false,
    bool bypass = false,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.semanticBrollPlanJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'estimated_ram_mib': estimatedRamMib,
          'min_cutaway_ms': minCutawayMs,
          'max_cutaway_ms': maxCutawayMs,
          'min_gap_ms': minGapMs,
          'snap_tolerance_ms': snapToleranceMs,
          'max_cutaways': maxCutaways,
          'allow_repeat_media': allowRepeatMedia,
          'bypass': bypass,
        },
      );

  Map<String, Object?> evalNextGenOnnxPlan({
    int ramCeilingMib = 128,
    bool bypass = false,
    List<Map<String, Object?>>? stages,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.nextGenOnnxPlanJson,
        <String, Object?>{
          'ram_ceiling_mib': ramCeilingMib,
          'bypass': bypass,
          'stages': ?stages,
        },
      );

  /// `#175` Evaluates Prompt-to-Mask Behind-Subject Text & Selective Grade compositing.
  Map<String, Object?> evalPromptMaskComposite({
    String modelId = 'sam2.1-hiera-tiny-int8',
    String license = 'Apache-2.0',
    int estimatedRamMib = 96,
    int width = 16,
    int height = 16,
    double bgDesaturate = 0.35,
    double bgGain = 0.85,
    double subjectGain = 1.05,
    double captionOpacity = 0.90,
    int featherRadius = 1,
    bool bypass = false,
  }) =>
      _callNextGenVisionJson(
        (CapStudioFfiBindingsNextGenVision b) => b.promptMaskCompositeJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'estimated_ram_mib': estimatedRamMib,
          'width': width,
          'height': height,
          'bg_desaturate': bgDesaturate,
          'bg_gain': bgGain,
          'subject_gain': subjectGain,
          'caption_opacity': captionOpacity,
          'feather_radius': featherRadius,
          'bypass': bypass,
        },
      );

  Map<String, Object?> _callNextGenVisionJson(
    CapStudioJsonFn Function(CapStudioFfiBindingsNextGenVision) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_visionBindings == null || _visionBoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _visionCoreBindings = CapStudioFfiBindings(lib);
      _visionBindings = CapStudioFfiBindingsNextGenVision(lib);
      _visionMarshaler = CapStudioFfiMarshaler(_visionCoreBindings!);
      _visionBoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_visionBindings!);
    final Map<String, Object?> decoded = _visionMarshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _visionMarshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('Next-Gen Vision native call failed');
  }
}
