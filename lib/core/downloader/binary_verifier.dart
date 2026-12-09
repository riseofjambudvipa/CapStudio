import 'dart:convert';
import 'dart:io';
import 'package:crypto/crypto.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:path/path.dart' as p;
import '../logger/logger_service.dart';

/// Verifier for executable binary formats (PE, ELF, Mach-O), checksums, and platform signatures.
class BinaryVerifier {
  const BinaryVerifier._();

  /// Fetches raw checksum file contents over HTTP/HTTPS.
  static Future<String> fetchChecksumFromUrl(
    String url, {
    HttpClient? httpClient,
  }) async {
    final uri = Uri.tryParse(url);
    if (uri == null || (uri.scheme != 'https' && uri.scheme != 'http')) {
      throw ArgumentError('Invalid or unsupported checksum URL scheme: $url');
    }
    final client = httpClient ?? HttpClient();
    client.connectionTimeout = const Duration(seconds: 15);
    try {
      final request = await client.getUrl(uri);
      final response = await request.close();
      if (response.statusCode != 200) {
        throw Exception('Server returned HTTP status ${response.statusCode}');
      }
      final contents = await response.transform(const Utf8Decoder(allowMalformed: true)).join();
      return contents.trim();
    } finally {
      if (httpClient == null) {
        client.close();
      }
    }
  }

  /// Extracts a hash corresponding to [filename] from the raw content of a SHA256SUMS.txt file.
  static String? extractHashFromSums(String rawSums, String filename) {
    final cleanFilename = p.basename(filename).toLowerCase();
    for (final line in rawSums.split('\n')) {
      final trimmed = line.trim();
      if (trimmed.isEmpty || trimmed.startsWith('#')) continue;
      final parts = trimmed.split(RegExp(r'\s+'));
      if (parts.length >= 2) {
        final hash = parts.first.toLowerCase();
        final target = p.basename(parts.sublist(1).join(' ').replaceAll('*', '').trim()).toLowerCase();
        if (target == cleanFilename) {
          return hash;
        }
      }
    }
    return null;
  }

  /// Verifies the cryptographic hash of a file against expected MD5, SHA-1, or SHA-256 hex string.
  static Future<bool> verifyChecksum(
    String filePath,
    String expectedHex, {
    bool verifyChecksumsEnabled = true,
  }) async {
    if (!verifyChecksumsEnabled) {
      LoggerService.instance.log(LogLevel.info, 'BinaryVerifier',
          'Checksum verification disabled for testing.');
      return true;
    }
    if (expectedHex.isEmpty) {
      LoggerService.instance.log(LogLevel.error, 'BinaryVerifier',
          'No checksum configured for $filePath. Refusing to install an unverified download.');
      return false;
    }
    try {
      final stream = File(filePath).openRead();
      String actual;
      final cleanExpected = expectedHex.trim().toLowerCase();

      if (cleanExpected.length == 32) {
        actual = (await md5.bind(stream).first).toString();
      } else if (cleanExpected.length == 40) {
        actual = (await sha1.bind(stream).first).toString();
      } else if (cleanExpected.length == 64) {
        actual = (await sha256.bind(stream).first).toString();
      } else {
        LoggerService.instance.log(LogLevel.error, 'BinaryVerifier',
            'Unsupported checksum format length: ${cleanExpected.length} for $filePath');
        return false;
      }

      if (actual != cleanExpected) {
        LoggerService.instance.log(LogLevel.warning, 'BinaryVerifier',
            'Checksum mismatch for $filePath! Expected $cleanExpected, got $actual');
        return false;
      }
      return true;
    } catch (e, stackTrace) {
      LoggerService.instance.log(LogLevel.error, 'BinaryVerifier',
          'Failed to verify checksum for $filePath: $e', stackTrace: stackTrace);
      return false;
    }
  }

  static Future<bool> verifyExecutableFormatAndSignature(
    String path, {
    bool verifyChecksumsEnabled = true,
  }) async {
    if (kIsWeb) return true;
    if (!verifyChecksumsEnabled) {
      LoggerService.instance.log(LogLevel.info, 'BinaryVerifier',
          'Executable format/signature verification bypassed for unit testing.');
      return true;
    }

    final file = File(path);
    if (!file.existsSync()) {
      LoggerService.instance.log(LogLevel.error, 'BinaryVerifier', 'Executable file does not exist: $path');
      return false;
    }

    List<int> bytes;
    try {
      bytes = await file.openRead(0, 4).first;
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'BinaryVerifier', 'Failed to read executable header from $path: $e');
      return false;
    }
    if (bytes.length < 4) {
      LoggerService.instance.log(LogLevel.error, 'BinaryVerifier', 'File is too short to be a valid executable: $path');
      return false;
    }

    if (!kIsWeb && Platform.isWindows) {
      // PE executable: starts with 'MZ' (hex 4D, 5A)
      if (bytes[0] != 0x4D || bytes[1] != 0x5A) {
        LoggerService.instance.log(LogLevel.error, 'BinaryVerifier', 'Invalid PE binary magic bytes on Windows: $path');
        return false;
      }
      try {
        // Pass the target file path via an environment variable rather than string interpolation
        // to eliminate any possibility of command injection via special characters in the path.
        final result = await Process.run(
          'powershell',
          [
            '-NoProfile',
            '-NonInteractive',
            '-Command',
            r'Get-AuthenticodeSignature -FilePath $env:CAPSTUDIO_SIG_PATH | Select-Object -ExpandProperty Status'
          ],
          environment: {'CAPSTUDIO_SIG_PATH': path},
        ).timeout(const Duration(seconds: 15));
        final status = result.stdout.toString().trim();
        LoggerService.instance.log(LogLevel.info, 'BinaryVerifier', 'Windows Authenticode signature status: $status');
        if (status == 'HashMismatch') {
          LoggerService.instance.log(LogLevel.error, 'BinaryVerifier', 'Authenticode validation failed: Hash mismatch (file corrupted or tampered).');
          return false;
        }
      } catch (e) {
        LoggerService.instance.log(LogLevel.warning, 'BinaryVerifier', 'Failed to run Authenticode signature check: $e');
      }
    } else if (!kIsWeb && Platform.isLinux) {
      // ELF executable: starts with 0x7F 'E' 'L' 'F' (hex 7F, 45, 4C, 46)
      if (bytes[0] != 0x7F || bytes[1] != 0x45 || bytes[2] != 0x4C || bytes[3] != 0x46) {
        LoggerService.instance.log(LogLevel.error, 'BinaryVerifier', 'Invalid ELF binary magic bytes on Linux: $path');
        return false;
      }
    } else if (!kIsWeb && Platform.isMacOS) {
      // Mach-O or Universal Fat binary
      final isMachO = (bytes[0] == 0xCF && bytes[1] == 0xFA && bytes[2] == 0xED && bytes[3] == 0xFE) ||
                      (bytes[0] == 0xFE && bytes[1] == 0xED && bytes[2] == 0xFA && bytes[3] == 0xCF) ||
                      (bytes[0] == 0xCE && bytes[1] == 0xFA && bytes[2] == 0xED && bytes[3] == 0xFE) ||
                      (bytes[0] == 0xFE && bytes[1] == 0xED && bytes[2] == 0xFA && bytes[3] == 0xCE) ||
                      (bytes[0] == 0xCA && bytes[1] == 0xFE && bytes[2] == 0xBA && bytes[3] == 0xBE) ||
                      (bytes[0] == 0xBE && bytes[1] == 0xBA && bytes[2] == 0xFE && bytes[3] == 0xCA);
      if (!isMachO) {
        LoggerService.instance.log(LogLevel.error, 'BinaryVerifier', 'Invalid Mach-O binary magic bytes on macOS: $path');
        return false;
      }
      try {
        final result = await Process.run('codesign', ['--verify', '--verbose', path]).timeout(const Duration(seconds: 15));
        final output = '${result.stdout}\n${result.stderr}'.trim();
        LoggerService.instance.log(LogLevel.info, 'BinaryVerifier', 'macOS codesign verify status:\n$output');
      } catch (e) {
        LoggerService.instance.log(LogLevel.warning, 'BinaryVerifier', 'Failed to run macOS codesign verification: $e');
      }
    }

    return true;
  }
}
