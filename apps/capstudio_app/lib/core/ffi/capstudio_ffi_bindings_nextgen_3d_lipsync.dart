// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// Next-Gen 3D/4D Gaussian Splatting, WebGPU Bitonic Splat Sort, Catmull-Rom
/// Camera Fly-Through, MuseTalk Zero-Shot Lip-Sync & Coupled Dubbing-Isochrony
/// C-ABI bindings (`#164–#168`), bringing total Dart-bound C-ABI symbols to 168/168.
class CapStudioFfiBindingsNextGen3dLipSync {
  static const int nextGen3dLipSyncSymbolCount = 7;
  static const int totalSymbolCount = 178;

  static const List<String> symbolNames = <String>[
    'capstudio_gaussian_splat_3d_json',
    'capstudio_musetalk_lipsync_json',
    'capstudio_dubbing_lipsync_localize_json',
    'capstudio_gaussian_splat_sort_json',
    'capstudio_gaussian_splat_flythrough_json',
    'capstudio_render_3d_splat_relight_json',
    'capstudio_dubbing_timeline_plan_json',
  ];

  CapStudioFfiBindingsNextGen3dLipSync(DynamicLibrary lib)
      : gaussianSplat3dJson = _jsonFn(lib, 'capstudio_gaussian_splat_3d_json'),
        musetalkLipSyncJson = _jsonFn(lib, 'capstudio_musetalk_lipsync_json'),
        dubbingLipSyncLocalizeJson = _jsonFn(lib, 'capstudio_dubbing_lipsync_localize_json'),
        gaussianSplatSortJson = _jsonFn(lib, 'capstudio_gaussian_splat_sort_json'),
        gaussianSplatFlythroughJson = _jsonFn(lib, 'capstudio_gaussian_splat_flythrough_json'),
        render3dSplatRelightJson = _jsonFn(lib, 'capstudio_render_3d_splat_relight_json'),
        dubbingTimelinePlanJson = _jsonFn(lib, 'capstudio_dubbing_timeline_plan_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn gaussianSplat3dJson;
  final CapStudioJsonFn musetalkLipSyncJson;
  final CapStudioJsonFn dubbingLipSyncLocalizeJson;
  final CapStudioJsonFn gaussianSplatSortJson;
  final CapStudioJsonFn gaussianSplatFlythroughJson;
  final CapStudioJsonFn render3dSplatRelightJson;
  final CapStudioJsonFn dubbingTimelinePlanJson;
}
