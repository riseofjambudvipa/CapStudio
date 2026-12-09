import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;
import 'package:ffmpeg_kit_flutter_new/ffmpeg_kit.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import '../database/schemas/word.dart';
import '../ffmpeg/ffmpeg_locator.dart';
import 'viral_clip_models.dart';
import '../logger/logger_service.dart';

class SilenceDetector {
  /// Detects silence intervals using transcript word boundaries (instant, cross-platform)
  /// or native FFmpeg silencedetect audio filter when executed on desktop/server.
  Future<List<SilenceSegment>> detectSilence({
    required String videoPath,
    String? ffmpegPath,
    double noiseThreshold = -35.0,
    double durationThreshold = 0.25,
    List<WordSchema>? words,
    double totalDuration = 0.0,
  }) async {
    final safeNoise = (noiseThreshold.isNaN || noiseThreshold.isInfinite) ? -35.0 : noiseThreshold;
    final safeDuration = (durationThreshold.isNaN || durationThreshold.isInfinite || durationThreshold <= 0.0) ? 0.25 : durationThreshold;
    final safeTotal = (totalDuration.isNaN || totalDuration.isInfinite || totalDuration < 0.0) ? 0.0 : totalDuration;

    LoggerService.instance.log(LogLevel.info, 'SilenceDetector', 'Starting silence detection on $videoPath');

    // On Web or when transcribed words are available, use instant high-precision word timing analysis
    if (kIsWeb || (words != null && words.isNotEmpty)) {
      if (words != null && words.isNotEmpty) {
        return detectSilenceFromWords(
          words,
          totalDuration: safeTotal,
          durationThreshold: safeDuration,
        );
      }
      return [];
    }

    try {
      final args = [
        '-i',
        videoPath,
        '-af',
        'silencedetect=noise=${safeNoise}dB:d=$safeDuration',
        '-f',
        'null',
        '-'
      ];
      String output;
      if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
        final session = await FFmpegKit.executeWithArguments(args);
        output = await session.getAllLogsAsString() ?? '';
      } else {
        final resolvedFfmpeg = ffmpegPath ?? FfmpegLocator.instance.resolve();
        final result = await Process.run(resolvedFfmpeg, args).timeout(const Duration(seconds: 60));
        output = result.stderr is List<int>
            ? utf8.decode(result.stderr as List<int>, allowMalformed: true)
            : result.stderr.toString();
      }
      final lines = output.split('\n');

      final List<SilenceSegment> segments = [];
      double? currentStart;

      for (final line in lines) {
        if (line.contains('silence_start:')) {
          final match = RegExp(r'silence_start:\s+([\d\.]+)').firstMatch(line);
          if (match != null) {
            currentStart = double.tryParse(match.group(1) ?? '');
          }
        } else if (line.contains('silence_end:') && currentStart != null) {
          final matchEnd = RegExp(r'silence_end:\s+([\d\.]+)').firstMatch(line);
          final matchDuration = RegExp(r'silence_duration:\s+([\d\.]+)').firstMatch(line);
          if (matchEnd != null && matchDuration != null) {
            final end = double.tryParse(matchEnd.group(1) ?? '') ?? 0.0;
            final duration = double.tryParse(matchDuration.group(1) ?? '') ?? 0.0;
            segments.add(SilenceSegment(
              start: currentStart,
              end: end,
              duration: duration,
            ));
          }
          currentStart = null;
        }
      }

      if (currentStart != null && totalDuration > currentStart) {
        final duration = totalDuration - currentStart;
        if (duration >= durationThreshold) {
          segments.add(SilenceSegment(
            start: currentStart,
            end: totalDuration,
            duration: duration,
          ));
        }
      }

      LoggerService.instance.log(LogLevel.info, 'SilenceDetector', 'Detected ${segments.length} silence segments via FFmpeg');
      return segments;
    } catch (e) {
      LoggerService.instance.log(LogLevel.warning, 'SilenceDetector', 'FFmpeg silence detection failed ($e), falling back to words if available');
      if (words != null && words.isNotEmpty) {
        return detectSilenceFromWords(words, totalDuration: totalDuration, durationThreshold: durationThreshold);
      }
      return [];
    }
  }

  /// Calculates silence intervals from word timestamps.
  List<SilenceSegment> detectSilenceFromWords(
    List<WordSchema> words, {
    double totalDuration = 0.0,
    double durationThreshold = 0.25,
  }) {
    if (words.isEmpty) return [];

    final validWords = words
        .where((w) =>
            w.start != null &&
            w.end != null &&
            !w.start!.isNaN &&
            !w.start!.isInfinite &&
            !w.end!.isNaN &&
            !w.end!.isInfinite &&
            w.start! >= 0.0 &&
            w.end! >= w.start! &&
            (w.hidden != true))
        .toList()
      ..sort((a, b) => (a.start ?? 0.0).compareTo(b.start ?? 0.0));

    if (validWords.isEmpty) return [];

    final safeDurationThreshold = (durationThreshold.isNaN || durationThreshold.isInfinite || durationThreshold <= 0.0)
        ? 0.25
        : durationThreshold;
    final safeTotalDuration = (totalDuration.isNaN || totalDuration.isInfinite || totalDuration < 0.0)
        ? 0.0
        : totalDuration;

    final List<SilenceSegment> segments = [];

    // 1. Check leading pause before first word
    final firstStart = validWords.first.start ?? 0.0;
    if (firstStart >= safeDurationThreshold) {
      segments.add(SilenceSegment(
        start: 0.0,
        end: firstStart,
        duration: firstStart,
      ));
    }

    // 2. Check pauses between consecutive words
    for (int i = 0; i < validWords.length - 1; i++) {
      final currentEnd = validWords[i].end ?? 0.0;
      final nextStart = validWords[i + 1].start ?? 0.0;
      final gap = nextStart - currentEnd;
      if (gap >= safeDurationThreshold) {
        segments.add(SilenceSegment(
          start: currentEnd,
          end: nextStart,
          duration: gap,
        ));
      }
    }

    // 3. Check trailing silence after last word
    final lastEnd = validWords.last.end ?? 0.0;
    final effectiveTotal = safeTotalDuration > 0
        ? safeTotalDuration
        : lastEnd;
    if (effectiveTotal > lastEnd && (effectiveTotal - lastEnd) >= safeDurationThreshold) {
      segments.add(SilenceSegment(
        start: lastEnd,
        end: effectiveTotal,
        duration: effectiveTotal - lastEnd,
      ));
    }

    LoggerService.instance.log(LogLevel.info, 'SilenceDetector', 'Detected ${segments.length} silence segments via word timings');
    return segments;
  }

  List<SilenceSegment> generateActiveSegments({
    required List<SilenceSegment> silenceSegments,
    required double totalDuration,
  }) {
    if (totalDuration.isNaN || totalDuration.isInfinite || totalDuration <= 0.0) return [];
    final List<SilenceSegment> activeSegments = [];
    double currentPos = 0.0;

    for (final silence in silenceSegments) {
      if (currentPos >= totalDuration) break;
      final silenceStart = math.min(silence.start, totalDuration);
      if (silenceStart > currentPos) {
        activeSegments.add(SilenceSegment(
          start: currentPos,
          end: silenceStart,
          duration: silenceStart - currentPos,
        ));
      }
      currentPos = math.min(silence.end, totalDuration);
    }

    if (currentPos < totalDuration) {
      activeSegments.add(SilenceSegment(
        start: currentPos,
        end: totalDuration,
        duration: totalDuration - currentPos,
      ));
    }

    return activeSegments;
  }
}
