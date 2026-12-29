// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M32.5 C-ABI symbol bindings (`#125–#128`), bringing total Dart-bound C-ABI
/// symbols from 124 to 128/128 with zero regressions.
class CapStudioFfiBindingsM32 {
  /// Number of split-wipe Kawase, gaze MLS warp, dialogue polish, and viral highlights C-ABI symbols.
  static const int m32SymbolCount = 4;

  /// Total C-ABI symbols bound across CapStudio (`124 + 4 = 128`).
  static const int totalSymbolCount = 128;

  /// Ordered list of the 4 split-wipe Kawase, gaze MLS warp, dialogue polish, and viral highlights C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_split_wipe_kawase_json',
    'capstudio_gaze_mls_warp_json',
    'capstudio_dialogue_polish_json',
    'capstudio_viral_highlights_json',
  ];

  CapStudioFfiBindingsM32(DynamicLibrary lib)
      : splitWipeKawaseJson = _jsonFn(lib, 'capstudio_split_wipe_kawase_json'),
        gazeMlsWarpJson = _jsonFn(lib, 'capstudio_gaze_mls_warp_json'),
        dialoguePolishJson = _jsonFn(lib, 'capstudio_dialogue_polish_json'),
        viralHighlightsJson = _jsonFn(lib, 'capstudio_viral_highlights_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn splitWipeKawaseJson;
  final CapStudioJsonFn gazeMlsWarpJson;
  final CapStudioJsonFn dialoguePolishJson;
  final CapStudioJsonFn viralHighlightsJson;
}
