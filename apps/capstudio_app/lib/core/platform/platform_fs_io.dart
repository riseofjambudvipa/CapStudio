// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';
import 'dart:typed_data';

/// Minimal cross-platform process result compatible with Web and IO builds.
class PlatformProcessResult {
  const PlatformProcessResult({
    required this.exitCode,
    required this.stdout,
    required this.stderr,
  });

  final int exitCode;
  final Object? stdout;
  final Object? stderr;
}

String get platformPathSeparator => Platform.pathSeparator;
String get platformSystemTempPath => Directory.systemTemp.path;
String platformEnv(String key) => Platform.environment[key] ?? '';
bool get platformIsLinux => Platform.isLinux;
bool get platformIsMacOS => Platform.isMacOS;
bool get platformIsWindows => Platform.isWindows;

bool platformFileExistsSync(String path) => File(path).existsSync();
int platformFileLengthSync(String path) => File(path).lengthSync();
String platformReadFileAsStringSync(String path) => File(path).readAsStringSync();

Future<Uint8List?> platformReadFileBytes(String path) async {
  final File file = File(path);
  if (!await file.exists()) return null;
  return file.readAsBytes();
}

String platformDirPath(Object dirOrPath) =>
    dirOrPath is Directory ? dirOrPath.path : dirOrPath.toString();

Future<PlatformProcessResult> platformRunProcess(
  String executable,
  List<String> arguments,
) async {
  final ProcessResult res = await Process.run(executable, arguments);
  return PlatformProcessResult(
    exitCode: res.exitCode,
    stdout: res.stdout,
    stderr: res.stderr,
  );
}

List<int> platformGzipDecode(List<int> bytes) => gzip.decode(bytes);
