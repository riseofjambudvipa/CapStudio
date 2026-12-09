import 'dart:convert';
import 'dart:io';
import 'package:collection/collection.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import '../ffmpeg/ffmpeg_locator.dart';
import '../ffmpeg/ffmpeg_service.dart';
import '../logger/logger_service.dart';

/// Parsed video metadata from ffprobe.
class VideoMetadata {
  final double duration;
  final int width;
  final int height;
  final int rotation;
  final bool hasAudio;

  const VideoMetadata({
    this.duration = 60.0,
    this.width = 1920,
    this.height = 1080,
    this.rotation = 0,
    this.hasAudio = true,
  });
}

/// Probes [videoPath] with ffprobe and parses duration, dimensions,
/// rotation, and audio presence from a single JSON call.
///
/// Returns `null` on any failure (non-zero exit, malformed output) so
/// callers can apply their own fallbacks. A [ProcessException] (e.g. the
/// binary is missing) is rethrown so callers can surface a useful message.
/// [processRunner] is an optional mockable process runner (used by tests);
/// when omitted a real [Process.run] is used.
Future<VideoMetadata?> probeVideoMetadata({
  required String videoPath,
  String? ffprobePath,
  String? ffmpegPath,
  Future<ProcessResult> Function(String executable, List<String> arguments)?
      processRunner,
}) async {
  if (processRunner == null && !kIsWeb && !File(videoPath).existsSync()) {
    return null;
  }
  if (processRunner == null && !kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
    try {
      final info = await FfmpegService.instance.probeVideo(videoPath);
      final dur = (info['duration'] as num?)?.toDouble() ?? 0.0;
      final w = (info['width'] as num?)?.toInt() ?? 1920;
      final h = (info['height'] as num?)?.toInt() ?? 1080;
      final rot = (info['rotation'] as num?)?.toInt() ?? 0;
      final hasAudio = (info['hasAudio'] as bool?) ?? true;
      return VideoMetadata(
        duration: dur > 0.0 ? dur : 60.0,
        width: w > 0 ? w : 1920,
        height: h > 0 ? h : 1080,
        rotation: rot,
        hasAudio: hasAudio,
      );
    } catch (e) {
      LoggerService.instance.debug('[VideoProbe] Mobile FfmpegService.probeVideo error: $e');
      return null;
    }
  }

  final List<String> args = [
    '-v',
    'error',
    '-show_entries',
    'stream=codec_type,width,height:stream_side_data=rotation:stream_tags=rotate:format=duration',
    '-of',
    'json',
    videoPath,
  ];

  String resolvedProbe = ffprobePath ?? 'ffprobe';
  if (resolvedProbe.toLowerCase().contains('ffmpeg')) {
    resolvedProbe = FfmpegLocator.instance.resolveFfprobe();
  }

  try {
    final ProcessResult process = processRunner != null
        ? await processRunner(resolvedProbe, args)
        : await Process.run(resolvedProbe, args).timeout(const Duration(seconds: 15));

    if (process.exitCode == 0) {
      final decoded = jsonDecode(process.stdout.toString());
      if (decoded is! Map) return null;
      final Map<String, dynamic> data = Map<String, dynamic>.from(decoded);
      final streams = (data['streams'] is List) ? (data['streams'] as List<dynamic>) : null;
      final format = data['format'] is Map ? Map<String, dynamic>.from(data['format'] as Map) : null;

      double duration = 0.0;
      if (format != null && format['duration'] != null) {
        duration = double.tryParse(format['duration'].toString()) ?? 0.0;
      }

      int width = 1920;
      int height = 1080;
      int rotation = 0;
      bool hasAudio = true;

      if (streams != null && streams.isNotEmpty) {
        final rawVideoStream = streams.firstWhereOrNull(
          (s) => s is Map && (s['codec_type'] == null || s['codec_type'] == 'video'),
        ) ?? streams.firstWhereOrNull((s) => s is Map);
        if (rawVideoStream is Map) {
          final videoStream = Map<String, dynamic>.from(rawVideoStream);
          width = videoStream['width'] as int? ?? 1920;
          height = videoStream['height'] as int? ?? 1080;

          final sideDataList = (videoStream['side_data_list'] is List) ? (videoStream['side_data_list'] as List<dynamic>) : null;
          if (sideDataList != null) {
            for (final sideData in sideDataList) {
              if (sideData is Map &&
                  sideData['side_data_type'] == 'Display Matrix' &&
                  sideData['rotation'] != null) {
                rotation = (sideData['rotation'] as num).toInt();
                break;
              }
            }
          }

          final tags = videoStream['tags'] is Map ? Map<String, dynamic>.from(videoStream['tags'] as Map) : null;
          if (tags != null && tags['rotate'] != null) {
            rotation = int.tryParse(tags['rotate'].toString()) ?? rotation;
          }
        }

        // Check for audio stream presence
        final hasCodecType = streams.any((s) => s is Map && s.containsKey('codec_type'));
        if (hasCodecType) {
          hasAudio = streams.any((s) => s is Map && s['codec_type'] == 'audio');
        }
      }

      // A 90/270-degree rotation means the decoded frame is in landscape, so
      // expose the display dimensions as width/height (matches legacy behavior).
      if (rotation == 90 ||
          rotation == -90 ||
          rotation == 270 ||
          rotation == -270) {
        final temp = width;
        width = height;
        height = temp;
      }

      if (duration > 0.0) {
        return VideoMetadata(
          duration: duration,
          width: width,
          height: height,
          rotation: rotation,
          hasAudio: hasAudio,
        );
      }
    }
  } on ProcessException {
    if (processRunner != null) rethrow;
  } catch (e) {
    LoggerService.instance.debug('[VideoProbe] ffprobe error, falling back to ffmpeg: $e');
  }

  // Robust fallback: probe duration and resolution directly using FFmpeg -i
  return probeVideoWithFfmpeg(
    videoPath: videoPath,
    ffmpegPath: ffmpegPath,
    processRunner: processRunner,
  );
}

/// Fallback probe using FFmpeg -i to parse duration and resolution from stderr.
Future<VideoMetadata?> probeVideoWithFfmpeg({
  required String videoPath,
  String? ffmpegPath,
  Future<ProcessResult> Function(String executable, List<String> arguments)?
      processRunner,
}) async {
  if (processRunner == null && !kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
    try {
      final info = await FfmpegService.instance.probeVideo(videoPath);
      final dur = (info['duration'] as num?)?.toDouble() ?? 0.0;
      final w = (info['width'] as num?)?.toInt() ?? 1920;
      final h = (info['height'] as num?)?.toInt() ?? 1080;
      final rot = (info['rotation'] as num?)?.toInt() ?? 0;
      final hasAudio = (info['hasAudio'] as bool?) ?? true;
      return VideoMetadata(
        duration: dur > 0.0 ? dur : 60.0,
        width: w > 0 ? w : 1920,
        height: h > 0 ? h : 1080,
        rotation: rot,
        hasAudio: hasAudio,
      );
    } catch (e) {
      LoggerService.instance.debug('[VideoProbe] Mobile probeVideoWithFfmpeg error: $e');
      return null;
    }
  }

  try {
    final exe = (ffmpegPath != null && ffmpegPath.isNotEmpty)
        ? ffmpegPath
        : FfmpegLocator.instance.resolve();
    final ProcessResult process = processRunner != null
        ? await processRunner(exe, ['-i', videoPath])
        : await Process.run(exe, ['-i', videoPath]).timeout(const Duration(seconds: 15));

    final String output = '${process.stdout}\n${process.stderr}';
    return parseFfmpegProbeOutput(output);
  } catch (e) {
    LoggerService.instance.debug('[VideoProbe] probeVideoWithFfmpeg error: $e');
    return null;
  }
}

/// Parses FFmpeg banner output to extract duration, dimensions, rotation and audio presence.
VideoMetadata? parseFfmpegProbeOutput(String output) {
  final durMatch = RegExp(r'Duration:\s*(\d+):(\d+):([\d\.]+)').firstMatch(output);
  if (durMatch == null) return null;

  final h = int.tryParse(durMatch.group(1) ?? '0') ?? 0;
  final m = int.tryParse(durMatch.group(2) ?? '0') ?? 0;
  final s = double.tryParse(durMatch.group(3) ?? '0') ?? 0.0;
  final duration = h * 3600.0 + m * 60.0 + s;
  if (duration <= 0.0) return null;

  int width = 1920;
  int height = 1080;
  final vidMatch = RegExp(r'Stream #\d+:\d+.*?: Video: .*?,\s*(\d{2,5})x(\d{2,5})').firstMatch(output);
  if (vidMatch != null) {
    width = int.tryParse(vidMatch.group(1) ?? '1920') ?? 1920;
    height = int.tryParse(vidMatch.group(2) ?? '1080') ?? 1080;
  }

  int rotation = 0;
  final rotMatch = RegExp(r'(?:rotate|rotation)\s*:\s*(\d+)').firstMatch(output);
  if (rotMatch != null) {
    rotation = int.tryParse(rotMatch.group(1) ?? '0') ?? 0;
  }
  if (rotation == 90 || rotation == -90 || rotation == 270 || rotation == -270) {
    final temp = width;
    width = height;
    height = temp;
  }

  final hasAudio = RegExp(r'Stream #\d+:\d+.*?: Audio:').hasMatch(output);

  return VideoMetadata(
    duration: duration,
    width: width,
    height: height,
    rotation: rotation,
    hasAudio: hasAudio,
  );
}
