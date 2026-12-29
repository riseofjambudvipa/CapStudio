// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M31.4 C-ABI symbol bindings (`#120–#124`), bringing total Dart-bound C-ABI
/// symbols from 119 to 124/124 with zero regressions.
class CapStudioFfiBindingsM31 {
  /// Number of depth bokeh, face retouch, OneEuro reframe, vision registry, and erase brush C-ABI symbols.
  static const int m31SymbolCount = 5;

  /// Total C-ABI symbols bound across CapStudio (`119 + 5 = 124`).
  static const int totalSymbolCount = 124;

  /// Ordered list of the 5 depth bokeh, face retouch, OneEuro reframe, vision registry, and erase brush C-ABI symbol names.
  static const List<String> symbolNames = <String>[
    'capstudio_bg_depth_fx_eval',
    'capstudio_face_retouch_apply',
    'capstudio_one_euro_reframe_track',
    'capstudio_vision_model_registry_probe',
    'capstudio_magic_erase_brush_mask_eval',
  ];

  CapStudioFfiBindingsM31(DynamicLibrary lib)
      : bgDepthFxEval = _jsonFn(lib, 'capstudio_bg_depth_fx_eval'),
        faceRetouchApply = _jsonFn(lib, 'capstudio_face_retouch_apply'),
        oneEuroReframeTrack = _jsonFn(lib, 'capstudio_one_euro_reframe_track'),
        visionModelRegistryProbe =
            _jsonFn(lib, 'capstudio_vision_model_registry_probe'),
        magicEraseBrushMaskEval =
            _jsonFn(lib, 'capstudio_magic_erase_brush_mask_eval');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn bgDepthFxEval;
  final CapStudioJsonFn faceRetouchApply;
  final CapStudioJsonFn oneEuroReframeTrack;
  final CapStudioJsonFn visionModelRegistryProbe;
  final CapStudioJsonFn magicEraseBrushMaskEval;
}
