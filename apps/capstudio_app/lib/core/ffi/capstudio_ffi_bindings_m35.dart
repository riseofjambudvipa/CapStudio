// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M35.5 C-ABI symbol bindings (`#137–#139`), bringing total Dart-bound C-ABI
/// symbols from 136 to 139/139.
class CapStudioFfiBindingsM35 {
  static const int m35SymbolCount = 3;
  static const int totalSymbolCount = 139;

  static const List<String> symbolNames = <String>[
    'capstudio_code2video_archetype_json',
    'capstudio_gameplay_story_blueprint_json',
    'capstudio_word_sync_short_bridge_json',
  ];

  CapStudioFfiBindingsM35(DynamicLibrary lib)
      : code2videoArchetypeJson =
            _jsonFn(lib, 'capstudio_code2video_archetype_json'),
        gameplayStoryBlueprintJson =
            _jsonFn(lib, 'capstudio_gameplay_story_blueprint_json'),
        wordSyncShortBridgeJson =
            _jsonFn(lib, 'capstudio_word_sync_short_bridge_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn code2videoArchetypeJson;
  final CapStudioJsonFn gameplayStoryBlueprintJson;
  final CapStudioJsonFn wordSyncShortBridgeJson;
}
