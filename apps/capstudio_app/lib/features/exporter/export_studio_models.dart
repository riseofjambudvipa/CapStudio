// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Supported export resolution/frame-rate presets.
enum ExportPreset {
  p1080p60(
    id: '1080p60',
    label: '1080p60',
    shortEdge: 1080,
    fps: 60,
    baseVideoMbps: 14.0,
    audioKbps: 192,
  ),
  p4k30(
    id: '4K30',
    label: '4K30',
    shortEdge: 2160,
    fps: 30,
    baseVideoMbps: 35.0,
    audioKbps: 256,
  ),
  shorts9x16(
    id: 'Shorts 9:16',
    label: 'Shorts 9:16',
    shortEdge: 1080,
    fps: 60,
    baseVideoMbps: 12.0,
    audioKbps: 192,
  ),
  draft720p(
    id: 'Draft 720p',
    label: 'Draft 720p',
    shortEdge: 720,
    fps: 30,
    baseVideoMbps: 5.0,
    audioKbps: 128,
  );

  const ExportPreset({
    required this.id,
    required this.label,
    required this.shortEdge,
    required this.fps,
    required this.baseVideoMbps,
    required this.audioKbps,
  });

  final String id;
  final String label;
  final int shortEdge;
  final int fps;
  final double baseVideoMbps;
  final int audioKbps;
}

/// Supported video codec profiles and relative bitrate efficiency.
enum CodecProfile {
  h264(id: 'H.264', label: 'H.264', bitrateFactor: 1.0),
  hevc(id: 'HEVC', label: 'HEVC', bitrateFactor: 0.72),
  av1(id: 'AV1', label: 'AV1', bitrateFactor: 0.58);

  const CodecProfile({
    required this.id,
    required this.label,
    required this.bitrateFactor,
  });

  final String id;
  final String label;
  final double bitrateFactor;
}

/// Export rendering engine modes for speed vs frame-accurate parity.
enum ExportRenderEngine {
  ultraFast('Ultra Fast (~3s)', 'Fast hardware-accelerated export'),
  pixelPerfect('1:1 Pixel-Perfect', 'Exact frame-accurate parity render');

  const ExportRenderEngine(this.label, this.subtitle);
  final String label;
  final String subtitle;
}

/// Supported target export frame rates (FPS).
const List<int> kSupportedExportFps = <int>[24, 25, 30, 50, 60];

/// Auto-Reframe target aspect ratios.
enum AutoReframeAspect {
  landscape16x9(id: '16:9', label: '16:9', ratioW: 16, ratioH: 9),
  vertical9x16(id: '9:16', label: '9:16', ratioW: 9, ratioH: 16),
  square1x1(id: '1:1', label: '1:1', ratioW: 1, ratioH: 1),
  portrait4x5(id: '4:5', label: '4:5', ratioW: 4, ratioH: 5);

  const AutoReframeAspect({
    required this.id,
    required this.label,
    required this.ratioW,
    required this.ratioH,
  });

  final String id;
  final String label;
  final int ratioW;
  final int ratioH;

  /// Resolves deterministic even output dimensions `(width, height)` for [preset].
  (int width, int height) resolveDimensions(ExportPreset preset) {
    final int s = preset.shortEdge;
    return switch (this) {
      AutoReframeAspect.landscape16x9 => ((s * 16) ~/ 9, s),
      AutoReframeAspect.vertical9x16 => (s, (s * 16) ~/ 9),
      AutoReframeAspect.square1x1 => (s, s),
      AutoReframeAspect.portrait4x5 => (s, (s * 5) ~/ 4),
    };
  }
}

/// Auto-Reframe framing strategy.
enum AutoReframeMode {
  smartFaceTrack('Smart Face Track'),
  blurPillarbox('Blur Pillarbox'),
  centerCrop('Center Crop'),
  original('Original Canvas');

  const AutoReframeMode(this.label);
  final String label;
}

/// Broadcast/platform LUFS loudness targets.
enum AudioLufsTarget {
  lufsMinus14(-14.0, '-14 LUFS', 'YouTube / Shorts / Spotify'),
  lufsMinus16(-16.0, '-16 LUFS', 'Podcast / Mobile Stereo'),
  lufsMinus24(-24.0, '-24 LUFS', 'Broadcast / Cinema');

  const AudioLufsTarget(this.lufs, this.label, this.platformHint);

  final double lufs;
  final String label;
  final String platformHint;
}

/// Supported subtitle sidecar/burn-in formats.
enum SubtitleExportFormat {
  srt('.srt', 'SubRip'),
  vtt('.vtt', 'WebVTT'),
  ass('.ass', 'ASS Styled');

  const SubtitleExportFormat(this.extension, this.label);

  final String extension;
  final String label;
}

/// Lifecycle state for a queued batch export job.
enum BatchJobStatus { queued, running, completed, failed }

/// Immutable batch export queue item.
class BatchExportJob {
  const BatchExportJob({
    required this.id,
    required this.label,
    required this.preset,
    required this.codec,
    required this.aspectRatio,
    required this.subtitleFormat,
    required this.burnInSubtitles,
    required this.lufsTarget,
    this.renderEngine = ExportRenderEngine.ultraFast,
    this.targetFps,
    this.status = BatchJobStatus.queued,
    this.progress = 0.0,
  });

  final String id;
  final String label;
  final ExportPreset preset;
  final CodecProfile codec;
  final AutoReframeAspect aspectRatio;
  final SubtitleExportFormat subtitleFormat;
  final bool burnInSubtitles;
  final AudioLufsTarget lufsTarget;
  final ExportRenderEngine renderEngine;
  final int? targetFps;
  final BatchJobStatus status;
  final double progress;

  int get effectiveFps => targetFps ?? preset.fps;

  BatchExportJob copyWith({
    String? label,
    ExportPreset? preset,
    CodecProfile? codec,
    AutoReframeAspect? aspectRatio,
    SubtitleExportFormat? subtitleFormat,
    bool? burnInSubtitles,
    AudioLufsTarget? lufsTarget,
    ExportRenderEngine? renderEngine,
    int? targetFps,
    BatchJobStatus? status,
    double? progress,
  }) {
    return BatchExportJob(
      id: id,
      label: label ?? this.label,
      preset: preset ?? this.preset,
      codec: codec ?? this.codec,
      aspectRatio: aspectRatio ?? this.aspectRatio,
      subtitleFormat: subtitleFormat ?? this.subtitleFormat,
      burnInSubtitles: burnInSubtitles ?? this.burnInSubtitles,
      lufsTarget: lufsTarget ?? this.lufsTarget,
      renderEngine: renderEngine ?? this.renderEngine,
      targetFps: targetFps ?? this.targetFps,
      status: status ?? this.status,
      progress: progress ?? this.progress,
    );
  }
}

/// Deterministic bitrate and file-size calculation result.
class ExportEstimate {
  const ExportEstimate({
    required this.width,
    required this.height,
    required this.fps,
    required this.videoBitrateMbps,
    required this.audioBitrateKbps,
    required this.totalBitrateMbps,
    required this.estimatedSizeMb,
  });

  final int width;
  final int height;
  final int fps;
  final double videoBitrateMbps;
  final int audioBitrateKbps;
  final double totalBitrateMbps;
  final double estimatedSizeMb;
}

/// Result of validating or importing a `.capstudio` portable project bundle manifest.
class BundleValidationResult {
  const BundleValidationResult({
    required this.isValid,
    required this.errors,
    required this.summary,
    this.projectName,
    this.schemaVersion,
  });

  final bool isValid;
  final List<String> errors;
  final String summary;
  final String? projectName;
  final int? schemaVersion;
}
