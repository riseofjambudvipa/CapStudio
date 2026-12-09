import 'app_dirs.dart';
// lib/core/utils/path_migration_utils.dart
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb, visibleForTesting;
import 'package:path/path.dart' as p;
import 'package:path_provider/path_provider.dart';
import '../logger/logger_service.dart';

class PathMigrationUtils {
  static String? _docPath;
  static String? _supportPath;

  @visibleForTesting
  static void setPathsForTesting({String? docPath, String? supportPath}) {
    _docPath = docPath;
    _supportPath = supportPath;
  }

  static Future<void> init() async {
    if (kIsWeb) return;
    try {
      _docPath = (await getApplicationDocumentsDirectory()).path;
      _supportPath = AppDirs.isInitialized ? AppDirs.support : Directory.systemTemp.path;
    } catch (e) {
      LoggerService.instance.debug('[PathMigrationUtils] path_provider init error: $e');
    }
  }

  /// Returns true when [path] is equal to [base] or is a descendant under it.
  /// Handles case-insensitivity on Windows with boundary checking.
  static bool _isUnder(String path, String base) {
    final isWin = !kIsWeb && Platform.isWindows;
    final cmpPath = isWin ? path.toLowerCase() : path;
    final cmpBase = isWin ? base.toLowerCase() : base;
    if (!cmpPath.startsWith(cmpBase)) return false;
    if (cmpPath.length == cmpBase.length) return true;
    final next = cmpPath[cmpBase.length];
    return next == '/' || next == '\\';
  }

  static String? toRelative(String? absPath) {
    if (absPath == null || absPath.isEmpty) return absPath;
    if (kIsWeb) return absPath;

    final cleanPath = p.normalize(absPath);
    // Slice by length instead of replaceFirst so case-only differences on
    // Windows still tokenize cleanly.
    if (_docPath != null && _isUnder(cleanPath, _docPath!)) {
      return '<DOCS>${cleanPath.substring(_docPath!.length)}';
    }
    if (_supportPath != null && _isUnder(cleanPath, _supportPath!)) {
      return '<SUPPORT>${cleanPath.substring(_supportPath!.length)}';
    }
    return cleanPath;
  }

  static String? toAbsolute(String? relPath) {
    if (relPath == null || relPath.isEmpty) return relPath;
    if (kIsWeb) return relPath;

    if (relPath.startsWith('<DOCS>')) {
      if (_docPath == null) return null;
      final sub = relPath.substring(6).replaceFirst(RegExp(r'^[/\\]'), '');
      final candidate = p.canonicalize(p.join(_docPath!, sub));
      return (p.isWithin(_docPath!, candidate) || candidate == p.canonicalize(_docPath!))
          ? candidate
          : null;
    }
    if (relPath.startsWith('<SUPPORT>')) {
      if (_supportPath == null) return null;
      final sub = relPath.substring(9).replaceFirst(RegExp(r'^[/\\]'), '');
      final candidate = p.canonicalize(p.join(_supportPath!, sub));
      return (p.isWithin(_supportPath!, candidate) || candidate == p.canonicalize(_supportPath!))
          ? candidate
          : null;
    }
    return relPath;
  }
}
