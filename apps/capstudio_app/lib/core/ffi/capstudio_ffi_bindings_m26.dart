// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M26.6 C-ABI symbol bindings (`#97–#101`) separated from
/// `capstudio_ffi_bindings.dart` to keep both files compact and readable.
class CapStudioFfiBindingsM26 {
  /// Number of color wheels, inpaint, audio restore, tempo map, and IMF C-ABI symbols.
  static const int m26SymbolCount = 5;

  /// Ordered list of the 5 color wheels, inpaint, audio restore, tempo map, and IMF C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_color_wheels_grade_json',
    'capstudio_telea_inpaint_json',
    'capstudio_audio_restore_json',
    'capstudio_tempo_map_eval_json',
    'capstudio_imf_package_validate_json',
  ];

  CapStudioFfiBindingsM26(DynamicLibrary lib)
      : colorWheelsGradeJson = _jsonFn(lib, 'capstudio_color_wheels_grade_json'),
        teleaInpaintJson = _jsonFn(lib, 'capstudio_telea_inpaint_json'),
        audioRestoreJson = _jsonFn(lib, 'capstudio_audio_restore_json'),
        tempoMapEvalJson = _jsonFn(lib, 'capstudio_tempo_map_eval_json'),
        imfPackageValidateJson =
            _jsonFn(lib, 'capstudio_imf_package_validate_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn colorWheelsGradeJson;
  final CapStudioJsonFn teleaInpaintJson;
  final CapStudioJsonFn audioRestoreJson;
  final CapStudioJsonFn tempoMapEvalJson;
  final CapStudioJsonFn imfPackageValidateJson;
}
