// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M38.5 C-ABI symbol bindings (`#147–#150`), bringing total Dart-bound C-ABI
/// symbols from 146 to 150/150.
class CapStudioFfiBindingsM38 {
  static const int m38SymbolCount = 4;
  static const int totalSymbolCount = 150;

  static const List<String> symbolNames = <String>[
    'capstudio_review_loop_sync_json',
    'capstudio_dotlottie_reactive_graph_json',
    'capstudio_music_retarget_ambience_json',
    'capstudio_adm_ear_bt2446_qc_json',
  ];

  CapStudioFfiBindingsM38(DynamicLibrary lib)
      : reviewLoopSyncJson = _jsonFn(lib, 'capstudio_review_loop_sync_json'),
        dotLottieReactiveGraphJson =
            _jsonFn(lib, 'capstudio_dotlottie_reactive_graph_json'),
        musicRetargetAmbienceJson =
            _jsonFn(lib, 'capstudio_music_retarget_ambience_json'),
        admEarBt2446QcJson = _jsonFn(lib, 'capstudio_adm_ear_bt2446_qc_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn reviewLoopSyncJson;
  final CapStudioJsonFn dotLottieReactiveGraphJson;
  final CapStudioJsonFn musicRetargetAmbienceJson;
  final CapStudioJsonFn admEarBt2446QcJson;
}
