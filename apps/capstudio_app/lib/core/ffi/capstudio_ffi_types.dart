// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';
import 'dart:typed_data';

import 'capstudio_ffi_bindings.dart';

export 'capstudio_ffi_storage_models.dart';

/// Shared C-string and JSON FFI marshaling helper backed by `capstudio_bytes_alloc`,
/// `capstudio_bytes_free`, and `capstudio_string_free`.
class CapStudioFfiMarshaler {
  const CapStudioFfiMarshaler(this._bindings);

  final CapStudioFfiBindings _bindings;

  /// Decodes a Rust-allocated UTF-8 JSON C string and frees the native pointer.
  Map<String, Object?> decodeRustJson(Pointer<Uint8> ptr) {
    final String raw = takeRustString(ptr);
    return jsonDecode(raw) as Map<String, Object?>;
  }

  /// Marshals [value] as a NUL-terminated UTF-8 C string for the duration of [action].
  T withCString<T>(String value, T Function(Pointer<Uint8>) action) {
    final Uint8List encoded = utf8.encode(value);
    if (encoded.contains(0)) {
      throw ArgumentError.value(value, 'value', 'C string cannot contain interior NUL bytes');
    }
    final int len = encoded.length + 1;
    final Pointer<Uint8> ptr = _bindings.bytesAlloc(len);
    if (ptr == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $len bytes');
    }
    try {
      final Uint8List view = ptr.asTypedList(len);
      view.setAll(0, encoded);
      view[encoded.length] = 0;
      return action(ptr);
    } finally {
      _bindings.bytesFree(ptr, len);
    }
  }

  /// Maximum UTF-8 byte length accepted from a Rust FFI C-string (64 MiB).
  static const int maxRustStringBytes = 64 * 1024 * 1024;

  /// Copies a NUL-terminated UTF-8 string returned by Rust and frees it via `capstudio_string_free`.
  String takeRustString(Pointer<Uint8> ptr) {
    if (ptr == nullptr) {
      throw StateError('Rust FFI returned null string pointer');
    }
    try {
      int length = 0;
      while (length < maxRustStringBytes && ptr[length] != 0) {
        length++;
      }
      if (length >= maxRustStringBytes) {
        throw StateError('Rust FFI string exceeded 64 MiB safety cap');
      }
      final Uint8List bytes = Uint8List.fromList(ptr.asTypedList(length));
      return utf8.decode(bytes);
    } finally {
      _bindings.stringFree(ptr);
    }
  }
}

/// Live Rust `TimelineEngine` + `ProjectStore` session bound over `dart:ffi`.
class CapStudioEngineSession {
  CapStudioEngineSession.fromHandle(
    this._bindings,
    this._marshaler,
    this._handle,
  );

  final CapStudioFfiBindings _bindings;
  final CapStudioFfiMarshaler _marshaler;
  Pointer<Void> _handle;

  bool get isDisposed => _handle == nullptr;

  /// Executes a JSON-encoded `TimelineCommand` on the live Rust engine.
  Map<String, Object?> executeCommand(Map<String, Object?> command) {
    _ensureOpen();
    return _marshaler.withCString(
      jsonEncode(command),
      (Pointer<Uint8> ptr) => _marshaler.decodeRustJson(
        _bindings.executeJson(_handle, ptr),
      ),
    );
  }

  /// Reads the current revision, counts, and full timeline snapshot from Rust.
  Map<String, Object?> snapshot() {
    _ensureOpen();
    return _marshaler.decodeRustJson(_bindings.snapshotJson(_handle));
  }

  /// Releases the underlying Rust engine handle. Safe to call multiple times.
  void dispose() {
    if (_handle != nullptr) {
      _bindings.engineFree(_handle);
      _handle = nullptr;
    }
  }

  void _ensureOpen() {
    if (_handle == nullptr) {
      throw StateError('CapStudioEngineSession has already been disposed');
    }
  }
}

