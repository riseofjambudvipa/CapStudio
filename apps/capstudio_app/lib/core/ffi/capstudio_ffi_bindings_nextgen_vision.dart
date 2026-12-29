// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// Next-Gen Vision Studio C-ABI symbol bindings (`#159–#161`), bringing total
/// Dart-bound C-ABI symbols from 158 to 161/161.
class CapStudioFfiBindingsNextGenVision {
  static const int nextGenVisionSymbolCount = 3;
  static const int totalSymbolCount = 161;

  static const List<String> symbolNames = <String>[
    'capstudio_cine_focus_json',
    'capstudio_intelli_search_json',
    'capstudio_prompt_to_mask_json',
  ];

  CapStudioFfiBindingsNextGenVision(DynamicLibrary lib)
      : cineFocusJson = _jsonFn(lib, 'capstudio_cine_focus_json'),
        intelliSearchJson = _jsonFn(lib, 'capstudio_intelli_search_json'),
        promptToMaskJson = _jsonFn(lib, 'capstudio_prompt_to_mask_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn cineFocusJson;
  final CapStudioJsonFn intelliSearchJson;
  final CapStudioJsonFn promptToMaskJson;
}
