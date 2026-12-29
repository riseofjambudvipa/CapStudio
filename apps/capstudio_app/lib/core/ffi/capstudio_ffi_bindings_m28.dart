// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M28.4 C-ABI symbol bindings (`#107–#111`) separated from
/// `capstudio_ffi_bindings.dart` to keep every file compact and readable.
class CapStudioFfiBindingsM28 {
  /// Number of story blueprint, viral auto-edit, SEO pack, audiogram, and source-to-video C-ABI symbols.
  static const int m28SymbolCount = 5;

  /// Ordered list of the 5 story blueprint, viral auto-edit, SEO pack, audiogram, and source-to-video C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_story_blueprint_json',
    'capstudio_viral_auto_edit_json',
    'capstudio_seo_pack_json',
    'capstudio_audiogram_recipe_json',
    'capstudio_source_to_video_json',
  ];

  CapStudioFfiBindingsM28(DynamicLibrary lib)
      : storyBlueprintJson = _jsonFn(lib, 'capstudio_story_blueprint_json'),
        viralAutoEditJson = _jsonFn(lib, 'capstudio_viral_auto_edit_json'),
        seoPackJson = _jsonFn(lib, 'capstudio_seo_pack_json'),
        audiogramRecipeJson = _jsonFn(lib, 'capstudio_audiogram_recipe_json'),
        sourceToVideoJson = _jsonFn(lib, 'capstudio_source_to_video_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn storyBlueprintJson;
  final CapStudioJsonFn viralAutoEditJson;
  final CapStudioJsonFn seoPackJson;
  final CapStudioJsonFn audiogramRecipeJson;
  final CapStudioJsonFn sourceToVideoJson;
}
