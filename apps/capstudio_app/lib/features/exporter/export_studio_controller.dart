// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import '../../core/platform/platform_fs.dart';

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_models.dart';
import 'export_studio_models.dart';
import 'subtitle_ffi_bridge.dart';

export '../../core/ffi/capstudio_ffi_models.dart'
    show ExportJobState, ExportJobStatus;
export 'export_studio_models.dart';
export 'subtitle_ffi_bridge.dart';

part 'export_studio_queue_mixin.dart';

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
  ExportRenderEngine _renderEngine = ExportRenderEngine.ultraFast;
  int? _targetFps;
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
  ExportRenderEngine get renderEngine => _renderEngine;
  int get targetFps => _targetFps ?? _preset.fps;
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
        preset: _preset, codec: _codec, aspectRatio: _aspectRatio, durationSeconds: _durationSeconds, targetFps: targetFps,
      );

  /// Computes deterministic bitrate and file-size estimate for any export config.
  static ExportEstimate estimateFor({
    required ExportPreset preset,
    required CodecProfile codec,
    required AutoReframeAspect aspectRatio,
    required double durationSeconds,
    int? targetFps,
  }) {
    final double clampedDur = durationSeconds.clamp(minDurationSeconds, maxDurationSeconds).toDouble();
    final (int w, int h) = aspectRatio.resolveDimensions(preset);
    final int baselinePixels = preset.shortEdge * ((preset.shortEdge * 16) ~/ 9);
    final double areaFactor = (w * h) / baselinePixels;
    final double videoMbps = double.parse((preset.baseVideoMbps * codec.bitrateFactor * areaFactor).toStringAsFixed(2));
    final double totalMbps = double.parse((videoMbps + (preset.audioKbps / 1000.0)).toStringAsFixed(2));
    final double sizeMb = double.parse(((totalMbps * clampedDur) / 8.0).toStringAsFixed(2));
    return ExportEstimate(
      width: w, height: h, fps: targetFps ?? preset.fps, videoBitrateMbps: videoMbps,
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
    _targetFps = null;
    if (value == ExportPreset.shorts9x16) _aspectRatio = AutoReframeAspect.vertical9x16;
    _safeNotify();
  }

  void setCodec(CodecProfile value) { if (_codec != value) { _codec = value; _safeNotify(); } }
  void setRenderEngine(ExportRenderEngine value) { if (_renderEngine != value) { _renderEngine = value; _safeNotify(); } }
  void setTargetFps(int value) {
    if (!kSupportedExportFps.contains(value) || targetFps == value) return;
    _targetFps = value;
    _safeNotify();
  }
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

  /// Validates a `.capstudio` JSON bundle manifest.
  static BundleValidationResult validateBundleManifest(String rawJson) =>
      _validateBundleManifestImpl(rawJson);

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
    if (_disposed) {
      return const ExportJobStatus(ok: false, jobId: 0, state: ExportJobState.failed, error: 'Export controller disposed');
    }
    if (_isRealExportRunning) {
      return const ExportJobStatus(ok: false, jobId: 0, state: ExportJobState.failed, error: 'An MP4 export is already running');
    }
    final CapStudioEngineService service = _ensureEngineService();
    if (!service.isNativeLoaded) {
      return _failRealExport(service.lastError ?? 'Native engine bridge unavailable');
    }
    _isRealExportRunning = true;
    _realExportProgress = 0.0;
    _lastExportError = null;
    _realExportStatus = 'Starting real MP4 export...';
    _safeNotify();

    late final ExportJobStatus latest;
    try {
      final ExportJobStatus started = await service.startExportJob(outputPath: outputPath, params: params);
      if (_disposed) {
        if (started.ok && started.jobId > 0) service.cancelExportJob(started.jobId).ignore();
        return const ExportJobStatus(ok: false, jobId: 0, state: ExportJobState.cancelled, error: 'Export controller disposed');
      }
      if (!started.ok) return _failRealExport(started.error ?? 'Failed to start export job', base: started);
      _activeExportJobId = started.jobId;
      _realExportStatus = 'Exporting MP4 (job #${started.jobId})...';
      _safeNotify();

      latest = await pollRealMp4ExportJob(
        service: service, started: started, pollInterval: pollInterval, timeout: timeout,
        isCancelled: () => _disposed,
        onUpdate: (ExportJobStatus st) {
          if (_disposed) return;
          _realExportProgress = (st.progressPct / 100.0).clamp(0.0, 1.0);
          _realExportStatus = 'Exporting MP4: ${st.progressPct}% (${st.framesCompleted}/${st.frameCount} frames)';
          _safeNotify();
        },
      );
    } catch (err) {
      if (_disposed) {
        return const ExportJobStatus(ok: false, jobId: 0, state: ExportJobState.cancelled, error: 'Export controller disposed');
      }
      return _failRealExport(err.toString());
    } finally {
      _isRealExportRunning = false;
      _activeExportJobId = null;
    }
    if (_disposed) return latest;
    if (latest.state == ExportJobState.completed) {
      final String resolvedOutPath = latest.outputPath.isNotEmpty ? latest.outputPath : outputPath;
      if (!platformFileExistsSync(resolvedOutPath) || platformFileLengthSync(resolvedOutPath) <= 0) {
        return _failRealExport('Exported MP4 file missing or empty on disk', jobId: latest.jobId);
      }
      _realExportProgress = 1.0;
      _lastExportedMp4Path = resolvedOutPath;
      _lastExportedMp4Bytes = platformFileLengthSync(resolvedOutPath);
      _realExportStatus = 'Exported MP4 ($_lastExportedMp4Bytes B): $resolvedOutPath';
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
    if (_disposed || _activeExportJobId != jobId) {
      return status;
    }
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
    final int? activeJob = _activeExportJobId;
    if (activeJob != null && activeJob > 0) {
      _activeEngine?.cancelExportJob(activeJob).ignore();
    }
    if (_ownsEngine) _activeEngine?.dispose();
    super.dispose();
  }
}
