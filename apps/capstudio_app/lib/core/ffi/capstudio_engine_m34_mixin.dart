// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m34.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m34.dart';

/// Broadcast QC, ACES 2.0/Dolby Vision & Conform FFI mixin (`#133–#136`).
mixin CapStudioEngineM34Mixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m34CoreBindings;
  CapStudioFfiBindingsM34? _m34Bindings;
  CapStudioFfiMarshaler? _m34Marshaler;
  String? _m34BoundPath;

  Map<String, Object?> evalPseGamutQc({double fps = 24.0}) => _callM34Json(
    (CapStudioFfiBindingsM34 b) => b.pseGamutQcJson,
    <String, Object?>{'fps': fps},
  );

  Map<String, Object?> evalAces2DvTrim({double peakNits = 1000.0}) =>
      _callM34Json(
        (CapStudioFfiBindingsM34 b) => b.aces2DvTrimJson,
        <String, Object?>{'peak_nits': peakNits},
      );

  Map<String, Object?> evalBroadcastR128Guard({double targetLufs = -23.0}) =>
      _callM34Json(
        (CapStudioFfiBindingsM34 b) => b.broadcastR128GuardJson,
        <String, Object?>{'target_lufs': targetLufs},
      );

  Map<String, Object?> auditProxyConform({String sourceFps = '24'}) =>
      _callM34Json(
        (CapStudioFfiBindingsM34 b) => b.proxyConformAuditJson,
        <String, Object?>{'source_fps': sourceFps},
      );

  Map<String, Object?> _callM34Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM34) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m34Bindings == null || _m34BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m34CoreBindings = CapStudioFfiBindings(lib);
      _m34Bindings = CapStudioFfiBindingsM34(lib);
      _m34Marshaler = CapStudioFfiMarshaler(_m34CoreBindings!);
      _m34BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m34Bindings!);
    final Map<String, Object?> decoded = _m34Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m34Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M34 native call failed');
  }
}
