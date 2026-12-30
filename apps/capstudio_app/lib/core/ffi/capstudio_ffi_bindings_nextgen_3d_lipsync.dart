// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// Next-Gen 3D/4D Gaussian Splatting & MuseTalk Zero-Shot Lip-Sync C-ABI
/// symbol bindings (`#164–#165`), bringing total Dart-bound C-ABI symbols
/// from 163 to 165/165.
class CapStudioFfiBindingsNextGen3dLipSync {
  static const int nextGen3dLipSyncSymbolCount = 2;
  static const int totalSymbolCount = 165;

  static const List<String> symbolNames = <String>[
    'capstudio_gaussian_splat_3d_json',
    'capstudio_musetalk_lipsync_json',
  ];

  CapStudioFfiBindingsNextGen3dLipSync(DynamicLibrary lib)
      : gaussianSplat3dJson = _jsonFn(lib, 'capstudio_gaussian_splat_3d_json'),
        musetalkLipSyncJson = _jsonFn(lib, 'capstudio_musetalk_lipsync_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn gaussianSplat3dJson;
  final CapStudioJsonFn musetalkLipSyncJson;
}
