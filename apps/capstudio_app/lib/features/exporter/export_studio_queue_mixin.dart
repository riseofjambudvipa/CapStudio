// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'export_studio_controller.dart';

/// Validates a `.capstudio` JSON bundle manifest.
BundleValidationResult _validateBundleManifestImpl(String rawJson) {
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
  if (decoded['format'] != ExportStudioController.bundleFormatTag) {
    errors.add('Unsupported format tag (expected "${ExportStudioController.bundleFormatTag}").');
  }
  final int? version = decoded['schemaVersion'] is int ? decoded['schemaVersion'] as int : null;
  if (version == null || version < 1 || version > ExportStudioController.currentBundleSchemaVersion) {
    errors.add('Unsupported schemaVersion (expected 1..${ExportStudioController.currentBundleSchemaVersion}).');
  }
  final String? name = decoded['projectName'] is String ? (decoded['projectName'] as String).trim() : null;
  if (name == null || name.isEmpty) errors.add('Missing or blank projectName.');
  final double? duration = decoded['durationSeconds'] is num ? (decoded['durationSeconds'] as num).toDouble() : null;
  if (duration == null || duration < ExportStudioController.minDurationSeconds || duration > ExportStudioController.maxDurationSeconds) {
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

/// Batch queue and `.capstudio` bundle manifest operations on [ExportStudioController].
extension ExportStudioBatchMixin on ExportStudioController {
  /// Builds a portable `.capstudio` bundle manifest JSON string without OS paths.
  String buildBundleManifestJson() {
    final ExportEstimate est = currentEstimate;
    return const JsonEncoder.withIndent('  ').convert(<String, Object?>{
      'format': ExportStudioController.bundleFormatTag,
      'schemaVersion': ExportStudioController.currentBundleSchemaVersion,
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

  /// Validates and imports a `.capstudio` bundle manifest into active state.
  BundleValidationResult importBundleManifest(String rawJson) {
    final BundleValidationResult result = ExportStudioController.validateBundleManifest(rawJson);
    if (!result.isValid) return result;
    final Map<String, dynamic> map = jsonDecode(rawJson) as Map<String, dynamic>;
    _projectName = (map['projectName'] as String).trim();
    _durationSeconds = (map['durationSeconds'] as num)
        .toDouble()
        .clamp(ExportStudioController.minDurationSeconds, ExportStudioController.maxDurationSeconds)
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
        _duckingDb = (aud['duckingDb'] as num)
            .toDouble()
            .clamp(ExportStudioController.minDuckingDb, ExportStudioController.maxDuckingDb)
            .toDouble();
      }
      if (aud['truePeakCeilingDb'] is num) {
        _truePeakCeilingDb = (aud['truePeakCeilingDb'] as num)
            .toDouble()
            .clamp(ExportStudioController.minTruePeakDb, ExportStudioController.maxTruePeakDb)
            .toDouble();
      }
    }
    if (map['subtitles'] is Map<String, dynamic>) {
      final Map<String, dynamic> sub = map['subtitles'] as Map<String, dynamic>;
      _subtitleFormat = SubtitleExportFormat.values.firstWhere(
        (SubtitleExportFormat f) => f.name == sub['format'],
        orElse: () => _subtitleFormat,
      );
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

  void clearBatchQueue() {
    if (_batchQueue.isNotEmpty) {
      _batchQueue.clear();
      _safeNotify();
    }
  }
}
