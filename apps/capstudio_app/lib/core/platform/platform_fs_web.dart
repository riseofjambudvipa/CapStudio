// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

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

String get platformPathSeparator => '/';
String get platformSystemTempPath => '/tmp';
String platformEnv(String key) => '';
bool get platformIsLinux => false;
bool get platformIsMacOS => false;
bool get platformIsWindows => false;

bool platformFileExistsSync(String path) => false;
int platformFileLengthSync(String path) => 0;

String platformReadFileAsStringSync(String path) {
  throw UnsupportedError('Local filesystem reads are unavailable on Web ($path).');
}

Future<Uint8List?> platformReadFileBytes(String path) async => null;

String platformDirPath(Object dirOrPath) => dirOrPath.toString();

Future<PlatformProcessResult> platformRunProcess(
  String executable,
  List<String> arguments,
) async {
  return const PlatformProcessResult(
    exitCode: 127,
    stdout: '',
    stderr: 'Native processes are unavailable on Web.',
  );
}

List<int> platformGzipDecode(List<int> bytes) => throw UnsupportedError('Gzip decode via dart:io is unavailable on Web.');
