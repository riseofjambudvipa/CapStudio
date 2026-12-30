// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';

import 'package:flutter/foundation.dart';

import 'capstudio_ffi_bindings.dart';
import 'capstudio_ffi_bindings_m37.dart';
import 'capstudio_native_bridge.dart';

export 'capstudio_ffi_bindings_m37.dart';

/// VIDEO.md IR, MCP Two-Pass Verifier & Canvas QA FFI mixin (`#144–#146`).
mixin CapStudioEngineM37Mixin on ChangeNotifier {
  bool get isNativeLoaded;
  CapStudioEngineInfo get engineInfo;

  CapStudioFfiBindings? _m37CoreBindings;
  CapStudioFfiBindingsM37? _m37Bindings;
  CapStudioFfiMarshaler? _m37Marshaler;
  String? _m37BoundPath;

  Map<String, Object?> compileVideoMdIr({String title = 'Studio Demo Cut'}) =>
      _callM37Json(
        (CapStudioFfiBindingsM37 b) => b.videoMdIrJson,
        <String, Object?>{'title': title},
      );

  Map<String, Object?> verifyChatEditTwoPass({String mode = 'ripple'}) =>
      _callM37Json(
        (CapStudioFfiBindingsM37 b) => b.chatEditVerifierJson,
        <String, Object?>{'mode': mode},
      );

  Map<String, Object?> auditCanvasFilmQa({int totalFrames = 120}) =>
      _callM37Json(
        (CapStudioFfiBindingsM37 b) => b.canvasFilmQaJson,
        <String, Object?>{'total_frames': totalFrames},
      );

  Map<String, Object?> _callM37Json(
    CapStudioJsonFn Function(CapStudioFfiBindingsM37) selector,
    Map<String, Object?> payload,
  ) {
    final String? path = engineInfo.libraryPath;
    if (!isNativeLoaded || path == null || path.isEmpty) {
      return <String, Object?>{'ok': false, 'mode': 'dry_run', 'payload': payload};
    }
    if (_m37Bindings == null || _m37BoundPath != path) {
      final DynamicLibrary lib = path == 'process' ? DynamicLibrary.process() : DynamicLibrary.open(path);
      _m37CoreBindings = CapStudioFfiBindings(lib);
      _m37Bindings = CapStudioFfiBindingsM37(lib);
      _m37Marshaler = CapStudioFfiMarshaler(_m37CoreBindings!);
      _m37BoundPath = path;
    }
    final CapStudioJsonFn fn = selector(_m37Bindings!);
    final Map<String, Object?> decoded = _m37Marshaler!.withCString(
      jsonEncode(payload),
      (Pointer<Uint8> ptr) => _m37Marshaler!.decodeRustJson(fn(ptr)),
    );
    if (decoded['ok'] == true && decoded['data'] is Map<String, Object?>) {
      return decoded['data']! as Map<String, Object?>;
    }
    throw StateError('M37 native call failed');
  }
}
