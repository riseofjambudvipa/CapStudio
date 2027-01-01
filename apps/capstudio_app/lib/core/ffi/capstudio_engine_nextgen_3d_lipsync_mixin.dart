// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_nextgen_3d_lipsync.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_nextgen_3d_lipsync.dart';

/// Engine mixin exposing Real-Time 3D/4D Gaussian Splatting (`gsplat` Apache-2.0),
/// WebGPU Bitonic Depth Sort, Catmull-Rom Camera Fly-Through, and Zero-Shot
/// Lip-Sync (`MuseTalk` Apache-2.0) via C-ABI `#164–#168`.
mixin CapStudioEngineNextGen3dLipSyncMixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _splatCoreBindings;
  CapStudioFfiBindingsNextGen3dLipSync? _splatBindings;
  CapStudioFfiMarshaler? _splatMarshaler;
  String? _splatBoundPath;

  Map<String, Object?> evalGaussianSplat3d({
    int width = 32,
    int height = 32,
    int splatCount = 4,
    double timeSec = 0.0,
    double opacityScale = 1.0,
    double keyLightIntensity = 0.85,
    double rimLightIntensity = 0.25,
    String modelId = 'gsplat-webgpu-v1',
    String license = 'Apache-2.0',
  }) =>
      _callNextGen3dLipSyncJson(
        (CapStudioFfiBindingsNextGen3dLipSync b) => b.gaussianSplat3dJson,
        <String, Object?>{
          'width': width,
          'height': height,
          'splat_count': splatCount,
          'time_sec': timeSec,
          'opacity_scale': opacityScale,
          'key_light_intensity': keyLightIntensity,
          'rim_light_intensity': rimLightIntensity,
          'model_id': modelId,
          'license': license,
        },
      );

  Map<String, Object?> evalMuseTalkLipSync({
    int width = 32,
    int height = 32,
    double blendStrength = 0.85,
    double audioAmplitude = 0.45,
    double fps = 25.0,
    String modelId = 'musetalk-1.5-int8',
    String license = 'Apache-2.0',
  }) =>
      _callNextGen3dLipSyncJson(
        (CapStudioFfiBindingsNextGen3dLipSync b) => b.musetalkLipSyncJson,
        <String, Object?>{
          'width': width,
          'height': height,
          'blend_strength': blendStrength,
          'audio_amplitude': audioAmplitude,
          'fps': fps,
          'model_id': modelId,
          'license': license,
        },
      );

  Map<String, Object?> evalDubbingLipSyncLocalize({
    int width = 32,
    int height = 32,
    double sourceDurationMs = 220.0,
    double targetDurationMs = 200.0,
    String shotType = 'close_up',
    double blendStrength = 0.85,
    double audioAmplitude = 0.45,
    bool bypass = false,
    String modelId = 'musetalk-1.5-int8',
    String license = 'Apache-2.0',
  }) =>
      _callNextGen3dLipSyncJson(
        (CapStudioFfiBindingsNextGen3dLipSync b) => b.dubbingLipSyncLocalizeJson,
        <String, Object?>{
          'width': width,
          'height': height,
          'source_duration_ms': sourceDurationMs,
          'target_duration_ms': targetDurationMs,
          'shot_type': shotType,
          'blend_strength': blendStrength,
          'audio_amplitude': audioAmplitude,
          'bypass': bypass,
          'model_id': modelId,
          'license': license,
        },
      );

  Map<String, Object?> evalGaussianSplatSort({
    int splatCount = 8,
    double timeSec = 0.0,
    double cameraZ = 0.0,
    double nearPlane = 0.1,
    double farPlane = 500.0,
    String modelId = 'gsplat-webgpu-v1',
    String license = 'Apache-2.0',
  }) =>
      _callNextGen3dLipSyncJson(
        (CapStudioFfiBindingsNextGen3dLipSync b) => b.gaussianSplatSortJson,
        <String, Object?>{
          'splat_count': splatCount,
          'time_sec': timeSec,
          'camera_z': cameraZ,
          'near_plane': nearPlane,
          'far_plane': farPlane,
          'model_id': modelId,
          'license': license,
        },
      );

  Map<String, Object?> evalGaussianSplatFlythrough({
    int width = 1920,
    int height = 1080,
    double fps = 60.0,
    int frameCount = 12,
    int splatCount = 64,
    double nearPlane = 0.1,
    double farPlane = 500.0,
    double keyLightIntensity = 0.85,
    double rimLightIntensity = 0.25,
    double cameraZStart = 0.0,
    double cameraZEnd = 4.0,
    bool bypass = false,
    String modelId = 'gsplat-webgpu-v1',
    String license = 'Apache-2.0',
  }) =>
      _callNextGen3dLipSyncJson(
        (CapStudioFfiBindingsNextGen3dLipSync b) => b.gaussianSplatFlythroughJson,
        <String, Object?>{
          'width': width,
          'height': height,
          'fps': fps,
          'frame_count': frameCount,
          'splat_count': splatCount,
          'near_plane': nearPlane,
          'far_plane': farPlane,
          'key_light_intensity': keyLightIntensity,
          'rim_light_intensity': rimLightIntensity,
          'camera_z_start': cameraZStart,
          'camera_z_end': cameraZEnd,
          'bypass': bypass,
          'model_id': modelId,
          'license': license,
        },
      );


  Map<String, Object?> evalRender3dSplatRelight({
    String modelId = 'gsplat-webgpu-v1',
    String license = 'Apache-2.0',
    int estimatedVramMib = 96,
    int splatCount = 64,
    int frameCount = 12,
    double fps = 60.0,
    double arcHeight = 2.5,
    double keyLightIntensity = 0.90,
    double keyAzimuthDeg = 45.0,
    double keyKelvin = 5600.0,
    double fillLightIntensity = 0.35,
    double rimLightIntensity = 0.40,
    double? cutawayPlaneX,
    bool bypass = false,
  }) =>
      _callNextGen3dLipSyncJson(
        (CapStudioFfiBindingsNextGen3dLipSync b) => b.render3dSplatRelightJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'estimated_vram_mib': estimatedVramMib,
          'splat_count': splatCount,
          'frame_count': frameCount,
          'fps': fps,
          'arc_height': arcHeight,
          'key_light_intensity': keyLightIntensity,
          'key_azimuth_deg': keyAzimuthDeg,
          'key_kelvin': keyKelvin,
          'fill_light_intensity': fillLightIntensity,
          'rim_light_intensity': rimLightIntensity,
          'cutaway_plane_x': cutawayPlaneX,
          'bypass': bypass,
        },
      );


  Map<String, Object?> evalDubbingTimelinePlan({
    String modelId = 'musetalk-1.5-int8',
    String license = 'Apache-2.0',
    int estimatedRamMib = 118,
    List<String> targetLocales = const <String>['hi-IN', 'es-ES'],
    int segmentCount = 4,
    double avgSourceMs = 2000.0,
    double avgTargetMs = 2100.0,
    String shotType = 'close_up',
    double blendStrength = 0.85,
    double fps = 30.0,
    bool bypass = false,
  }) =>
      _callNextGen3dLipSyncJson(
        (CapStudioFfiBindingsNextGen3dLipSync b) => b.dubbingTimelinePlanJson,
        <String, Object?>{
          'model_id': modelId,
          'license': license,
          'estimated_ram_mib': estimatedRamMib,
          'target_locales': targetLocales,
          'segment_count': segmentCount,
          'avg_source_ms': avgSourceMs,
          'avg_target_ms': avgTargetMs,
          'shot_type': shotType,
          'blend_strength': blendStrength,
          'fps': fps,
          'bypass': bypass,
        },
      );

  Map<String, Object?> _callNextGen3dLipSyncJson(
    CapStudioJsonFn Function(CapStudioFfiBindingsNextGen3dLipSync) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_splatBindings == null || _splatBoundPath != path) {
      final DynamicLibrary lib = path == 'process'
          ? DynamicLibrary.process()
          : DynamicLibrary.open(path);
      _splatCoreBindings = CapStudioFfiBindings(lib);
      _splatBindings = CapStudioFfiBindingsNextGen3dLipSync(lib);
      _splatMarshaler = CapStudioFfiMarshaler(_splatCoreBindings!);
      _splatBoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_splatBindings!);
    final Map<String, Object?> decoded = _splatMarshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _splatMarshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('Next-Gen 3D/Lip-Sync native call failed');
  }
}
