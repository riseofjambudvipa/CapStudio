import 'dart:async';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import '../downloader/binary_downloader_service.dart';
import '../logger/logger_service.dart';
import '../settings/settings_service.dart';

/// Validator for external binary executables (whisper-cli, ffmpeg, etc.).
abstract final class ExecutableValidator {
  /// Validates that an executable at [path] runs successfully with [args].
  static Future<bool> validate(
    String path,
    List<String> args, {
    required Future<void> Function() onAvxDetected,
  }) =>
      validateExecutable(path, args, onAvxDetected: onAvxDetected);
}

/// Validates an executable binary by running it with `--help` and verifying
/// exit code, known stdout keywords, and detecting CPU AVX instruction set incompatibility.
///
/// If an AVX crash is detected on hardware lacking AVX support, [onAvxDetected]
/// is invoked to trigger the automated non-AVX fallback download pipeline.
/// UI side effects (showing a message, updating a text field, re-running
/// validation) stay with each caller via [onAvxDetected], since those are
/// specific to each screen's widgets and context.
Future<bool> validateExecutable(
  String path,
  List<String> args, {
  required Future<void> Function() onAvxDetected,
}) async {
  if (kIsWeb || Platform.isAndroid || Platform.isIOS) return false;
  try {
    final res = await Process.run(path, args, stdoutEncoding: null, stderrEncoding: null)
        .timeout(const Duration(seconds: 5));
    final stdout = (res.stdout is List<int>) ? String.fromCharCodes(res.stdout as List<int>) : res.stdout.toString();
    final stderr = (res.stderr is List<int>) ? String.fromCharCodes(res.stderr as List<int>) : res.stderr.toString();
    final combined = '$stdout\n$stderr'.toLowerCase();

    // Detect STATUS_ILLEGAL_INSTRUCTION — binary requires AVX not present on
    // this CPU. Windows reports the NTSTATUS as 0xC000001D / -1073741795; on
    // macOS/Linux a SIGILL surfaces as a negative exit code (-4), which the
    // previous check never matched, so the no-AVX recovery silently never
    // fired on those platforms.
    if (res.exitCode == -1073741795 ||
        res.exitCode == 0xC000001D ||
        res.exitCode == -4) {
      await SettingsService.instance.setForceNoAvx(true);
      await onAvxDetected();
      return false;
    }

    if (args.contains('-version')) {
      return res.exitCode == 0 && combined.contains('ffmpeg');
    }
    if (args.contains('--help') || args.contains('-h')) {
      // Validate that the output contains expected Whisper CLI usage tokens.
      return res.exitCode == 0 || res.exitCode == 1
          ? (combined.contains('usage') || combined.contains('whisper') || combined.contains('model'))
          : false;
    }
    return res.exitCode == 0 || res.exitCode == 1;
  } catch (e) {
    LoggerService.instance.debug('validateExecutable failed for $path: $e');
    return false;
  }
}

/// Triggers the shared "download the no-AVX whisper build and retry
/// validation" flow used after [onAvxDetected] fires. Kept separate from
/// the SnackBar-showing part since that's UI, not logic.
Future<void> downloadNoAvxWhisperAndRevalidate({
  required void Function(String path) onPathResolved,
  required Future<void> Function() revalidate,
}) async {
  // Always re-validate even if the download encounters an error, ensuring
  // in-flight state is cleanly cleared in the caller.
  try {
    try {
      await BinaryDownloaderService.instance.download('whisper');
      onPathResolved(SettingsService.instance.whisperCliPath ?? '');
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'ExecutableValidator',
          'No-AVX whisper download failed: $e');
    }
    await revalidate();
  } catch (e) {
    LoggerService.instance.log(LogLevel.error, 'ExecutableValidator',
        'Revalidation after no-AVX download failed: $e');
  }
}
