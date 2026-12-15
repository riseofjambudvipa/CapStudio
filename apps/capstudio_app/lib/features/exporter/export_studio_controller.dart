// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';

import 'package:material_ui/material_ui.dart';

import 'export_studio_models.dart';

export 'export_studio_models.dart';

/// State controller for the full-window CapStudio Export Project Studio.
class ExportStudioController extends ChangeNotifier {
  ExportStudioController({
    String projectName = 'CapStudio Launch Reel',
    double durationSeconds = 60.0,
  })  : _projectName = projectName.trim().isEmpty ? 'Untitled Project' : projectName.trim(),
        _durationSeconds = durationSeconds.clamp(minDurationSeconds, maxDurationSeconds);

  static const double minDuckingDb = -24.0;
  static const double maxDuckingDb = 0.0;
  static const double minTruePeakDb = -3.0;
  static const double maxTruePeakDb = -0.1;
  static const double minDurationSeconds = 1.0;
  static const double maxDurationSeconds = 14400.0;
  static const int currentBundleSchemaVersion = 1;
  static const String bundleFormatTag = 'capstudio-bundle';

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

  (int width, int height) get resolvedDimensions =>
      _aspectRatio.resolveDimensions(_preset);

  ExportEstimate get currentEstimate => estimateFor(
        preset: _preset,
        codec: _codec,
        aspectRatio: _aspectRatio,
        durationSeconds: _durationSeconds,
      );

  /// Computes deterministic bitrate and file-size estimate for any export config.
  static ExportEstimate estimateFor({
    required ExportPreset preset,
    required CodecProfile codec,
    required AutoReframeAspect aspectRatio,
    required double durationSeconds,
  }) {
    final double clampedDuration =
        durationSeconds.clamp(minDurationSeconds, maxDurationSeconds).toDouble();
    final (int w, int h) = aspectRatio.resolveDimensions(preset);
    final int baselinePixels = preset.shortEdge * ((preset.shortEdge * 16) ~/ 9);
    final double areaFactor = (w * h) / baselinePixels;
    final double videoMbps =
        double.parse((preset.baseVideoMbps * codec.bitrateFactor * areaFactor).toStringAsFixed(2));
    final double totalMbps =
        double.parse((videoMbps + (preset.audioKbps / 1000.0)).toStringAsFixed(2));
    final double sizeMb =
        double.parse(((totalMbps * clampedDuration) / 8.0).toStringAsFixed(2));
    return ExportEstimate(
      width: w,
      height: h,
      fps: preset.fps,
      videoBitrateMbps: videoMbps,
      audioBitrateKbps: preset.audioKbps,
      totalBitrateMbps: totalMbps,
      estimatedSizeMb: sizeMb,
    );
  }

  void setProjectName(String name) {
    final String trimmed = name.trim();
    if (trimmed.isEmpty || trimmed == _projectName) return;
    _projectName = trimmed;
    notifyListeners();
  }

  void setDurationSeconds(double seconds) {
    final double clamped =
        seconds.clamp(minDurationSeconds, maxDurationSeconds).toDouble();
    if (clamped == _durationSeconds) return;
    _durationSeconds = clamped;
    notifyListeners();
  }

  void setPreset(ExportPreset value) {
    _preset = value;
    if (value == ExportPreset.shorts9x16) {
      _aspectRatio = AutoReframeAspect.vertical9x16;
    }
    notifyListeners();
  }

  void setCodec(CodecProfile value) {
    if (_codec == value) return;
    _codec = value;
    notifyListeners();
  }

  void setAspectRatio(AutoReframeAspect value) {
    if (_aspectRatio == value) return;
    _aspectRatio = value;
    notifyListeners();
  }

  void setReframeMode(AutoReframeMode value) {
    if (_reframeMode == value) return;
    _reframeMode = value;
    notifyListeners();
  }

  void setLufsTarget(AudioLufsTarget value) {
    if (_lufsTarget == value) return;
    _lufsTarget = value;
    notifyListeners();
  }

  void setDuckingDb(double value) {
    final double clamped =
        double.parse(value.clamp(minDuckingDb, maxDuckingDb).toStringAsFixed(1));
    if (clamped == _duckingDb) return;
    _duckingDb = clamped;
    notifyListeners();
  }

  void setTruePeakCeilingDb(double value) {
    final double clamped =
        double.parse(value.clamp(minTruePeakDb, maxTruePeakDb).toStringAsFixed(1));
    if (clamped == _truePeakCeilingDb) return;
    _truePeakCeilingDb = clamped;
    notifyListeners();
  }

  void setStudioSoundEnabled(bool value) {
    if (_studioSoundEnabled == value) return;
    _studioSoundEnabled = value;
    notifyListeners();
  }

  void setAudioCrossfadeEnabled(bool value) {
    if (_audioCrossfadeEnabled == value) return;
    _audioCrossfadeEnabled = value;
    notifyListeners();
  }

  void setSubtitleFormat(SubtitleExportFormat value) {
    if (_subtitleFormat == value) return;
    _subtitleFormat = value;
    notifyListeners();
  }

  void setBurnInSubtitles(bool value) {
    if (_burnInSubtitles == value) return;
    _burnInSubtitles = value;
    notifyListeners();
  }

  /// Generates a deterministic sample subtitle preview for the active format.
  String buildSubtitlePreview() {
    return switch (_subtitleFormat) {
      SubtitleExportFormat.srt =>
        '1\n00:00:00,000 --> 00:00:02,500\n$_projectName ready for export.',
      SubtitleExportFormat.vtt =>
        'WEBVTT\n\n00:00:00.000 --> 00:00:02.500\n$_projectName ready for export.',
      SubtitleExportFormat.ass =>
        '[Script Info]\nTitle: $_projectName\n[Events]\nDialogue: 0,0:00:00.00,0:00:02.50,Default,,0,0,0,,$_projectName ready for export.',
    };
  }

  /// Builds a portable `.capstudio` bundle manifest JSON string without OS paths.
  String buildBundleManifestJson() {
    final ExportEstimate est = currentEstimate;
    return const JsonEncoder.withIndent('  ').convert(<String, Object?>{
      'format': bundleFormatTag,
      'schemaVersion': currentBundleSchemaVersion,
      'projectName': _projectName,
      'durationSeconds': _durationSeconds,
      'exportSettings': <String, Object?>{
        'preset': _preset.id,
        'codec': _codec.id,
        'aspectRatio': _aspectRatio.id,
        'reframeMode': _reframeMode.name,
        'resolution': '${est.width}x${est.height}',
        'fps': est.fps,
        'estimatedSizeMb': est.estimatedSizeMb,
      },
      'audioMastering': <String, Object?>{
        'lufsTarget': _lufsTarget.lufs,
        'duckingDb': _duckingDb,
        'truePeakCeilingDb': _truePeakCeilingDb,
        'studioSoundEnabled': _studioSoundEnabled,
        'audioCrossfadeEnabled': _audioCrossfadeEnabled,
      },
      'subtitles': <String, Object?>{
        'format': _subtitleFormat.name,
        'burnIn': _burnInSubtitles,
      },
      'batchQueueCount': _batchQueue.length,
    });
  }

  /// Validates a `.capstudio` JSON bundle manifest.
  static BundleValidationResult validateBundleManifest(String rawJson) {
    final List<String> errors = <String>[];
    if (rawJson.trim().isEmpty) {
      return const BundleValidationResult(
        isValid: false,
        errors: <String>['Manifest JSON is empty.'],
        summary: 'Invalid bundle: empty payload',
      );
    }
    final Object? decoded;
    try {
      decoded = jsonDecode(rawJson);
    } on FormatException catch (e) {
      return BundleValidationResult(
        isValid: false,
        errors: <String>['Malformed JSON: ${e.message}'],
        summary: 'Invalid bundle: malformed JSON',
      );
    }
    if (decoded is! Map<String, dynamic>) {
      return const BundleValidationResult(
        isValid: false,
        errors: <String>['Root JSON value must be an object.'],
        summary: 'Invalid bundle: expected JSON object',
      );
    }
    if (decoded['format'] != bundleFormatTag) {
      errors.add('Unsupported format tag (expected "$bundleFormatTag").');
    }
    final int? version = decoded['schemaVersion'] is int ? decoded['schemaVersion'] as int : null;
    if (version == null || version < 1 || version > currentBundleSchemaVersion) {
      errors.add('Unsupported schemaVersion (expected 1..$currentBundleSchemaVersion).');
    }
    final String? name = decoded['projectName'] is String
        ? (decoded['projectName'] as String).trim()
        : null;
    if (name == null || name.isEmpty) {
      errors.add('Missing or blank projectName.');
    }
    final double? duration =
        decoded['durationSeconds'] is num ? (decoded['durationSeconds'] as num).toDouble() : null;
    if (duration == null || duration < minDurationSeconds || duration > maxDurationSeconds) {
      errors.add('durationSeconds must be between 1 and 14400.');
    }
    if (decoded['exportSettings'] is! Map<String, dynamic>) {
      errors.add('Missing exportSettings section.');
    }
    if (errors.isNotEmpty) {
      return BundleValidationResult(
        isValid: false,
        errors: errors,
        summary: 'Invalid bundle (${errors.length} issue${errors.length == 1 ? '' : 's'})',
        projectName: name,
        schemaVersion: version,
      );
    }
    return BundleValidationResult(
      isValid: true,
      errors: const <String>[],
      summary: 'Valid .capstudio v$version bundle for "$name"',
      projectName: name,
      schemaVersion: version,
    );
  }

  /// Validates and imports a `.capstudio` bundle manifest into active state.
  BundleValidationResult importBundleManifest(String rawJson) {
    final BundleValidationResult result = validateBundleManifest(rawJson);
    if (!result.isValid) return result;
    final Map<String, dynamic> map = jsonDecode(rawJson) as Map<String, dynamic>;
    _projectName = (map['projectName'] as String).trim();
    _durationSeconds = (map['durationSeconds'] as num)
        .toDouble()
        .clamp(minDurationSeconds, maxDurationSeconds)
        .toDouble();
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
      if (aud['duckingDb'] is num) {
        _duckingDb = (aud['duckingDb'] as num).toDouble().clamp(minDuckingDb, maxDuckingDb).toDouble();
      }
      if (aud['truePeakCeilingDb'] is num) {
        _truePeakCeilingDb = (aud['truePeakCeilingDb'] as num).toDouble().clamp(minTruePeakDb, maxTruePeakDb).toDouble();
      }
    }
    if (map['subtitles'] is Map<String, dynamic>) {
      final Map<String, dynamic> sub = map['subtitles'] as Map<String, dynamic>;
      _subtitleFormat = SubtitleExportFormat.values.firstWhere((SubtitleExportFormat f) => f.name == sub['format'], orElse: () => _subtitleFormat);
      if (sub['burnIn'] is bool) _burnInSubtitles = sub['burnIn'] as bool;
    }
    notifyListeners();
    return result;
  }

  /// Adds a batch export job and returns it, or `null` if [label] is blank.
  BatchExportJob? addBatchJob({
    required String label,
    ExportPreset? preset,
    CodecProfile? codec,
    AutoReframeAspect? aspectRatio,
    SubtitleExportFormat? subtitleFormat,
    bool? burnInSubtitles,
    AudioLufsTarget? lufsTarget,
  }) {
    final String clean = label.trim();
    if (clean.isEmpty) return null;
    final BatchExportJob job = BatchExportJob(
      id: 'job_${_nextJobSeq++}',
      label: clean,
      preset: preset ?? _preset,
      codec: codec ?? _codec,
      aspectRatio: aspectRatio ?? _aspectRatio,
      subtitleFormat: subtitleFormat ?? _subtitleFormat,
      burnInSubtitles: burnInSubtitles ?? _burnInSubtitles,
      lufsTarget: lufsTarget ?? _lufsTarget,
    );
    _batchQueue.add(job);
    notifyListeners();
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
    String? label,
    ExportPreset? preset,
    CodecProfile? codec,
    AutoReframeAspect? aspectRatio,
    BatchJobStatus? status,
    double? progress,
  }) {
    final int idx = _batchQueue.indexWhere((BatchExportJob j) => j.id == id);
    if (idx < 0 || (label != null && label.trim().isEmpty)) return false;
    _batchQueue[idx] = _batchQueue[idx].copyWith(
      label: label?.trim(),
      preset: preset,
      codec: codec,
      aspectRatio: aspectRatio,
      status: status,
      progress: progress?.clamp(0.0, 1.0).toDouble(),
    );
    notifyListeners();
    return true;
  }

  bool removeBatchJob(String id) {
    final int before = _batchQueue.length;
    _batchQueue.removeWhere((BatchExportJob j) => j.id == id);
    if (_batchQueue.length == before) return false;
    notifyListeners();
    return true;
  }

  bool moveBatchJob(int oldIndex, int newIndex) {
    if (oldIndex < 0 || oldIndex >= _batchQueue.length || newIndex < 0 || newIndex >= _batchQueue.length) {
      return false;
    }
    if (oldIndex == newIndex) return true;
    final BatchExportJob item = _batchQueue.removeAt(oldIndex);
    _batchQueue.insert(newIndex, item);
    notifyListeners();
    return true;
  }

  void clearBatchQueue() {
    if (_batchQueue.isEmpty) return;
    _batchQueue.clear();
    notifyListeners();
  }

  List<String> validateExportConfig() {
    final List<String> notes = <String>[];
    if (_preset == ExportPreset.shorts9x16 && _aspectRatio != AutoReframeAspect.vertical9x16) {
      notes.add('Shorts 9:16 preset works best with 9:16 Auto-Reframe.');
    }
    if (_truePeakCeilingDb > -0.5) {
      notes.add('True-peak ceiling above -0.5 dBTP risks inter-sample clipping.');
    }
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
    notifyListeners();
  }

  void resetDryRun() {
    _dryRunProgress = 0.0;
    _dryRunStatus = 'Ready for dry-run validation';
    for (int i = 0; i < _batchQueue.length; i++) {
      _batchQueue[i] = _batchQueue[i].copyWith(status: BatchJobStatus.queued, progress: 0.0);
    }
    notifyListeners();
  }
}
