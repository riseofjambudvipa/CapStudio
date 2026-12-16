// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Real Media Disk Import, Native File Picker & Rust FFI Probe
// Module:      apps/capstudio_app/lib/features/studio/media_import_service.dart
// Purpose:     Validates local media paths, invokes native desktop file pickers
//              with headless in-app fallback, generates real sample AV1+Opus
//              MP4s via Rust FFI, probes ISO BMFF metadata, and extracts audio
//              waveform peaks with zero extra pub dependencies.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:io';

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_native_bridge.dart';
import '../../core/theme/studio_glass.dart';

/// Injectable process runner signature for native desktop file-picker helpers.
typedef NativeProcessRunner = Future<ProcessResult> Function(
  String executable,
  List<String> arguments,
);

/// Verified disk media probe summary returned by [MediaImportService.importAndProbe].
class Mp4ProbeResult {
  const Mp4ProbeResult({
    required this.ok,
    this.path = '',
    this.fileName = '',
    this.codec = '',
    this.audioCodec,
    this.width = 0,
    this.height = 0,
    this.durationMs = 0,
    this.frameCount = 0,
    this.fileSizeBytes = 0,
    this.hasFtyp = false,
    this.hasMoov = false,
    this.hasMdat = false,
    this.boxes = const <Mp4BoxSummary>[],
    this.tracks = const <Map<String, Object?>>[],
    this.waveform,
    this.error,
  });

  factory Mp4ProbeResult.failure({required String path, required String error}) =>
      Mp4ProbeResult(ok: false, path: path, fileName: _basename(path), error: error);

  final bool ok;
  final String path;
  final String fileName;
  final String codec;
  final String? audioCodec;
  final int width;
  final int height;
  final int durationMs;
  final int frameCount;
  final int fileSizeBytes;
  final bool hasFtyp;
  final bool hasMoov;
  final bool hasMdat;
  final List<Mp4BoxSummary> boxes;
  final List<Map<String, Object?>> tracks;
  final WaveformPeaksResult? waveform;
  final String? error;

  String get resolutionLabel => (width > 0 && height > 0) ? '${width}x$height' : 'Audio';

  String get durationLabel {
    if (durationMs <= 0) return '0.0s';
    if (durationMs < 60000) return '${(durationMs / 1000.0).toStringAsFixed(1)}s';
    final int secs = durationMs ~/ 1000;
    return '${(secs ~/ 60).toString().padLeft(2, '0')}:${(secs % 60).toString().padLeft(2, '0')}';
  }

  String get fileSizeLabel {
    if (fileSizeBytes < 1024) return '$fileSizeBytes B';
    if (fileSizeBytes < 1024 * 1024) return '${(fileSizeBytes / 1024.0).toStringAsFixed(1)} KB';
    if (fileSizeBytes < 1024 * 1024 * 1024) {
      return '${(fileSizeBytes / (1024.0 * 1024.0)).toStringAsFixed(1)} MB';
    }
    return '${(fileSizeBytes / (1024.0 * 1024.0 * 1024.0)).toStringAsFixed(2)} GB';
  }

  String get compactBadgeLabel =>
      '$resolutionLabel · ${codec.isEmpty ? 'unknown' : codec} · $durationLabel · $fileSizeLabel';

  static String _basename(String rawPath) {
    final String trimmed = rawPath.trim();
    if (trimmed.isEmpty) return '';
    final List<String> parts = trimmed.split(RegExp(r'[/\\]'));
    for (int i = parts.length - 1; i >= 0; i--) {
      if (parts[i].isNotEmpty) return parts[i];
    }
    return trimmed;
  }
}

/// Zero-dependency disk media import, path validation, native picker, and
/// Rust FFI MP4 probe + waveform extraction service.
class MediaImportService {
  MediaImportService({
    CapStudioEngineService? engineService,
    this.libraryPath,
    this.allowNativePicker = true,
    NativeProcessRunner? processRunner,
  })  : _ownsEngine = engineService == null,
        _engine = engineService ?? CapStudioEngineService(),
        _processRunner = processRunner ?? Process.run;

  final bool _ownsEngine;
  final CapStudioEngineService _engine;
  final String? libraryPath;
  final bool allowNativePicker;
  final NativeProcessRunner _processRunner;

  /// Validates [rawPath] against empty input, NUL bytes, and `..` traversal.
  static String? validateMediaPath(String rawPath) {
    final String trimmed = rawPath.trim();
    if (trimmed.isEmpty) return 'Media path must not be empty.';
    if (trimmed.contains('\u0000')) return 'Media path contains an invalid NUL character.';
    if (trimmed.split(RegExp(r'[/\\]')).any((String s) => s == '..')) {
      return 'Path traversal ("..") is not permitted.';
    }
    return null;
  }

  /// Ensures the underlying Rust native engine bridge is initialized.
  bool ensureEngineReady() => _engine.isNativeLoaded || _engine.initialize(libraryPath: libraryPath);

  /// Validates, probes [rawPath] via Rust FFI, and extracts audio waveform peaks when available.
  Future<Mp4ProbeResult> importAndProbe(String rawPath, {int waveformBuckets = 64}) async {
    final String? validationError = validateMediaPath(rawPath);
    if (validationError != null) return Mp4ProbeResult.failure(path: rawPath, error: validationError);

    final String cleanPath = rawPath.trim();
    final File file = File(cleanPath);
    if (!file.existsSync()) {
      return Mp4ProbeResult.failure(path: cleanPath, error: 'Media file not found: $cleanPath');
    }
    if (!ensureEngineReady()) {
      return Mp4ProbeResult.failure(
        path: cleanPath,
        error: _engine.lastError ?? 'Native CapStudio media engine is unavailable.',
      );
    }
    if (cleanPath.toLowerCase().endsWith('.wav')) return _importWav(cleanPath, file, waveformBuckets);

    final MediaProbeResult probe = await _engine.probeMedia(cleanPath);
    if (!probe.ok) {
      return Mp4ProbeResult.failure(path: cleanPath, error: probe.error ?? 'Failed to probe media container.');
    }

    final (int width, int height) = _extractVideoDimensions(probe.tracks);
    final WaveformPeaksResult? waveform = await _tryExtractWaveform(cleanPath, bucketCount: waveformBuckets);
    return Mp4ProbeResult(
      ok: true,
      path: probe.path.isNotEmpty ? probe.path : cleanPath,
      fileName: Mp4ProbeResult._basename(cleanPath),
      codec: probe.codec,
      audioCodec: probe.audioCodec,
      width: width,
      height: height,
      durationMs: probe.durationMs,
      frameCount: probe.frameCount,
      fileSizeBytes: probe.fileSizeBytes,
      hasFtyp: probe.hasFtyp,
      hasMoov: probe.hasMoov,
      hasMdat: probe.hasMdat,
      boxes: probe.boxes,
      tracks: probe.tracks,
      waveform: waveform,
    );
  }

  /// Generates a real AV1+Opus sample `.mp4` on disk via Rust FFI.
  Future<SampleMp4ExportResult> generateSampleMp4({
    String? outputPath,
    int width = 320,
    int height = 180,
    int fps = 30,
    int frameCount = 6,
    bool includeAudio = true,
  }) async {
    final String targetPath;
    if (outputPath != null) {
      final String? validationError = validateMediaPath(outputPath);
      if (validationError != null) return SampleMp4ExportResult(ok: false, error: validationError);
      targetPath = outputPath.trim();
    } else {
      final int stamp = DateTime.now().microsecondsSinceEpoch;
      targetPath = '${Directory.systemTemp.path}${Platform.pathSeparator}capstudio_sample_$stamp.mp4';
    }
    if (!ensureEngineReady()) {
      return SampleMp4ExportResult(
        ok: false,
        error: _engine.lastError ?? 'Native CapStudio media engine is unavailable.',
      );
    }
    return _engine.exportSampleMp4(
      targetPath,
      params: <String, Object?>{
        'width': width,
        'height': height,
        'fps': fps,
        'frame_count': frameCount,
        'include_audio': includeAudio,
        'verify_parity': true,
      },
    );
  }

  /// 1-click helper: generates a real sample `.mp4` via Rust and probes it.
  Future<Mp4ProbeResult> generateAndImportSampleMp4({
    String? outputPath,
    int width = 320,
    int height = 180,
    int fps = 30,
    int frameCount = 6,
    bool includeAudio = true,
  }) async {
    final SampleMp4ExportResult exported = await generateSampleMp4(
      outputPath: outputPath,
      width: width,
      height: height,
      fps: fps,
      frameCount: frameCount,
      includeAudio: includeAudio,
    );
    if (!exported.ok) {
      return Mp4ProbeResult.failure(path: outputPath ?? '', error: exported.error ?? 'Failed to generate sample MP4.');
    }
    return importAndProbe(exported.outputPath);
  }

  /// Attempts native desktop file picker (`zenity`/`kdialog` on Linux, `osascript` on macOS).
  Future<String?> pickMediaFilePath() async {
    if (!allowNativePicker) return null;
    if (Platform.isLinux) {
      final bool hasDisplay = (Platform.environment['DISPLAY'] ?? '').isNotEmpty ||
          (Platform.environment['WAYLAND_DISPLAY'] ?? '').isNotEmpty;
      if (!hasDisplay) return null;
      final String? zenityPath = await _tryPicker('zenity', const <String>[
        '--file-selection',
        '--title=Import Media',
        '--file-filter=Media files | *.mp4 *.mov *.m4v *.wav',
      ]);
      if (zenityPath != null) return zenityPath;
      return _tryPicker('kdialog', const <String>['--getopenfilename', '.', '*.mp4 *.mov *.m4v *.wav|Media files']);
    }
    if (Platform.isMacOS) {
      return _tryPicker('osascript', const <String>[
        '-e',
        'POSIX path of (choose file of type {"public.movie","public.audio"} with prompt "Import Media")',
      ]);
    }
    return null;
  }

  void dispose() {
    if (_ownsEngine) _engine.dispose();
  }

  Future<Mp4ProbeResult> _importWav(String cleanPath, File file, int waveformBuckets) async {
    final WaveformPeaksResult waveform =
        await _engine.extractWaveformPeaks(cleanPath, bucketCount: waveformBuckets);
    if (!waveform.ok) {
      return Mp4ProbeResult.failure(path: cleanPath, error: waveform.error ?? 'Failed to extract WAV waveform peaks.');
    }
    return Mp4ProbeResult(
      ok: true,
      path: cleanPath,
      fileName: Mp4ProbeResult._basename(cleanPath),
      codec: 'pcm',
      audioCodec: 'pcm',
      durationMs: waveform.durationMs,
      frameCount: waveform.frameCount,
      fileSizeBytes: file.lengthSync(),
      waveform: waveform,
    );
  }

  Future<WaveformPeaksResult?> _tryExtractWaveform(String cleanPath, {required int bucketCount}) async {
    try {
      final WaveformPeaksResult result = await _engine.extractWaveformPeaks(cleanPath, bucketCount: bucketCount);
      return result.ok ? result : null;
    } catch (_) {
      return null;
    }
  }

  Future<String?> _tryPicker(String executable, List<String> args) async {
    try {
      final ProcessResult result = await _processRunner(executable, args);
      if (result.exitCode != 0) return null;
      final String selected = (result.stdout as String? ?? '').trim();
      return (selected.isEmpty || validateMediaPath(selected) != null) ? null : selected;
    } catch (_) {
      return null;
    }
  }

  static (int, int) _extractVideoDimensions(List<Map<String, Object?>> tracks) {
    for (final Map<String, Object?> track in tracks) {
      final int w = _asInt(track['width']);
      final int h = _asInt(track['height']);
      if (track['kind'] == 'video' && w > 0 && h > 0) return (w, h);
    }
    for (final Map<String, Object?> track in tracks) {
      final int w = _asInt(track['width']);
      final int h = _asInt(track['height']);
      if (w > 0 && h > 0) return (w, h);
    }
    return (0, 0);
  }

  static int _asInt(Object? value) => value is int ? value : (value is num ? value.toInt() : 0);
}

/// In-app Liquid Glass media import dialog (path entry + 1-click Sample MP4).
Future<Mp4ProbeResult?> showStudioMediaImportDialog({
  required BuildContext context,
  required MediaImportService service,
}) {
  return showDialog<Mp4ProbeResult>(
    context: context,
    builder: (BuildContext _) => _StudioMediaImportDialog(service: service),
  );
}

class _StudioMediaImportDialog extends StatefulWidget {
  const _StudioMediaImportDialog({required this.service});
  final MediaImportService service;

  @override
  State<_StudioMediaImportDialog> createState() => _StudioMediaImportDialogState();
}

class _StudioMediaImportDialogState extends State<_StudioMediaImportDialog> {
  final TextEditingController _pathController = TextEditingController();
  bool _busy = false;
  String? _errorText;

  @override
  void dispose() {
    _pathController.dispose();
    super.dispose();
  }

  Future<void> _runImport(Future<Mp4ProbeResult> Function() action) async {
    setState(() {
      _busy = true;
      _errorText = null;
    });
    final Mp4ProbeResult result = await action();
    if (!mounted) return;
    if (result.ok) {
      Navigator.of(context).pop(result);
    } else {
      setState(() {
        _busy = false;
        _errorText = result.error ?? 'Unable to import media file.';
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return Dialog(
      backgroundColor: Colors.transparent,
      insetPadding: const EdgeInsets.all(20),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 460),
        child: StudioGlassPanel(
          radius: 20,
          padding: const EdgeInsets.all(18),
          color: StudioTokens.bgWindow,
          borderColor: StudioTokens.borderSpecular,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Row(
                  children: <Widget>[
                    const Icon(Icons.video_file_outlined, size: 18, color: StudioTokens.accentCyan),
                    const SizedBox(width: 8),
                    const Expanded(
                      child: Text(
                        'Import Media',
                        style: TextStyle(color: StudioTokens.textPrimary, fontSize: 15, fontWeight: FontWeight.w600),
                      ),
                    ),
                    IconButton(
                      onPressed: _busy ? null : () => Navigator.of(context).pop(),
                      icon: const Icon(Icons.close_rounded, size: 18, color: StudioTokens.textSecondary),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                TextField(
                  key: const ValueKey<String>('media_import_path_field'),
                  controller: _pathController,
                  enabled: !_busy,
                  style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12.5),
                  decoration: InputDecoration(
                    hintText: '/path/to/clip.mp4 or audio.wav',
                    hintStyle: const TextStyle(color: StudioTokens.textMuted),
                    filled: true,
                    fillColor: StudioTokens.bgStage,
                    border: OutlineInputBorder(
                      borderRadius: BorderRadius.circular(12),
                      borderSide: const BorderSide(color: StudioTokens.borderGlass),
                    ),
                  ),
                  onSubmitted: (_) => _busy ? null : _runImport(() => widget.service.importAndProbe(_pathController.text)),
                ),
                if (_errorText != null) ...<Widget>[
                  const SizedBox(height: 8),
                  Text(
                    _errorText!,
                    key: const ValueKey<String>('media_import_error_text'),
                    style: const TextStyle(color: StudioTokens.accentRose, fontSize: 11.5),
                  ),
                ],
                const SizedBox(height: 14),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  alignment: WrapAlignment.end,
                  children: <Widget>[
                    StudioGlassActionChip(
                      key: const ValueKey<String>('media_import_sample_btn'),
                      icon: Icons.movie_creation_outlined,
                      label: _busy ? 'Working...' : 'Import Sample MP4',
                      accent: StudioTokens.accentCyan,
                      onTap: _busy ? null : () => _runImport(widget.service.generateAndImportSampleMp4),
                    ),
                    StudioGradientButton(
                      key: const ValueKey<String>('media_import_submit_btn'),
                      label: 'Probe & Import',
                      compact: true,
                      onPressed: _busy
                          ? () {}
                          : () => _runImport(() => widget.service.importAndProbe(_pathController.text)),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
