// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';

/// Native C-ABI bindings to the compiled Rust `capstudio-bridge` library.
///
/// Uses pure `dart:ffi` with zero third-party FFI packages, supporting Linux,
/// macOS, Windows, Android, and iOS via `DynamicLibrary`.
class CapStudioNativeBridge {
  CapStudioNativeBridge._(this._lib) {
    _engineNew = _lib
        .lookup<NativeFunction<Pointer<Void> Function()>>('capstudio_engine_new')
        .asFunction();
    _engineFree = _lib
        .lookup<NativeFunction<Void Function(Pointer<Void>)>>(
          'capstudio_engine_free',
        )
        .asFunction();
    _executeJson = _lib
        .lookup<
            NativeFunction<
                Pointer<Uint8> Function(Pointer<Void>, Pointer<Uint8>)>>(
          'capstudio_engine_execute_json',
        )
        .asFunction();
    _snapshotJson = _lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Void>)>>(
          'capstudio_engine_snapshot_json',
        )
        .asFunction();
    _providersJson = _lib
        .lookup<NativeFunction<Pointer<Uint8> Function()>>(
          'capstudio_providers_json',
        )
        .asFunction();
    _redactText = _lib
        .lookup<NativeFunction<Pointer<Uint8> Function(Pointer<Uint8>)>>(
          'capstudio_redact_text',
        )
        .asFunction();
    _stringFree = _lib
        .lookup<NativeFunction<Void Function(Pointer<Uint8>)>>(
          'capstudio_string_free',
        )
        .asFunction();
    _bytesAlloc = _lib
        .lookup<NativeFunction<Pointer<Uint8> Function(IntPtr)>>(
          'capstudio_bytes_alloc',
        )
        .asFunction();
    _bytesFree = _lib
        .lookup<NativeFunction<Void Function(Pointer<Uint8>, IntPtr)>>(
          'capstudio_bytes_free',
        )
        .asFunction();
  }

  final DynamicLibrary _lib;
  late final Pointer<Void> Function() _engineNew;
  late final void Function(Pointer<Void>) _engineFree;
  late final Pointer<Uint8> Function(Pointer<Void>, Pointer<Uint8>) _executeJson;
  late final Pointer<Uint8> Function(Pointer<Void>) _snapshotJson;
  late final Pointer<Uint8> Function() _providersJson;
  late final Pointer<Uint8> Function(Pointer<Uint8>) _redactText;
  late final void Function(Pointer<Uint8>) _stringFree;
  late final Pointer<Uint8> Function(int) _bytesAlloc;
  late final void Function(Pointer<Uint8>, int) _bytesFree;

  /// Opens the native `capstudio_bridge` dynamic library from [libraryPath] or
  /// discovers it from `CAPSTUDIO_BRIDGE_LIB` / standard platform library names.
  factory CapStudioNativeBridge.open({String? libraryPath}) {
    final List<String> candidates = <String>[
      if (libraryPath != null && libraryPath.isNotEmpty) libraryPath,
      if ((Platform.environment['CAPSTUDIO_BRIDGE_LIB'] ?? '').isNotEmpty)
        Platform.environment['CAPSTUDIO_BRIDGE_LIB']!,
      ..._defaultPlatformCandidates(),
    ];

    Object? lastError;
    for (final String path in candidates) {
      try {
        return CapStudioNativeBridge._(DynamicLibrary.open(path));
      } catch (err) {
        lastError = err;
      }
    }
    if (Platform.isIOS || Platform.isMacOS) {
      try {
        return CapStudioNativeBridge._(DynamicLibrary.process());
      } catch (err) {
        lastError = err;
      }
    }
    throw StateError(
      'Unable to load capstudio_bridge native library from $candidates: $lastError',
    );
  }

  static List<String> _defaultPlatformCandidates() {
    final String cargoTarget = Platform.environment['CARGO_TARGET_DIR'] ?? '';
    final String libName = Platform.isWindows
        ? 'capstudio_bridge.dll'
        : Platform.isMacOS
            ? 'libcapstudio_bridge.dylib'
            : 'libcapstudio_bridge.so';

    return <String>[
      if (cargoTarget.isNotEmpty) '$cargoTarget/release/$libName',
      if (cargoTarget.isNotEmpty) '$cargoTarget/debug/$libName',
      libName,
    ];
  }

  /// Creates a new live Rust engine session. Call [CapStudioEngineSession.dispose]
  /// when finished to release native memory.
  CapStudioEngineSession createSession() {
    final Pointer<Void> handle = _engineNew();
    if (handle == nullptr) {
      throw StateError('capstudio_engine_new returned null handle');
    }
    return CapStudioEngineSession._(this, handle);
  }

  /// Returns live provider descriptors from Rust `ProviderRegistry::with_defaults()`.
  Map<String, Object?> listProviders() {
    final String raw = _takeRustString(_providersJson());
    return jsonDecode(raw) as Map<String, Object?>;
  }

  /// Redacts API keys, Bearer tokens, emails, and user paths via Rust diagnostics.
  String redactText(String input) {
    return _withCString(input, (Pointer<Uint8> ptr) {
      final Pointer<Uint8> out = _redactText(ptr);
      if (out == nullptr) {
        throw StateError('capstudio_redact_text returned null');
      }
      return _takeRustString(out);
    });
  }

  T _withCString<T>(String value, T Function(Pointer<Uint8>) action) {
    final Uint8List encoded = utf8.encode(value);
    final int len = encoded.length + 1;
    final Pointer<Uint8> ptr = _bytesAlloc(len);
    if (ptr == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $len bytes');
    }
    try {
      final Uint8List view = ptr.asTypedList(len);
      view.setAll(0, encoded);
      view[encoded.length] = 0;
      return action(ptr);
    } finally {
      _bytesFree(ptr, len);
    }
  }

  String _takeRustString(Pointer<Uint8> ptr) {
    if (ptr == nullptr) {
      throw StateError('Rust FFI returned null string pointer');
    }
    try {
      int length = 0;
      while (ptr[length] != 0) {
        length++;
      }
      final Uint8List bytes = Uint8List.fromList(ptr.asTypedList(length));
      return utf8.decode(bytes);
    } finally {
      _stringFree(ptr);
    }
  }
}

/// Live Rust `TimelineEngine` + `ProjectStore` session bound over `dart:ffi`.
class CapStudioEngineSession {
  CapStudioEngineSession._(this._bridge, this._handle);

  final CapStudioNativeBridge _bridge;
  Pointer<Void> _handle;

  bool get isDisposed => _handle == nullptr;

  /// Executes a JSON-encoded `TimelineCommand` on the live Rust engine.
  Map<String, Object?> executeCommand(Map<String, Object?> command) {
    _ensureOpen();
    final String payload = jsonEncode(command);
    final String raw = _bridge._withCString(
      payload,
      (Pointer<Uint8> ptr) => _bridge._takeRustString(
        _bridge._executeJson(_handle, ptr),
      ),
    );
    return jsonDecode(raw) as Map<String, Object?>;
  }

  /// Reads the current revision, counts, and full timeline snapshot from Rust.
  Map<String, Object?> snapshot() {
    _ensureOpen();
    final String raw = _bridge._takeRustString(_bridge._snapshotJson(_handle));
    return jsonDecode(raw) as Map<String, Object?>;
  }

  /// Releases the underlying Rust engine handle. Safe to call multiple times.
  void dispose() {
    if (_handle != nullptr) {
      _bridge._engineFree(_handle);
      _handle = nullptr;
    }
  }

  void _ensureOpen() {
    if (_handle == nullptr) {
      throw StateError('CapStudioEngineSession has already been disposed');
    }
  }
}
