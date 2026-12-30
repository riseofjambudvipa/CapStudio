// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// Next-Gen 3D/4D Gaussian Splatting, MuseTalk Zero-Shot Lip-Sync & Coupled
/// Dubbing-Isochrony Localization C-ABI symbol bindings (`#164–#166`),
/// bringing total Dart-bound C-ABI symbols to 166/166.
class CapStudioFfiBindingsNextGen3dLipSync {
  static const int nextGen3dLipSyncSymbolCount = 3;
  static const int totalSymbolCount = 166;

  static const List<String> symbolNames = <String>[
    'capstudio_gaussian_splat_3d_json',
    'capstudio_musetalk_lipsync_json',
    'capstudio_dubbing_lipsync_localize_json',
  ];

  CapStudioFfiBindingsNextGen3dLipSync(DynamicLibrary lib)
      : gaussianSplat3dJson = _jsonFn(lib, 'capstudio_gaussian_splat_3d_json'),
        musetalkLipSyncJson = _jsonFn(lib, 'capstudio_musetalk_lipsync_json'),
        dubbingLipSyncLocalizeJson = _jsonFn(lib, 'capstudio_dubbing_lipsync_localize_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn gaussianSplat3dJson;
  final CapStudioJsonFn musetalkLipSyncJson;
  final CapStudioJsonFn dubbingLipSyncLocalizeJson;
}
