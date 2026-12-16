// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_models.dart';
import 'export_studio_models.dart';
import 'subtitle_ffi_bridge.dart';

export '../../core/ffi/capstudio_ffi_models.dart'
    show ExportJobState, ExportJobStatus;
export 'export_studio_models.dart';
export 'subtitle_ffi_bridge.dart';

/// State controller for the full-window CapStudio Export Project Studio.
class ExportStudioController extends ChangeNotifier {
  ExportStudioController({
    String projectName = 'CapStudio Launch Reel',
    double durationSeconds = 60.0,
    CapStudioEngineService? engineService,
    SubtitleFfiBridge? subtitleBridge,
  })  : _projectName = projectName.trim().isEmpty ? 'Untitled Project' : projectName.trim(),
        _durationSeconds = durationSeconds.clamp(minDurationSeconds, maxDurationSeconds),
        _activeEngine = engineService,
        _activeSubBridge = subtitleBridge;

  static const double minDuckingDb = -24.0;
  static const double maxDuckingDb = 0.0;
  static const double minTruePeakDb = -3.0;
  static const double maxTruePeakDb = -0.1;
  static const double minDurationSeconds = 1.0;
  static const double maxDurationSeconds = 14400.0;
  static const int currentBundleSchemaVersion = 1;
  static const String bundleFormatTag = 'capstudio-bundle';

  CapStudioEngineService? _activeEngine;
  bool _ownsEngine = false;
  SubtitleFfiBridge? _activeSubBridge;
  bool _disposed = false;

  String _projectName;
  double _durationSeconds;
  ExportPreset _preset = ExportPreset.p1080p60;
  CodecProfile _codec = CodecProfile.h264;
  AutoReframeAspect _aspectRatio = AutoReframeAspect.landscape16x9;
  AutoReframeMode _reframeMode = AutoReframeMode.smartFaceTrack;
  AudioLufsTarget _lufsTarget = AudioLufsTarget.lufsMinus14;
  double _duckingDb = -12.0;
  double _truePeakCeilingDb = -1.0;
  bool _studioSoundEnabled = true;
  bool _audioCrossfadeEnabled = true;
  SubtitleExportFormat _subtitleFormat = SubtitleExportFormat.srt;
  bool _burnInSubtitles = true;
  double _dryRunProgress = 0.0;
  String _dryRunStatus = 'Ready for dry-run validation';
  int _nextJobSeq = 1;
  final List<BatchExportJob> _batchQueue = <BatchExportJob>[];

  double _realExportProgress = 0.0;
  String _realExportStatus = 'Ready for real disk export';
  bool _isRealExportRunning = false;
  int? _activeExportJobId;
  String? _lastExportedMp4Path;
  int _lastExportedMp4Bytes = 0;
  String? _lastExportedSubtitlePath;
  String? _lastExportError;

  String get projectName => _projectName;
  double get durationSeconds => _durationSeconds;
  ExportPreset get preset => _preset;
  CodecProfile get codec => _codec;
  AutoReframeAspect get aspectRatio => _aspectRatio;
  AutoReframeMode get reframeMode => _reframeMode;
  AudioLufsTarget get lufsTarget => _lufsTarget;
  double get duckingDb => _duckingDb;
  double get truePeakCeilingDb => _truePeakCeilingDb;
  bool get studioSoundEnabled => _studioSoundEnabled;
  bool get audioCrossfadeEnabled => _audioCrossfadeEnabled;
  SubtitleExportFormat get subtitleFormat => _subtitleFormat;
  bool get burnInSubtitles => _burnInSubtitles;
  double get dryRunProgress => _dryRunProgress;
  String get dryRunStatus => _dryRunStatus;
  List<BatchExportJob> get batchQueue => List<BatchExportJob>.unmodifiable(_batchQueue);
  double get realExportProgress => _realExportProgress;
  String get realExportStatus => _realExportStatus;
  bool get isRealExportRunning => _isRealExportRunning;
  int? get activeExportJobId => _activeExportJobId;
  String? get lastExportedMp4Path => _lastExportedMp4Path;
  int get lastExportedMp4Bytes => _lastExportedMp4Bytes;
  String? get lastExportedSubtitlePath => _lastExportedSubtitlePath;
  String? get lastExportError => _lastExportError;
  (int width, int height) get resolvedDimensions => _aspectRatio.resolveDimensions(_preset);

  ExportEstimate get currentEstimate => estimateFor(
        preset: _preset, codec: _codec, aspectRatio: _aspectRatio, durationSeconds: _durationSeconds,
      );

  /// Computes deterministic bitrate and file-size estimate for any export config.
  static ExportEstimate estimateFor({
    required ExportPreset preset,
    required CodecProfile codec,
    required AutoReframeAspect aspectRatio,
    required double durationSeconds,
  }) {
    final double clampedDur = durationSeconds.clamp(minDurationSeconds, maxDurationSeconds).toDouble();
    final (int w, int h) = aspectRatio.resolveDimensions(preset);
    final int baselinePixels = preset.shortEdge * ((preset.shortEdge * 16) ~/ 9);
    final double areaFactor = (w * h) / baselinePixels;
    final double videoMbps = double.parse((preset.baseVideoMbps * codec.bitrateFactor * areaFactor).toStringAsFixed(2));
    final double totalMbps = double.parse((videoMbps + (preset.audioKbps / 1000.0)).toStringAsFixed(2));
    final double sizeMb = double.parse(((totalMbps * clampedDur) / 8.0).toStringAsFixed(2));
    return ExportEstimate(
      width: w, height: h, fps: preset.fps, videoBitrateMbps: videoMbps,
      audioBitrateKbps: preset.audioKbps, totalBitrateMbps: totalMbps, estimatedSizeMb: sizeMb,
    );
  }

  void _safeNotify() { if (!_disposed) notifyListeners(); }

  void setProjectName(String name) {
    final String trimmed = name.trim();
    if (trimmed.isEmpty || trimmed == _projectName) return;
    _projectName = trimmed;
    _safeNotify();
  }

  void setDurationSeconds(double seconds) {
    final double clamped = seconds.clamp(minDurationSeconds, maxDurationSeconds).toDouble();
    if (clamped == _durationSeconds) return;
    _durationSeconds = clamped;
    _safeNotify();
  }

  void setPreset(ExportPreset value) {
    _preset = value;
    if (value == ExportPreset.shorts9x16) _aspectRatio = AutoReframeAspect.vertical9x16;
    _safeNotify();
  }

  void setCodec(CodecProfile value) { if (_codec != value) { _codec = value; _safeNotify(); } }
  void setAspectRatio(AutoReframeAspect value) { if (_aspectRatio != value) { _aspectRatio = value; _safeNotify(); } }
  void setReframeMode(AutoReframeMode value) { if (_reframeMode != value) { _reframeMode = value; _safeNotify(); } }
  void setLufsTarget(AudioLufsTarget value) { if (_lufsTarget != value) { _lufsTarget = value; _safeNotify(); } }
  void setStudioSoundEnabled(bool value) { if (_studioSoundEnabled != value) { _studioSoundEnabled = value; _safeNotify(); } }
  void setAudioCrossfadeEnabled(bool value) { if (_audioCrossfadeEnabled != value) { _audioCrossfadeEnabled = value; _safeNotify(); } }
  void setSubtitleFormat(SubtitleExportFormat value) { if (_subtitleFormat != value) { _subtitleFormat = value; _safeNotify(); } }
  void setBurnInSubtitles(bool value) { if (_burnInSubtitles != value) { _burnInSubtitles = value; _safeNotify(); } }

  void setDuckingDb(double value) {
    final double clamped = double.parse(value.clamp(minDuckingDb, maxDuckingDb).toStringAsFixed(1));
    if (clamped != _duckingDb) { _duckingDb = clamped; _safeNotify(); }
  }

  void setTruePeakCeilingDb(double value) {
    final double clamped = double.parse(value.clamp(minTruePeakDb, maxTruePeakDb).toStringAsFixed(1));
    if (clamped != _truePeakCeilingDb) { _truePeakCeilingDb = clamped; _safeNotify(); }
  }

  /// Generates a deterministic sample subtitle preview for the active format.
  String buildSubtitlePreview() => switch (_subtitleFormat) {
        SubtitleExportFormat.srt => '1\n00:00:00,000 --> 00:00:02,500\n$_projectName ready for export.',
        SubtitleExportFormat.vtt => 'WEBVTT\n\n00:00:00.000 --> 00:00:02.500\n$_projectName ready for export.',
        SubtitleExportFormat.ass =>
          '[Script Info]\nTitle: $_projectName\n[Events]\nDialogue: 0,0:00:00.00,0:00:02.50,Default,,0,0,0,,$_projectName ready for export.',
      };

  /// Builds a portable `.capstudio` bundle manifest JSON string without OS paths.
  String buildBundleManifestJson() {
    final ExportEstimate est = currentEstimate;
    return const JsonEncoder.withIndent('  ').convert(<String, Object?>{
      'format': bundleFormatTag,
      'schemaVersion': currentBundleSchemaVersion,
      'projectName': _projectName,
      'durationSeconds': _durationSeconds,
      'exportSettings': <String, Object?>{
        'preset': _preset.id, 'codec': _codec.id, 'aspectRatio': _aspectRatio.id,
        'reframeMode': _reframeMode.name, 'resolution': '${est.width}x${est.height}',
        'fps': est.fps, 'estimatedSizeMb': est.estimatedSizeMb,
      },
      'audioMastering': <String, Object?>{
        'lufsTarget': _lufsTarget.lufs, 'duckingDb': _duckingDb,
        'truePeakCeilingDb': _truePeakCeilingDb,
        'studioSoundEnabled': _studioSoundEnabled, 'audioCrossfadeEnabled': _audioCrossfadeEnabled,
      },
      'subtitles': <String, Object?>{'format': _subtitleFormat.name, 'burnIn': _burnInSubtitles},
      'batchQueueCount': _batchQueue.length,
    });
  }

  /// Validates a `.capstudio` JSON bundle manifest.
  static BundleValidationResult validateBundleManifest(String rawJson) {
    final List<String> errors = <String>[];
    if (rawJson.trim().isEmpty) {
      return const BundleValidationResult(
        isValid: false, errors: <String>['Manifest JSON is empty.'], summary: 'Invalid bundle: empty payload',
      );
    }
    final Object? decoded;
    try {
      decoded = jsonDecode(rawJson);
    } on FormatException catch (e) {
      return BundleValidationResult(
        isValid: false, errors: <String>['Malformed JSON: ${e.message}'], summary: 'Invalid bundle: malformed JSON',
      );
    }
    if (decoded is! Map<String, dynamic>) {
      return const BundleValidationResult(
        isValid: false, errors: <String>['Root JSON value must be an object.'], summary: 'Invalid bundle: expected JSON object',
      );
    }
    if (decoded['format'] != bundleFormatTag) errors.add('Unsupported format tag (expected "$bundleFormatTag").');
    final int? version = decoded['schemaVersion'] is int ? decoded['schemaVersion'] as int : null;
    if (version == null || version < 1 || version > currentBundleSchemaVersion) {
      errors.add('Unsupported schemaVersion (expected 1..$currentBundleSchemaVersion).');
    }
    final String? name = decoded['projectName'] is String ? (decoded['projectName'] as String).trim() : null;
    if (name == null || name.isEmpty) errors.add('Missing or blank projectName.');
    final double? duration = decoded['durationSeconds'] is num ? (decoded['durationSeconds'] as num).toDouble() : null;
    if (duration == null || duration < minDurationSeconds || duration > maxDurationSeconds) {
      errors.add('durationSeconds must be between 1 and 14400.');
    }
    if (decoded['exportSettings'] is! Map<String, dynamic>) errors.add('Missing exportSettings section.');
    if (errors.isNotEmpty) {
      return BundleValidationResult(
        isValid: false, errors: errors,
        summary: 'Invalid bundle (${errors.length} issue${errors.length == 1 ? '' : 's'})',
        projectName: name, schemaVersion: version,
      );
    }
    return BundleValidationResult(
      isValid: true, errors: const <String>[],
      summary: 'Valid .capstudio v$version bundle for "$name"', projectName: name, schemaVersion: version,
    );
  }

  /// Validates and imports a `.capstudio` bundle manifest into active state.
  BundleValidationResult importBundleManifest(String rawJson) {
    final BundleValidationResult result = validateBundleManifest(rawJson);
    if (!result.isValid) return result;
    final Map<String, dynamic> map = jsonDecode(rawJson) as Map<String, dynamic>;
    _projectName = (map['projectName'] as String).trim();
    _durationSeconds = (map['durationSeconds'] as num).toDouble().clamp(minDurationSeconds, maxDurationSeconds).toDouble();
    final Map<String, dynamic> exp = map['exportSettings'] as Map<String, dynamic>;
    _preset = ExportPreset.values.firstWhere((ExportPreset p) => p.id == exp['preset'], orElse: () => _preset);
    _codec = CodecProfile.values.firstWhere((CodecProfile c) => c.id == exp['codec'], orElse: () => _codec);
    _aspectRatio = AutoReframeAspect.values.firstWhere((AutoReframeAspect a) => a.id == exp['aspectRatio'], orElse: () => _aspectRatio);
    if (map['audioMastering'] is Map<String, dynamic>) {
      final Map<String, dynamic> aud = map['audioMastering'] as Map<String, dynamic>;
      if (aud['lufsTarget'] is num) {
        final double target = (aud['lufsTarget'] as num).toDouble();
        _lufsTarget = AudioLufsTarget.values.firstWhere((AudioLufsTarget l) => l.lufs == target, orElse: () => _lufsTarget);
      }
      if (aud['duckingDb'] is num) _duckingDb = (aud['duckingDb'] as num).toDouble().clamp(minDuckingDb, maxDuckingDb).toDouble();
      if (aud['truePeakCeilingDb'] is num) _truePeakCeilingDb = (aud['truePeakCeilingDb'] as num).toDouble().clamp(minTruePeakDb, maxTruePeakDb).toDouble();
    }
    if (map['subtitles'] is Map<String, dynamic>) {
      final Map<String, dynamic> sub = map['subtitles'] as Map<String, dynamic>;
      _subtitleFormat = SubtitleExportFormat.values.firstWhere((SubtitleExportFormat f) => f.name == sub['format'], orElse: () => _subtitleFormat);
      if (sub['burnIn'] is bool) _burnInSubtitles = sub['burnIn'] as bool;
    }
    _safeNotify();
    return result;
  }

  /// Adds a batch export job and returns it, or `null` if [label] is blank.
  BatchExportJob? addBatchJob({
    required String label, ExportPreset? preset, CodecProfile? codec,
    AutoReframeAspect? aspectRatio, SubtitleExportFormat? subtitleFormat,
    bool? burnInSubtitles, AudioLufsTarget? lufsTarget,
  }) {
    final String clean = label.trim();
    if (clean.isEmpty) return null;
    final BatchExportJob job = BatchExportJob(
      id: 'job_${_nextJobSeq++}', label: clean, preset: preset ?? _preset, codec: codec ?? _codec,
      aspectRatio: aspectRatio ?? _aspectRatio, subtitleFormat: subtitleFormat ?? _subtitleFormat,
      burnInSubtitles: burnInSubtitles ?? _burnInSubtitles, lufsTarget: lufsTarget ?? _lufsTarget,
    );
    _batchQueue.add(job);
    _safeNotify();
    return job;
  }

  BatchExportJob addCurrentConfigToBatch() =>
      addBatchJob(label: '${_preset.label} · ${_aspectRatio.label} (${_codec.label})')!;

  void addSocialPackToBatch() {
    addBatchJob(label: 'YouTube Master 16:9', preset: ExportPreset.p1080p60, aspectRatio: AutoReframeAspect.landscape16x9);
    addBatchJob(label: 'Shorts / Reels 9:16', preset: ExportPreset.shorts9x16, aspectRatio: AutoReframeAspect.vertical9x16);
    addBatchJob(label: 'Feed Square 1:1', preset: ExportPreset.p1080p60, aspectRatio: AutoReframeAspect.square1x1);
  }

  bool updateBatchJob(
    String id, {
    String? label, ExportPreset? preset, CodecProfile? codec,
    AutoReframeAspect? aspectRatio, BatchJobStatus? status, double? progress,
  }) {
    final int idx = _batchQueue.indexWhere((BatchExportJob j) => j.id == id);
    if (idx < 0 || (label != null && label.trim().isEmpty)) return false;
    _batchQueue[idx] = _batchQueue[idx].copyWith(
      label: label?.trim(), preset: preset, codec: codec, aspectRatio: aspectRatio,
      status: status, progress: progress?.clamp(0.0, 1.0).toDouble(),
    );
    _safeNotify();
    return true;
  }

  bool removeBatchJob(String id) {
    final int before = _batchQueue.length;
    _batchQueue.removeWhere((BatchExportJob j) => j.id == id);
    if (_batchQueue.length == before) return false;
    _safeNotify();
    return true;
  }

  bool moveBatchJob(int oldIndex, int newIndex) {
    if (oldIndex < 0 || oldIndex >= _batchQueue.length || newIndex < 0 || newIndex >= _batchQueue.length) return false;
    if (oldIndex == newIndex) return true;
    _batchQueue.insert(newIndex, _batchQueue.removeAt(oldIndex));
    _safeNotify();
    return true;
  }

  void clearBatchQueue() { if (_batchQueue.isNotEmpty) { _batchQueue.clear(); _safeNotify(); } }

  List<String> validateExportConfig() {
    final List<String> notes = <String>[];
    if (_preset == ExportPreset.shorts9x16 && _aspectRatio != AutoReframeAspect.vertical9x16) {
      notes.add('Shorts 9:16 preset works best with 9:16 Auto-Reframe.');
    }
    if (_truePeakCeilingDb > -0.5) notes.add('True-peak ceiling above -0.5 dBTP risks inter-sample clipping.');
    if (_burnInSubtitles && _subtitleFormat == SubtitleExportFormat.vtt) {
      notes.add('WebVTT is sidecar-first; ASS or SRT is preferred for burn-in.');
    }
    return notes;
  }

  void runDryRunExport() {
    final ExportEstimate est = currentEstimate;
    for (int i = 0; i < _batchQueue.length; i++) {
      _batchQueue[i] = _batchQueue[i].copyWith(status: BatchJobStatus.completed, progress: 1.0);
    }
    _dryRunProgress = 1.0;
    _dryRunStatus =
        'Dry-run passed: ${est.width}x${est.height} @ ${est.fps}fps (${est.estimatedSizeMb.toStringAsFixed(1)} MB, ${_lufsTarget.label})';
    _safeNotify();
  }

  void resetDryRun() {
    _dryRunProgress = 0.0;
    _dryRunStatus = 'Ready for dry-run validation';
    for (int i = 0; i < _batchQueue.length; i++) {
      _batchQueue[i] = _batchQueue[i].copyWith(status: BatchJobStatus.queued, progress: 0.0);
    }
    _safeNotify();
  }

  CapStudioEngineService _ensureEngineService() {
    CapStudioEngineService? service = _activeEngine;
    if (service == null) {
      service = CapStudioEngineService();
      _activeEngine = service;
      _ownsEngine = true;
    }
    if (!service.isNativeLoaded) service.initialize();
    return service;
  }

  /// Starts a real async Rust MP4 export job via [CapStudioEngineService],
  /// polls live progress (`0.0..1.0`), and verifies the `.mp4` file on disk.
  Future<ExportJobStatus> runRealMp4Export({
    required String outputPath,
    Map<String, Object?> params = const <String, Object?>{},
    Duration pollInterval = const Duration(milliseconds: 20),
    Duration timeout = const Duration(seconds: 30),
  }) async {
    final CapStudioEngineService service = _ensureEngineService();
    if (!service.isNativeLoaded) {
      return _failRealExport(service.lastError ?? 'Native engine bridge unavailable');
    }
    _isRealExportRunning = true;
    _realExportProgress = 0.0;
    _lastExportError = null;
    _realExportStatus = 'Starting real MP4 export...';
    _safeNotify();

    final ExportJobStatus started = await service.startExportJob(outputPath: outputPath, params: params);
    if (!started.ok) return _failRealExport(started.error ?? 'Failed to start export job', base: started);
    _activeExportJobId = started.jobId;
    _realExportStatus = 'Exporting MP4 (job #${started.jobId})...';
    _safeNotify();

    final ExportJobStatus latest = await pollRealMp4ExportJob(
      service: service, started: started, pollInterval: pollInterval, timeout: timeout,
      onUpdate: (ExportJobStatus st) {
        _realExportProgress = (st.progressPct / 100.0).clamp(0.0, 1.0);
        _realExportStatus = 'Exporting MP4: ${st.progressPct}% (${st.framesCompleted}/${st.frameCount} frames)';
        _safeNotify();
      },
    );
    _isRealExportRunning = false;
    _activeExportJobId = null;
    if (latest.state == ExportJobState.completed) {
      final File outFile = File(latest.outputPath.isNotEmpty ? latest.outputPath : outputPath);
      if (!outFile.existsSync() || outFile.lengthSync() <= 0) {
        return _failRealExport('Exported MP4 file missing or empty on disk', jobId: latest.jobId);
      }
      _realExportProgress = 1.0;
      _lastExportedMp4Path = outFile.path;
      _lastExportedMp4Bytes = outFile.lengthSync();
      _realExportStatus = 'Exported MP4 ($_lastExportedMp4Bytes B): ${outFile.path}';
      _safeNotify();
      return latest;
    }
    if (latest.state == ExportJobState.cancelled) {
      _realExportStatus = 'Export cancelled (job #${latest.jobId})';
      _safeNotify();
      return latest;
    }
    return _failRealExport(latest.error ?? 'Export job failed', base: latest);
  }

  ExportJobStatus _failRealExport(String message, {ExportJobStatus? base, int jobId = 0}) {
    _isRealExportRunning = false;
    _activeExportJobId = null;
    _lastExportError = message;
    _realExportStatus = 'Export failed: $message';
    _safeNotify();
    return base ?? ExportJobStatus(ok: false, jobId: jobId, state: ExportJobState.failed, error: message);
  }

  /// Requests cancellation of an in-flight background MP4 export job.
  Future<ExportJobStatus?> cancelActiveExport() async {
    final int? jobId = _activeExportJobId;
    if (jobId == null) return null;
    final CapStudioEngineService service = _ensureEngineService();
    if (!service.isNativeLoaded) return null;
    final ExportJobStatus status = await service.cancelExportJob(jobId);
    _realExportStatus = 'Cancelling export (job #$jobId)...';
    _safeNotify();
    return status;
  }

  /// Exports timed words/cues to `.srt`, `.vtt`, or `.ass` on disk via Rust FFI.
  SubtitleDiskExportResult exportSubtitlesToDisk({
    required String outputPath,
    required String format,
    List<Map<String, Object?>>? words,
    int? maxWordsPerCue,
    int? maxGapMs,
    String? speaker,
  }) {
    try {
      final SubtitleFfiBridge bridge = _activeSubBridge ??= SubtitleFfiBridge.open();
      final SubtitleDiskExportResult result = bridge.exportSubtitles(
        wordsOrPayload: buildSubtitleExportPayload(
          projectName: _projectName, words: words,
          maxWordsPerCue: maxWordsPerCue, maxGapMs: maxGapMs, speaker: speaker,
        ),
        format: format, outputPath: outputPath,
      );
      if (result.ok) {
        _lastExportedSubtitlePath = result.outputPath ?? outputPath;
        _lastExportError = null;
        _realExportStatus = 'Saved .${result.format} (${result.bytesWritten} B): $_lastExportedSubtitlePath';
      } else {
        _lastExportError = result.error ?? 'Subtitle export failed';
        _realExportStatus = 'Subtitle export failed: $_lastExportError';
      }
      _safeNotify();
      return result;
    } catch (err) {
      _lastExportError = err.toString();
      _realExportStatus = 'Subtitle export failed: $_lastExportError';
      _safeNotify();
      return SubtitleDiskExportResult(ok: false, error: _lastExportError);
    }
  }

  @override
  void dispose() {
    _disposed = true;
    if (_ownsEngine) _activeEngine?.dispose();
    super.dispose();
  }
}
