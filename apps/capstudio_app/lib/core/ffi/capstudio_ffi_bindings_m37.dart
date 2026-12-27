// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M37.5 C-ABI symbol bindings (`#144–#146`), bringing total Dart-bound C-ABI
/// symbols from 143 to 146/146.
class CapStudioFfiBindingsM37 {
  static const int m37SymbolCount = 3;
  static const int totalSymbolCount = 146;

  static const List<String> symbolNames = <String>[
    'capstudio_video_md_ir_json',
    'capstudio_chat_edit_verifier_json',
    'capstudio_canvas_film_qa_json',
  ];

  CapStudioFfiBindingsM37(DynamicLibrary lib)
      : videoMdIrJson = _jsonFn(lib, 'capstudio_video_md_ir_json'),
        chatEditVerifierJson =
            _jsonFn(lib, 'capstudio_chat_edit_verifier_json'),
        canvasFilmQaJson = _jsonFn(lib, 'capstudio_canvas_film_qa_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn videoMdIrJson;
  final CapStudioJsonFn chatEditVerifierJson;
  final CapStudioJsonFn canvasFilmQaJson;
}
