// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M36.5 C-ABI symbol bindings (`#140–#143`), bringing total Dart-bound C-ABI
/// symbols from 139 to 143/143.
class CapStudioFfiBindingsM36 {
  static const int m36SymbolCount = 4;
  static const int totalSymbolCount = 143;

  static const List<String> symbolNames = <String>[
    'capstudio_writing_intelligence_json',
    'capstudio_toon_horror_studio_json',
    'capstudio_toon_horror_archetype_json',
    'capstudio_studio_shot_bridge_json',
  ];

  CapStudioFfiBindingsM36(DynamicLibrary lib)
      : writingIntelligenceJson =
            _jsonFn(lib, 'capstudio_writing_intelligence_json'),
        toonHorrorStudioJson =
            _jsonFn(lib, 'capstudio_toon_horror_studio_json'),
        toonHorrorArchetypeJson =
            _jsonFn(lib, 'capstudio_toon_horror_archetype_json'),
        studioShotBridgeJson =
            _jsonFn(lib, 'capstudio_studio_shot_bridge_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn writingIntelligenceJson;
  final CapStudioJsonFn toonHorrorStudioJson;
  final CapStudioJsonFn toonHorrorArchetypeJson;
  final CapStudioJsonFn studioShotBridgeJson;
}
