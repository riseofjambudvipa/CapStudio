// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:ffi';

import 'capstudio_ffi_bindings.dart';

/// M34.5 C-ABI symbol bindings (`#133–#136`), bringing total Dart-bound C-ABI
/// symbols from 132 to 136/136.
class CapStudioFfiBindingsM34 {
  static const int m34SymbolCount = 4;
  static const int totalSymbolCount = 136;

  static const List<String> symbolNames = <String>[
    'capstudio_pse_gamut_qc_json',
    'capstudio_aces2_dv_trim_json',
    'capstudio_broadcast_r128_guard_json',
    'capstudio_proxy_conform_audit_json',
  ];

  CapStudioFfiBindingsM34(DynamicLibrary lib)
      : pseGamutQcJson = _jsonFn(lib, 'capstudio_pse_gamut_qc_json'),
        aces2DvTrimJson = _jsonFn(lib, 'capstudio_aces2_dv_trim_json'),
        broadcastR128GuardJson =
            _jsonFn(lib, 'capstudio_broadcast_r128_guard_json'),
        proxyConformAuditJson =
            _jsonFn(lib, 'capstudio_proxy_conform_audit_json');

  static CapStudioJsonFn _jsonFn(DynamicLibrary lib, String name) =>
      lib.lookup<NativeFunction<CapStudioJsonFn>>(name).asFunction();

  final CapStudioJsonFn pseGamutQcJson;
  final CapStudioJsonFn aces2DvTrimJson;
  final CapStudioJsonFn broadcastR128GuardJson;
  final CapStudioJsonFn proxyConformAuditJson;
}
