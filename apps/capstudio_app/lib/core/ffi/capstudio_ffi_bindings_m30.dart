// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M30.5 C-ABI symbol bindings (`#115–#119`), bringing total Dart-bound C-ABI
/// symbols to 119/119 with zero regressions.
class CapStudioFfiBindingsM30 {
  /// Number of transitions, speed ramp, V-Roll safe-zone, voice FX, and S-Roll foley C-ABI symbols.
  static const int m30SymbolCount = 5;

  /// Ordered list of the 5 transitions, speed ramp, V-Roll safe-zone, voice FX, and S-Roll foley C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_pro_transition_eval',
    'capstudio_speed_ramp_eval',
    'capstudio_vroll_safe_zone_layout',
    'capstudio_voice_fx_apply',
    'capstudio_sroll_foley_render',
  ];

  CapStudioFfiBindingsM30(DynamicLibrary lib)
      : proTransitionEval = _jsonFn(lib, 'capstudio_pro_transition_eval'),
        speedRampEval = _jsonFn(lib, 'capstudio_speed_ramp_eval'),
        vrollSafeZoneLayout = _jsonFn(lib, 'capstudio_vroll_safe_zone_layout'),
        voiceFxApply = _jsonFn(lib, 'capstudio_voice_fx_apply'),
        srollFoleyRender = _jsonFn(lib, 'capstudio_sroll_foley_render');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn proTransitionEval;
  final CapStudioJsonFn speedRampEval;
  final CapStudioJsonFn vrollSafeZoneLayout;
  final CapStudioJsonFn voiceFxApply;
  final CapStudioJsonFn srollFoleyRender;
}
