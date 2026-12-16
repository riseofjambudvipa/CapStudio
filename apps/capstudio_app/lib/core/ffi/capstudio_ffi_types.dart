// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:ffi';
import 'dart:typed_data';

import 'capstudio_ffi_bindings.dart';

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

  /// Copies a NUL-terminated UTF-8 string returned by Rust and frees it via `capstudio_string_free`.
  String takeRustString(Pointer<Uint8> ptr) {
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

/// Summary row returned inside `capstudio_storage_list_projects_json`.
class StorageProjectSummary {
  const StorageProjectSummary({
    required this.id,
    required this.name,
    required this.updatedAtEpochMs,
  });

  factory StorageProjectSummary.fromJson(Map<String, Object?> json) {
    return StorageProjectSummary(
      id: (json['id'] as String?) ?? '',
      name: (json['name'] as String?) ?? '',
      updatedAtEpochMs: _asInt(json['updated_at_epoch_ms']),
    );
  }

  final String id;
  final String name;
  final int updatedAtEpochMs;
}

/// Result of `capstudio_storage_save_project_json`.
class StorageSaveProjectResult {
  const StorageSaveProjectResult({
    required this.ok,
    this.id = '',
    this.name = '',
    this.updatedAtEpochMs = 0,
    this.journalMode = '',
    this.schemaVersion = 0,
    this.error,
  });

  factory StorageSaveProjectResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    return StorageSaveProjectResult(
      ok: json['ok'] == true,
      id: (data['id'] as String?) ?? '',
      name: (data['name'] as String?) ?? '',
      updatedAtEpochMs: _asInt(data['updated_at_epoch_ms']),
      journalMode: (data['journal_mode'] as String?) ?? '',
      schemaVersion: _asInt(data['schema_version']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String id;
  final String name;
  final int updatedAtEpochMs;
  final String journalMode;
  final int schemaVersion;
  final String? error;
}

/// Result of `capstudio_storage_load_project_json`.
class StorageLoadProjectResult {
  const StorageLoadProjectResult({
    required this.ok,
    this.id = '',
    this.name = '',
    this.timelinePayload = const <String, Object?>{},
    this.updatedAtEpochMs = 0,
    this.error,
  });

  factory StorageLoadProjectResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    return StorageLoadProjectResult(
      ok: json['ok'] == true,
      id: (data['id'] as String?) ?? '',
      name: (data['name'] as String?) ?? '',
      timelinePayload:
          (data['timeline_payload'] as Map<String, Object?>?) ??
          const <String, Object?>{},
      updatedAtEpochMs: _asInt(data['updated_at_epoch_ms']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String id;
  final String name;
  final Map<String, Object?> timelinePayload;
  final int updatedAtEpochMs;
  final String? error;
}

/// Result of `capstudio_storage_list_projects_json`.
class StorageListProjectsResult {
  const StorageListProjectsResult({
    required this.ok,
    this.count = 0,
    this.projects = const <StorageProjectSummary>[],
    this.error,
  });

  factory StorageListProjectsResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    final List<Object?> raw =
        (data['projects'] as List<Object?>?) ?? const <Object?>[];
    return StorageListProjectsResult(
      ok: json['ok'] == true,
      count: _asInt(data['count']),
      projects: raw
          .whereType<Map<String, Object?>>()
          .map(StorageProjectSummary.fromJson)
          .toList(growable: false),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final int count;
  final List<StorageProjectSummary> projects;
  final String? error;
}

/// Result of `capstudio_storage_delete_project_json`.
class StorageDeleteProjectResult {
  const StorageDeleteProjectResult({
    required this.ok,
    this.deleted = false,
    this.projectId = '',
    this.error,
  });

  factory StorageDeleteProjectResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    return StorageDeleteProjectResult(
      ok: json['ok'] == true,
      deleted: data['deleted'] == true,
      projectId: (data['project_id'] as String?) ?? '',
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final bool deleted;
  final String projectId;
  final String? error;
}

/// Single persisted setting row from `app_settings`.
class StorageSettingEntry {
  const StorageSettingEntry({
    required this.key,
    required this.valueJson,
    required this.updatedAtMs,
  });

  factory StorageSettingEntry.fromJson(Map<String, Object?> json) {
    return StorageSettingEntry(
      key: (json['key'] as String?) ?? '',
      valueJson: (json['value_json'] as String?) ?? '',
      updatedAtMs: _asInt(json['updated_at_ms']),
    );
  }

  final String key;
  final String valueJson;
  final int updatedAtMs;
}

/// Result of `capstudio_storage_set_setting_json`.
class StorageSetSettingResult {
  const StorageSetSettingResult({
    required this.ok,
    this.key = '',
    this.valueJson = '',
    this.updatedAtMs = 0,
    this.journalMode = '',
    this.schemaVersion = 0,
    this.error,
  });

  factory StorageSetSettingResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    return StorageSetSettingResult(
      ok: json['ok'] == true,
      key: (data['key'] as String?) ?? '',
      valueJson: (data['value_json'] as String?) ?? '',
      updatedAtMs: _asInt(data['updated_at_ms']),
      journalMode: (data['journal_mode'] as String?) ?? '',
      schemaVersion: _asInt(data['schema_version']),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String key;
  final String valueJson;
  final int updatedAtMs;
  final String journalMode;
  final int schemaVersion;
  final String? error;
}

/// Result of `capstudio_storage_get_setting_json` (single key or full map).
class StorageGetSettingResult {
  const StorageGetSettingResult({
    required this.ok,
    this.key,
    this.found = false,
    this.valueJson,
    this.count = 0,
    this.settings = const <String, String>{},
    this.entries = const <StorageSettingEntry>[],
    this.error,
  });

  factory StorageGetSettingResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    final Map<String, Object?> rawMap =
        (data['settings'] as Map<String, Object?>?) ?? const <String, Object?>{};
    final Map<String, String> parsedMap = <String, String>{
      for (final MapEntry<String, Object?> e in rawMap.entries)
        if (e.value is String) e.key: e.value! as String,
    };
    final List<Object?> rawEntries =
        (data['entries'] as List<Object?>?) ?? const <Object?>[];
    return StorageGetSettingResult(
      ok: json['ok'] == true,
      key: data['key'] as String?,
      found: data['found'] == true,
      valueJson: data['value_json'] as String?,
      count: _asInt(data['count']),
      settings: parsedMap,
      entries: rawEntries
          .whereType<Map<String, Object?>>()
          .map(StorageSettingEntry.fromJson)
          .toList(growable: false),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String? key;
  final bool found;
  final String? valueJson;
  final int count;
  final Map<String, String> settings;
  final List<StorageSettingEntry> entries;
  final String? error;
}

/// Result of `capstudio_subtitles_export_json`.
class SubtitleExportResult {
  const SubtitleExportResult({
    required this.ok,
    this.format = '',
    this.cueCount = 0,
    this.content = '',
    this.bytesWritten = 0,
    this.outputPath,
    this.error,
  });

  factory SubtitleExportResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    return SubtitleExportResult(
      ok: json['ok'] == true,
      format: (data['format'] as String?) ?? '',
      cueCount: _asInt(data['cue_count']),
      content: (data['content'] as String?) ?? '',
      bytesWritten: _asInt(data['bytes_written']),
      outputPath: data['output_path'] as String?,
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String format;
  final int cueCount;
  final String content;
  final int bytesWritten;
  final String? outputPath;
  final String? error;
}

/// Result of `capstudio_subtitles_import_json`.
class SubtitleImportResult {
  const SubtitleImportResult({
    required this.ok,
    this.format = '',
    this.cueCount = 0,
    this.cues = const <Map<String, Object?>>[],
    this.error,
  });

  factory SubtitleImportResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> data = _dataMap(json);
    final List<Object?> rawCues =
        (data['cues'] as List<Object?>?) ?? const <Object?>[];
    return SubtitleImportResult(
      ok: json['ok'] == true,
      format: (data['format'] as String?) ?? '',
      cueCount: _asInt(data['cue_count']),
      cues: rawCues.whereType<Map<String, Object?>>().toList(growable: false),
      error: json['error'] as String?,
    );
  }

  final bool ok;
  final String format;
  final int cueCount;
  final List<Map<String, Object?>> cues;
  final String? error;
}

Map<String, Object?> _dataMap(Map<String, Object?> json) =>
    (json['data'] as Map<String, Object?>?) ?? const <String, Object?>{};

int _asInt(Object? value) => value is num ? value.toInt() : 0;
