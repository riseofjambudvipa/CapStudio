// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Real SQLite WAL Project Persistence Store (Rust C-ABI FFI)
// Module:      apps/capstudio_app/lib/features/studio/studio_project_store.dart
// Purpose:     Binds the 4 SQLite WAL C-ABI exports from libcapstudio_bridge
//              plus capstudio_string_free (zero leaks) and exposes a reactive
//              ChangeNotifier store with graceful in-memory fallback.
// Platforms:   Windows, macOS, Linux, Android, iOS
// Invariants:  Zero hardcoded OS paths; every *mut c_char freed via
//              capstudio_string_free; every allocated buffer freed via
//              capstudio_bytes_free; <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';

import 'package:flutter/foundation.dart';

/// Exception thrown when the native SQLite WAL storage layer rejects an
/// operation (for example, path traversal or invalid project payload).
class StudioStorageException implements Exception {
  const StudioStorageException(this.message);

  final String message;

  @override
  String toString() => 'StudioStorageException: $message';
}

/// Lightweight project summary matching Rust `capstudio_storage::ProjectSummary`.
class StudioProjectSummary {
  const StudioProjectSummary({
    required this.id,
    required this.name,
    required this.updatedAtEpochMs,
  });

  factory StudioProjectSummary.fromJson(Map<String, Object?> json) {
    return StudioProjectSummary(
      id: (json['id'] as String?) ?? '',
      name: (json['name'] as String?) ?? '',
      updatedAtEpochMs: (json['updated_at_epoch_ms'] as num?)?.toInt() ?? 0,
    );
  }

  final String id;
  final String name;
  final int updatedAtEpochMs;

  Map<String, Object?> toJson() => <String, Object?>{
        'id': id,
        'name': name,
        'updated_at_epoch_ms': updatedAtEpochMs,
      };
}

/// Full project record matching Rust `capstudio_storage::ProjectRecord`.
class StudioProjectRecord {
  const StudioProjectRecord({
    required this.id,
    required this.name,
    required this.timelinePayload,
    required this.updatedAtEpochMs,
  });

  factory StudioProjectRecord.fromJson(Map<String, Object?> json) {
    final Object? rawPayload = json['timeline_payload'];
    final Map<String, Object?> payload = rawPayload is Map<String, Object?>
        ? Map<String, Object?>.unmodifiable(rawPayload)
        : rawPayload is Map
            ? Map<String, Object?>.unmodifiable(
                rawPayload.map(
                  (Object? k, Object? v) => MapEntry<String, Object?>('$k', v),
                ),
              )
            : const <String, Object?>{};
    return StudioProjectRecord(
      id: (json['id'] as String?) ?? '',
      name: (json['name'] as String?) ?? '',
      timelinePayload: payload,
      updatedAtEpochMs: (json['updated_at_epoch_ms'] as num?)?.toInt() ?? 0,
    );
  }

  final String id;
  final String name;
  final Map<String, Object?> timelinePayload;
  final int updatedAtEpochMs;

  StudioProjectSummary toSummary() => StudioProjectSummary(
        id: id,
        name: name,
        updatedAtEpochMs: updatedAtEpochMs,
      );

  Map<String, Object?> toJson() => <String, Object?>{
        'id': id,
        'name': name,
        'timeline_payload': timelinePayload,
        'updated_at_epoch_ms': updatedAtEpochMs,
      };
}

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

/// Reactive SQLite WAL project store backed by Rust `capstudio-storage` FFI,
/// with automatic in-memory fallback when the native library is unavailable.
class StudioProjectStore extends ChangeNotifier {
  StudioProjectStore({
    String? dbPath,
    String? libraryPath,
    bool autoLoad = true,
  })  : dbPath = dbPath ?? resolveDefaultDbPath(),
        _native = _NativeStorageBindings.tryOpen(libraryPath: libraryPath) {
    if (autoLoad) {
      try {
        loadProjects();
      } catch (err) {
        _lastError = err.toString();
      }
    }
  }

  /// Resolves the cross-platform user data directory path for `projects.db`.
  static String resolveDefaultDbPath() {
    final String sep = Platform.pathSeparator;
    final String xdgData = (Platform.environment['XDG_DATA_HOME'] ?? '').trim();
    if (xdgData.isNotEmpty) {
      return '$xdgData${sep}capstudio${sep}projects.db';
    }
    final String home = (Platform.environment['HOME'] ?? '').trim();
    if (home.isNotEmpty) {
      return '$home$sep.local${sep}share${sep}capstudio${sep}projects.db';
    }
    final String appData = (Platform.environment['APPDATA'] ?? '').trim();
    if (appData.isNotEmpty) {
      return '$appData${sep}capstudio${sep}projects.db';
    }
    return '${Directory.systemTemp.path}${sep}capstudio${sep}projects.db';
  }

  final String dbPath;
  final _NativeStorageBindings? _native;
  final Map<String, StudioProjectRecord> _memoryRecords =
      <String, StudioProjectRecord>{};

  List<StudioProjectSummary> _projects = const <StudioProjectSummary>[];
  String? _journalMode;
  int? _schemaVersion;
  String? _lastError;
  int _idSequence = 0;

  /// True when backed by the live Rust SQLite WAL C-ABI library.
  bool get isNativeActive => _native != null;

  /// Loaded native library path when [isNativeActive] is true.
  String? get loadedLibraryPath => _native?.loadedLibraryPath;

  /// Human-readable backend badge label.
  String get storageBackendLabel => isNativeActive ? 'SQLite WAL' : 'In-Memory';

  /// Active SQLite journal mode reported by the last native save (e.g. `wal`).
  String? get journalMode => _journalMode;

  /// Active SQLite schema version reported by the last native save.
  int? get schemaVersion => _schemaVersion;

  /// Last storage error message, if any.
  String? get lastError => _lastError;

  /// Current list of project summaries ordered most recently updated first.
  List<StudioProjectSummary> get projects =>
      List<StudioProjectSummary>.unmodifiable(_projects);

  /// Loads all project summaries ordered from most recently updated to oldest.
  List<StudioProjectSummary> loadProjects() {
    final _NativeStorageBindings? native = _native;
    if (native == null) {
      final List<StudioProjectSummary> list = _memoryRecords.values
          .map((StudioProjectRecord r) => r.toSummary())
          .toList()
        ..sort(
          (StudioProjectSummary a, StudioProjectSummary b) =>
              b.updatedAtEpochMs.compareTo(a.updatedAtEpochMs),
        );
      _projects = list;
      _lastError = null;
      notifyListeners();
      return projects;
    }

    final Map<String, Object?> env = native.callOne(
      native.listProjectsJson,
      dbPath,
    );
    final Map<String, Object?> data = _requireOkData(env);
    final List<Object?> rawList =
        (data['projects'] as List<Object?>?) ?? const <Object?>[];
    _projects = rawList
        .whereType<Map<String, Object?>>()
        .map(StudioProjectSummary.fromJson)
        .toList(growable: false);
    _lastError = null;
    notifyListeners();
    return projects;
  }

  /// Atomically saves (inserts or updates) a project record and refreshes list.
  StudioProjectRecord saveProject({
    String? id,
    required String name,
    Map<String, Object?> timelinePayload = const <String, Object?>{},
    int? updatedAtEpochMs,
  }) {
    final int nowMs = updatedAtEpochMs ?? DateTime.now().millisecondsSinceEpoch;
    final String resolvedId =
        (id != null && id.trim().isNotEmpty) ? id.trim() : _nextProjectId(nowMs);
    final StudioProjectRecord record = StudioProjectRecord(
      id: resolvedId,
      name: name,
      timelinePayload: Map<String, Object?>.unmodifiable(timelinePayload),
      updatedAtEpochMs: nowMs,
    );

    final _NativeStorageBindings? native = _native;
    if (native == null) {
      if (record.name.trim().isEmpty) {
        const StudioStorageException err = StudioStorageException(
          'project name must not be empty',
        );
        _lastError = err.message;
        throw err;
      }
      _memoryRecords[record.id] = record;
      loadProjects();
      return record;
    }

    final Map<String, Object?> env = native.callTwo(
      native.saveProjectJson,
      dbPath,
      jsonEncode(record.toJson()),
    );
    final Map<String, Object?> data = _requireOkData(env);
    _journalMode = data['journal_mode'] as String?;
    _schemaVersion = (data['schema_version'] as num?)?.toInt();
    loadProjects();
    return record;
  }

  /// Loads a full [StudioProjectRecord] by [id], or returns `null` if missing.
  StudioProjectRecord? loadProjectById(String id) {
    final _NativeStorageBindings? native = _native;
    if (native == null) {
      return _memoryRecords[id];
    }

    final Map<String, Object?> env = native.callTwo(
      native.loadProjectJson,
      dbPath,
      id,
    );
    if (env['ok'] != true) {
      final String err = (env['error'] as String?) ?? 'unknown storage error';
      if (err.toLowerCase().contains('not found')) {
        return null;
      }
      _lastError = err;
      throw StudioStorageException(err);
    }
    final Object? data = env['data'];
    if (data is! Map<String, Object?>) {
      throw const StudioStorageException('Missing project payload in response');
    }
    _lastError = null;
    return StudioProjectRecord.fromJson(data);
  }

  /// Atomically deletes a project by [id]. Returns `true` if deleted, `false`
  /// if no project existed with [id].
  bool deleteProject(String id) {
    final _NativeStorageBindings? native = _native;
    if (native == null) {
      final bool removed = _memoryRecords.remove(id) != null;
      if (removed) {
        loadProjects();
      }
      return removed;
    }

    final Map<String, Object?> env = native.callTwo(
      native.deleteProjectJson,
      dbPath,
      id,
    );
    if (env['ok'] != true) {
      final String err = (env['error'] as String?) ?? 'unknown storage error';
      if (err.toLowerCase().contains('not found')) {
        return false;
      }
      _lastError = err;
      throw StudioStorageException(err);
    }
    loadProjects();
    return true;
  }

  Map<String, Object?> _requireOkData(Map<String, Object?> envelope) {
    if (envelope['ok'] != true) {
      final String err =
          (envelope['error'] as String?) ?? 'unknown storage error';
      _lastError = err;
      throw StudioStorageException(err);
    }
    final Object? data = envelope['data'];
    if (data is! Map<String, Object?>) {
      const StudioStorageException err = StudioStorageException(
        'Missing data payload in native storage response',
      );
      _lastError = err.message;
      throw err;
    }
    return data;
  }

  String _nextProjectId(int epochMs) {
    _idSequence++;
    return 'proj-$epochMs-$_idSequence';
  }
}
