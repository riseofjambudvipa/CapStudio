// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Web fallback bindings for [StudioProjectStore] (in-memory store active).
class NativeStorageBindings {
  const NativeStorageBindings._(this.loadedLibraryPath);

  final String loadedLibraryPath;

  static NativeStorageBindings? tryOpen({String? libraryPath}) => null;

  Map<String, Object?> listProjects(String dbPath) => const <String, Object?>{'ok': false, 'error': 'Web in-memory mode'};
  Map<String, Object?> saveProject(String dbPath, String payloadJson) => const <String, Object?>{'ok': false, 'error': 'Web in-memory mode'};
  Map<String, Object?> loadProject(String dbPath, String id) => const <String, Object?>{'ok': false, 'error': 'Web in-memory mode'};
  Map<String, Object?> deleteProject(String dbPath, String id) => const <String, Object?>{'ok': false, 'error': 'Web in-memory mode'};
}
