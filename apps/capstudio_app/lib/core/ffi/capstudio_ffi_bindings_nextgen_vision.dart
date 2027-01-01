// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// Next-Gen Vision Studio C-ABI symbol bindings (`#159–#161`, `#170–#171`, `#173–#174`),
/// bringing total Dart-bound C-ABI symbols to 174/174.
class CapStudioFfiBindingsNextGenVision {
  static const int nextGenVisionSymbolCount = 8;
  static const int totalSymbolCount = 175;

  static const List<String> symbolNames = <String>[
    'capstudio_cine_focus_json',
    'capstudio_intelli_search_json',
    'capstudio_prompt_to_mask_json',
    'capstudio_cine_focus_rack_json',
    'capstudio_prompt_mask_track_json',
    'capstudio_semantic_broll_plan_json',
    'capstudio_nextgen_onnx_plan_json',
    'capstudio_prompt_mask_composite_json',
  ];

  CapStudioFfiBindingsNextGenVision(DynamicLibrary lib)
      : cineFocusJson = _jsonFn(lib, 'capstudio_cine_focus_json'),
        intelliSearchJson = _jsonFn(lib, 'capstudio_intelli_search_json'),
        promptToMaskJson = _jsonFn(lib, 'capstudio_prompt_to_mask_json'),
        cineFocusRackJson = _jsonFn(lib, 'capstudio_cine_focus_rack_json'),
        promptMaskTrackJson = _jsonFn(lib, 'capstudio_prompt_mask_track_json'),
        semanticBrollPlanJson = _jsonFn(lib, 'capstudio_semantic_broll_plan_json'),
        nextGenOnnxPlanJson = _jsonFn(lib, 'capstudio_nextgen_onnx_plan_json'),
        promptMaskCompositeJson = _jsonFn(lib, 'capstudio_prompt_mask_composite_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn cineFocusJson;
  final CapStudioJsonFn intelliSearchJson;
  final CapStudioJsonFn promptToMaskJson;
  final CapStudioJsonFn cineFocusRackJson;
  final CapStudioJsonFn promptMaskTrackJson;
  final CapStudioJsonFn semanticBrollPlanJson;
  final CapStudioJsonFn nextGenOnnxPlanJson;
  final CapStudioJsonFn promptMaskCompositeJson;
}
