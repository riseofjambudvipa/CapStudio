// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M33.5 C-ABI symbol bindings (`#129–#132`), bringing total Dart-bound C-ABI
/// symbols from 128 to 132/132 with zero regressions.
class CapStudioFfiBindingsM33 {
  /// Number of spring motion, TTML chapters, batch repurpose, and deflicker PiP C-ABI symbols.
  static const int m33SymbolCount = 4;

  /// Total C-ABI symbols bound across CapStudio (`128 + 4 = 132`).
  static const int totalSymbolCount = 132;

  /// Ordered list of the 4 spring motion, TTML chapters, batch repurpose, and deflicker PiP C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_spring_motion_json',
    'capstudio_ttml_chapters_json',
    'capstudio_batch_repurpose_json',
    'capstudio_deflicker_pip_json',
  ];

  CapStudioFfiBindingsM33(DynamicLibrary lib)
      : springMotionJson = _jsonFn(lib, 'capstudio_spring_motion_json'),
        ttmlChaptersJson = _jsonFn(lib, 'capstudio_ttml_chapters_json'),
        batchRepurposeJson = _jsonFn(lib, 'capstudio_batch_repurpose_json'),
        deflickerPipJson = _jsonFn(lib, 'capstudio_deflicker_pip_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn springMotionJson;
  final CapStudioJsonFn ttmlChaptersJson;
  final CapStudioJsonFn batchRepurposeJson;
  final CapStudioJsonFn deflickerPipJson;
}
