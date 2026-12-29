// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M29.4 C-ABI symbol bindings (`#112–#114`), bringing total Dart-bound C-ABI
/// symbols to 114/114 with zero regressions.
class CapStudioFfiBindingsM29 {
  /// Number of multi-roll plan, temporal magic erase, and viral FX pack C-ABI symbols.
  static const int m29SymbolCount = 3;

  /// Ordered list of the 3 multi-roll plan, temporal magic erase, and viral FX pack C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_multi_roll_plan_json',
    'capstudio_temporal_magic_erase_json',
    'capstudio_viral_fx_pack_json',
  ];

  CapStudioFfiBindingsM29(DynamicLibrary lib)
      : multiRollPlanJson = _jsonFn(lib, 'capstudio_multi_roll_plan_json'),
        temporalMagicEraseJson =
            _jsonFn(lib, 'capstudio_temporal_magic_erase_json'),
        viralFxPackJson = _jsonFn(lib, 'capstudio_viral_fx_pack_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn multiRollPlanJson;
  final CapStudioJsonFn temporalMagicEraseJson;
  final CapStudioJsonFn viralFxPackJson;
}
