// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'studio_project_store.dart';

typedef _TwoStrNative = Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>);
typedef _TwoStrDart = Pointer<Uint8> Function(Pointer<Uint8>, Pointer<Uint8>);
typedef _OneStrNative = Pointer<Uint8> Function(Pointer<Uint8>);
typedef _OneStrDart = Pointer<Uint8> Function(Pointer<Uint8>);
typedef _StringFreeNative = Void Function(Pointer<Uint8>);
typedef _StringFreeDart = void Function(Pointer<Uint8>);
typedef _BytesAllocNative = Pointer<Uint8> Function(IntPtr);
typedef _BytesAllocDart = Pointer<Uint8> Function(int);
typedef _BytesFreeNative = Void Function(Pointer<Uint8>, IntPtr);
typedef _BytesFreeDart = void Function(Pointer<Uint8>, int);

/// Direct C-ABI bindings to the 4 SQLite WAL storage exports + string/byte
/// memory lifecycle symbols in `libcapstudio_bridge`.
class _NativeStorageBindings {
  _NativeStorageBindings(DynamicLibrary lib, this.loadedLibraryPath)
      : saveProjectJson = lib
            .lookup<NativeFunction<_TwoStrNative>>(
              'capstudio_storage_save_project_json',
            )
            .asFunction<_TwoStrDart>(),
        loadProjectJson = lib
            .lookup<NativeFunction<_TwoStrNative>>(
              'capstudio_storage_load_project_json',
            )
            .asFunction<_TwoStrDart>(),
        listProjectsJson = lib
            .lookup<NativeFunction<_OneStrNative>>(
              'capstudio_storage_list_projects_json',
            )
            .asFunction<_OneStrDart>(),
        deleteProjectJson = lib
            .lookup<NativeFunction<_TwoStrNative>>(
              'capstudio_storage_delete_project_json',
            )
            .asFunction<_TwoStrDart>(),
        stringFree = lib
            .lookup<NativeFunction<_StringFreeNative>>('capstudio_string_free')
            .asFunction<_StringFreeDart>(),
        bytesAlloc = lib
            .lookup<NativeFunction<_BytesAllocNative>>('capstudio_bytes_alloc')
            .asFunction<_BytesAllocDart>(),
        bytesFree = lib
            .lookup<NativeFunction<_BytesFreeNative>>('capstudio_bytes_free')
            .asFunction<_BytesFreeDart>();

  final String loadedLibraryPath;
  final _TwoStrDart saveProjectJson;
  final _TwoStrDart loadProjectJson;
  final _OneStrDart listProjectsJson;
  final _TwoStrDart deleteProjectJson;
  final _StringFreeDart stringFree;
  final _BytesAllocDart bytesAlloc;
  final _BytesFreeDart bytesFree;

  static _NativeStorageBindings? tryOpen({String? libraryPath}) {
    final List<String> candidates = libraryPath != null && libraryPath.isNotEmpty
        ? <String>[libraryPath]
        : _defaultCandidates();

    for (final String path in candidates) {
      try {
        final DynamicLibrary lib = DynamicLibrary.open(path);
        return _NativeStorageBindings(lib, path);
      } catch (_) {
        // Try next candidate library or fall back to in-memory storage.
      }
    }

    if ((libraryPath == null || libraryPath.isEmpty) &&
        (Platform.isIOS || Platform.isMacOS)) {
      try {
        return _NativeStorageBindings(DynamicLibrary.process(), 'process');
      } catch (_) {
        return null;
      }
    }
    return null;
  }

  static List<String> _defaultCandidates() {
    final String envLib = Platform.environment['CAPSTUDIO_BRIDGE_LIB'] ?? '';
    final String cargoTarget = Platform.environment['CARGO_TARGET_DIR'] ?? '';
    final String libName = Platform.isWindows
        ? 'capstudio_bridge.dll'
        : Platform.isMacOS
            ? 'libcapstudio_bridge.dylib'
            : 'libcapstudio_bridge.so';

    return <String>[
      if (envLib.isNotEmpty) envLib,
      if (cargoTarget.isNotEmpty) '$cargoTarget/release/$libName',
      if (cargoTarget.isNotEmpty) '$cargoTarget/debug/$libName',
      libName,
    ];
  }

  Map<String, Object?> callOne(_OneStrDart fn, String arg0) {
    return _withCString(arg0, (Pointer<Uint8> p0) => _decodeEnvelope(fn(p0)));
  }

  Map<String, Object?> callTwo(_TwoStrDart fn, String arg0, String arg1) {
    return _withCString(arg0, (Pointer<Uint8> p0) {
      return _withCString(arg1, (Pointer<Uint8> p1) {
        return _decodeEnvelope(fn(p0, p1));
      });
    });
  }

  T _withCString<T>(String value, T Function(Pointer<Uint8>) action) {
    final Uint8List encoded = utf8.encode(value);
    final int len = encoded.length + 1;
    final Pointer<Uint8> ptr = bytesAlloc(len);
    if (ptr == nullptr) {
      throw StateError('capstudio_bytes_alloc failed for $len bytes');
    }
    try {
      final Uint8List view = ptr.asTypedList(len);
      view.setAll(0, encoded);
      view[encoded.length] = 0;
      return action(ptr);
    } finally {
      bytesFree(ptr, len);
    }
  }

  Map<String, Object?> _decodeEnvelope(Pointer<Uint8> ptr) {
    if (ptr == nullptr) {
      throw const StudioStorageException('Native storage FFI returned null');
    }
    late final String raw;
    try {
      int length = 0;
      while (ptr[length] != 0) {
        length++;
      }
      final Uint8List bytes = Uint8List.fromList(ptr.asTypedList(length));
      raw = utf8.decode(bytes);
    } finally {
      stringFree(ptr);
    }
    final Object? decoded = jsonDecode(raw);
    if (decoded is! Map<String, Object?>) {
      throw const StudioStorageException('Malformed JSON envelope from storage');
    }
    return decoded;
  }
}
