// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M39.5 C-ABI symbol bindings (`#151–#154`), bringing total Dart-bound C-ABI
/// symbols from 150 to 154/154.
class CapStudioFfiBindingsM39 {
  static const int m39SymbolCount = 4;
  static const int totalSymbolCount = 154;

  static const List<String> symbolNames = <String>[
    'capstudio_rolling_shutter_halation_json',
    'capstudio_podcast_multicam_lipsync_json',
    'capstudio_spectral_voice_master_json',
    'capstudio_c2pa_wit_abr_delivery_json',
  ];

  CapStudioFfiBindingsM39(DynamicLibrary lib)
      : rollingShutterHalationJson =
            _jsonFn(lib, 'capstudio_rolling_shutter_halation_json'),
        podcastMulticamLipsyncJson =
            _jsonFn(lib, 'capstudio_podcast_multicam_lipsync_json'),
        spectralVoiceMasterJson =
            _jsonFn(lib, 'capstudio_spectral_voice_master_json'),
        c2paWitAbrDeliveryJson =
            _jsonFn(lib, 'capstudio_c2pa_wit_abr_delivery_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn rollingShutterHalationJson;
  final CapStudioJsonFn podcastMulticamLipsyncJson;
  final CapStudioJsonFn spectralVoiceMasterJson;
  final CapStudioJsonFn c2paWitAbrDeliveryJson;
}
