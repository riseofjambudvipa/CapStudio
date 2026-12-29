// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M40.5 C-ABI symbol bindings (`#155–#158`), bringing total Dart-bound C-ABI
/// symbols from 154 to 158/158.
class CapStudioFfiBindingsM40 {
  static const int m40SymbolCount = 4;
  static const int totalSymbolCount = 158;

  static const List<String> symbolNames = <String>[
    'capstudio_temporal_denoise_lut_json',
    'capstudio_dugan_dubbing_dsp_json',
    'capstudio_retention_pacing_repair_json',
    'capstudio_perceptual_rate_control_json',
  ];

  CapStudioFfiBindingsM40(DynamicLibrary lib)
      : temporalDenoiseLutJson =
            _jsonFn(lib, 'capstudio_temporal_denoise_lut_json'),
        duganDubbingDspJson =
            _jsonFn(lib, 'capstudio_dugan_dubbing_dsp_json'),
        retentionPacingRepairJson =
            _jsonFn(lib, 'capstudio_retention_pacing_repair_json'),
        perceptualRateControlJson =
            _jsonFn(lib, 'capstudio_perceptual_rate_control_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn temporalDenoiseLutJson;
  final CapStudioJsonFn duganDubbingDspJson;
  final CapStudioJsonFn retentionPacingRepairJson;
  final CapStudioJsonFn perceptualRateControlJson;
}
