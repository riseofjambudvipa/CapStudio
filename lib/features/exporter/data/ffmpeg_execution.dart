import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;
import 'dart:typed_data';
import 'package:flutter/foundation.dart' show visibleForTesting, kIsWeb;
import 'package:path/path.dart' as p;
import 'package:ffmpeg_kit_flutter_new/ffmpeg_kit.dart';
import 'package:ffmpeg_kit_flutter_new/ffmpeg_kit_config.dart';
import 'package:ffmpeg_kit_flutter_new/ffmpeg_session.dart';
import 'package:ffmpeg_kit_flutter_new/return_code.dart';
import 'package:ffmpeg_kit_flutter_new/statistics.dart';
import 'package:ffmpeg_kit_flutter_new/level.dart';
import 'package:ffmpeg_kit_flutter_new/log.dart';
import '../../../core/database/schemas/project.dart';
import '../../../core/database/schemas/word.dart';
import '../../../core/ffmpeg/ffmpeg_locator.dart';
import '../../../core/logger/logger_service.dart';
import '../../../core/settings/settings_service.dart';
import '../../../core/assets/emoji_image.dart';
import '../../../core/video/viral_clip_models.dart' show AspectConversionMode;
import '../../../core/video/video_probe.dart' show probeVideoMetadata;
import '../../editor/domain/caption_engine.dart';
import 'ass_script_builder.dart' show generateAssScript;
import 'ffmpeg_filters.dart' show FfmpegFilterBuilder;
import '../../../core/video/background_music_models.dart' show BackgroundMusicConfig;
import '../../../core/video/b_roll_models.dart' show BRollClip, CameraZoomCue;
import '../../../core/video/hook_title_models.dart' show HookTitleConfig;
import '../../../core/video/retention_progress_bar_models.dart';
import '../../../core/audio/audio_mastering_models.dart' show AudioMasteringConfig;
import '../../../core/audio/speaker_diarization_service.dart' show SpeakerInterval;
import '../../../core/utils/schema_clones.dart';
import 'ffmpeg_exporter.dart' show ExportProgress, SfxExportItem;

part 'ffmpeg_mobile_execution.dart';
part 'ffmpeg_desktop_execution.dart';

final Map<String, List<String>> _cachedFunctionalEncoders = {};

/// Probes the local FFmpeg build to see which hardware encoders are functionally available.
Future<List<String>> probeAvailableEncoders(String ffmpegPath) async {
  if (_cachedFunctionalEncoders.containsKey(ffmpegPath)) {
    return _cachedFunctionalEncoders[ffmpegPath]!;
  }

  final functional = <String>[];
  try {
    final candidates = <String>[];
    if (!kIsWeb && Platform.isWindows) {
      candidates.addAll(['h264_mf', 'h264_nvenc', 'h264_qsv', 'h264_amf']);
    } else if (!kIsWeb && Platform.isMacOS) {
      candidates.addAll(['h264_videotoolbox']);
    } else if (!kIsWeb && Platform.isLinux) {
      candidates.addAll(['h264_nvenc', 'h264_vaapi', 'h264_qsv']);
    }

    for (final encoder in candidates) {
      try {
        final res = await Process.run(
          ffmpegPath,
          ['-y', '-f', 'lavfi', '-i', 'nullsrc=s=64x64:d=0.04', '-c:v', encoder, '-f', 'null', '-'],
        ).timeout(const Duration(milliseconds: 1500));
        if (res.exitCode == 0) {
          functional.add(encoder);
        }
      } catch (e) {
        LoggerService.instance.debug('Encoder probe skipped for $encoder: $e');
      }
    }
  } catch (e) {
    LoggerService.instance.debug('probeAvailableEncoders failed: $e');
  }

  _cachedFunctionalEncoders[ffmpegPath] = functional;
  return functional;
}

/// Executes FFmpeg exports (mobile via ffmpeg_kit, desktop via subprocesses)
/// and exposes the public export API of [FfmpegExporter]. Mixed into the
/// exporter class after the filter builder and font preparation mixins.
mixin FfmpegExecutor on FfmpegFilterBuilder {
  String _ffmpegCliPath = 'ffmpeg';
  Process? _activeProcess;
  FFmpegSession? _activeSession;

  /// Mockable process starter for unit testing offline
  @visibleForTesting
  Future<Process> Function(String executable, List<String> arguments)?
      processStarter;

  void cancelExport() {
    if (_activeProcess != null) {
      try {
        try {
          _activeProcess!.stdin.close();
        } catch (e) {
          LoggerService.instance.debug('cancelExport stdin close skipped: $e');
        }
        if (!kIsWeb && Platform.isWindows) {
          Process.runSync(
              'taskkill', ['/F', '/T', '/PID', _activeProcess!.pid.toString()]);
        } else {
          _activeProcess!.kill(ProcessSignal.sigkill);
        }
      } catch (e) {
        LoggerService.instance.log(LogLevel.error, 'FfmpegExporter',
            'Process force kill taskkill/sigkill failed: $e. Falling back to simple kill.');
        _activeProcess!.kill();
      }
      _activeProcess = null;
      LoggerService.instance.log(LogLevel.action, 'FfmpegExporter',
          'Active FFmpeg export process manually cancelled.');
    }

    if (_activeSession != null) {
      try {
        final sessionId = _activeSession!.getSessionId();
        FFmpegKit.cancel(sessionId);
        LoggerService.instance.log(LogLevel.action, 'FfmpegExporter',
            'Active FFmpeg mobile session $sessionId manually cancelled.');
      } catch (e) {
        LoggerService.instance.log(LogLevel.error, 'FfmpegExporter',
            'FFmpeg mobile session cancel failed: $e. Falling back to cancelAll.');
        FFmpegKit.cancel();
      }
      _activeSession = null;
    }
  }

  String get ffmpegCliPath {
    // Shared locator: explicitly-configured path wins; otherwise discovery
    // includes bundle-relative paths so a packaged app's bundled FFmpeg is
    // found (previously only Directory.current was checked, which misses the
    // bundle). See FfmpegLocator.
    return FfmpegLocator.instance.resolve(
      configured: _ffmpegCliPath == 'ffmpeg' ? null : _ffmpegCliPath,
    );
  }

  /// Configure local FFmpeg executable path
  void configureCli(String path) {
    if (path.trim().isNotEmpty) {
      _ffmpegCliPath = path;
      FfmpegLocator.instance.clearCache(); // Invalidate discovery cache
    }
  }

  /// Checks if the running FFmpeg build has subtitle/ass filter support enabled.
  Future<bool> isSubtitlesFilterSupported() async {
    if (!kIsWeb && (Platform.isWindows || Platform.isMacOS || Platform.isLinux)) {
      // Desktop bundled/system FFmpeg supports libass/subtitles.
      return true;
    }
    // For mobile (Android/iOS) running via ffmpeg_kit, check output of "-filters" command.
    try {
      final session = await FFmpegKit.execute("-filters");
      final output = await session.getOutput();
      if (output != null &&
          (output.contains('subtitles') || output.contains('ass'))) {
        return true;
      }
    } catch (e) {
      LoggerService.instance.debug('FFmpegKit execute filters check failed: $e');
    }
    return false;
  }

  /// Execute FFmpeg in a background process to burn subtitles into output video
  Stream<ExportProgress> exportVideo({
    required Project project,
    required List<Chunk> chunks,
    required String outputFilePath,
    required String tempDir,
    int? fps,
    AspectConversionMode? conversionMode,
    bool enableAudioCrossfade = false,
    double audioCrossfadeDuration = 0.05,
    bool enableStudioSound = false,
    AudioMasteringConfig? audioMastering,
    RetentionProgressBarConfig? progressBarConfig,
    BackgroundMusicConfig? backgroundMusic,
    List<SpeakerInterval>? speakerIntervals,
    List<BRollClip>? bRollClips,
    List<CameraZoomCue>? zoomCues,
    HookTitleConfig? hookTitleConfig,
    String strokeColorHex = '#000000',
    String? captionAnimation,
    bool punctuationEnabled = true,
    String emojiPosition = 'top',
    double videoBrightness = 1.0,
    double videoContrast = 1.0,
    double videoSaturation = 1.0,
    double videoTemperature = 1.0,
    String? textLabelType,
    String? videoShadowId,
  }) async* {
    if (!kIsWeb &&
        !Platform.environment.containsKey('FLUTTER_TEST') &&
        !File(project.videoPath).existsSync()) {
      throw FileSystemException(
          'Source video file does not exist: ${project.videoPath}',
          project.videoPath);
    }
    await prepareFonts();
    final tempFontsPath = await prepareTempFontsDir(tempDir);
    try {
      if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
        yield* _exportVideoMobile(
          project: project,
          chunks: chunks,
          outputFilePath: outputFilePath,
          tempDir: tempDir,
          tempFontsDir: tempFontsPath,
          fps: fps,
          conversionMode: conversionMode,
          enableAudioCrossfade: enableAudioCrossfade,
          audioCrossfadeDuration: audioCrossfadeDuration,
          enableStudioSound: enableStudioSound,
          audioMastering: audioMastering,
          progressBarConfig: progressBarConfig,
          backgroundMusic: backgroundMusic,
          speakerIntervals: speakerIntervals,
          bRollClips: bRollClips,
          zoomCues: zoomCues,
          hookTitleConfig: hookTitleConfig,
          strokeColorHex: strokeColorHex,
          captionAnimation: captionAnimation,
          punctuationEnabled: punctuationEnabled,
          emojiPosition: emojiPosition,
          videoBrightness: videoBrightness,
          videoContrast: videoContrast,
          videoSaturation: videoSaturation,
          videoTemperature: videoTemperature,
        );
      } else {
        yield* _exportVideoDesktop(
          project: project,
          chunks: chunks,
          outputFilePath: outputFilePath,
          tempDir: tempDir,
          tempFontsDir: tempFontsPath,
          fps: fps,
          conversionMode: conversionMode,
          enableAudioCrossfade: enableAudioCrossfade,
          audioCrossfadeDuration: audioCrossfadeDuration,
          enableStudioSound: enableStudioSound,
          audioMastering: audioMastering,
          progressBarConfig: progressBarConfig,
          backgroundMusic: backgroundMusic,
          speakerIntervals: speakerIntervals,
          bRollClips: bRollClips,
          zoomCues: zoomCues,
          hookTitleConfig: hookTitleConfig,
          strokeColorHex: strokeColorHex,
          captionAnimation: captionAnimation,
          punctuationEnabled: punctuationEnabled,
          emojiPosition: emojiPosition,
          videoBrightness: videoBrightness,
          videoContrast: videoContrast,
          videoSaturation: videoSaturation,
          videoTemperature: videoTemperature,
        );
      }
    } finally {
      // Clean up dynamic flat fonts directory
      try {
        final dir = Directory(tempFontsPath);
        if (dir.existsSync()) {
          dir.deleteSync(recursive: true);
        }
      } catch (e) {
        LoggerService.instance.debug('Failed to clean up tempFontsPath: $e');
      }
    }
  }

  double _toAbsoluteTime(
      double trimmedTime, List<VideoSegmentSchema> segmentsToUse) {
    double accumulatedTrimmed = 0.0;
    for (final seg in segmentsToUse) {
      final start = seg.start ?? 0.0;
      final end = seg.end ?? 0.0;
      final duration = end - start;
      if (trimmedTime <= accumulatedTrimmed + duration) {
        return start + (trimmedTime - accumulatedTrimmed);
      }
      accumulatedTrimmed += duration;
    }
    if (segmentsToUse.isEmpty) return trimmedTime;
    return segmentsToUse.last.end ?? trimmedTime;
  }

  Stream<ExportProgress> exportVideoSlow({
    required Project project,
    required List<Chunk> chunks,
    required String outputFilePath,
    required String tempDir,
    required int fps,
    required Future<Uint8List?> Function(double time,
            {double? relativeTime, double? exportDuration})
        renderFrame,
    AspectConversionMode? conversionMode,
    bool enableAudioCrossfade = false,
    double audioCrossfadeDuration = 0.05,
    bool enableStudioSound = false,
    AudioMasteringConfig? audioMastering,
    RetentionProgressBarConfig? progressBarConfig,
    BackgroundMusicConfig? backgroundMusic,
    List<SpeakerInterval>? speakerIntervals,
    List<BRollClip>? bRollClips,
    List<CameraZoomCue>? zoomCues,
    HookTitleConfig? hookTitleConfig,
    String strokeColorHex = '#000000',
    String? captionAnimation,
    bool punctuationEnabled = true,
    String emojiPosition = 'top',
    double videoBrightness = 1.0,
    double videoContrast = 1.0,
    double videoSaturation = 1.0,
    double videoTemperature = 1.0,
    String? textLabelType,
    String? videoShadowId,
  }) async* {
    if (!kIsWeb &&
        !Platform.environment.containsKey('FLUTTER_TEST') &&
        !File(project.videoPath).existsSync()) {
      throw FileSystemException(
          'Source video file does not exist: ${project.videoPath}',
          project.videoPath);
    }
    LoggerService.instance.log(LogLevel.action, 'FfmpegExporter',
        'Starting 1:1 Video Export at $fps FPS');
    yield const ExportProgress(progress: 0.0, status: 'rendering');

    final isDesktop = !kIsWeb && (Platform.isWindows || Platform.isMacOS || Platform.isLinux);
    final segmentsToUse = _buildSegments(project);
    final trimmedChunks = _buildTrimmedChunks(chunks, segmentsToUse);

    double totalDuration = 0.0;
    for (final seg in segmentsToUse) {
      totalDuration += ((seg.end ?? 0.0) - (seg.start ?? 0.0));
    }
    if (totalDuration <= 0.0) {
      totalDuration = project.duration;
    }

    final int totalFrames = (totalDuration * fps).ceil();
    final double frameDuration = 1.0 / fps;

    final List<SfxExportItem> sfxItems = [];
    final List<(WordSchema, String)> validEmojiWords = [];
    await collectEmojiAndSfx(trimmedChunks, project.config.emojiPack,
        validEmojiWords, sfxItems, tempDir);

    // Pre-decode all animated emojis into the synchronous cache
    for (final item in validEmojiWords) {
      if (await isAnimatedFile(item.$2)) {
        try {
          await EmojiFrameCache.instance.getFrames(item.$2);
        } catch (e) {
          LoggerService.instance.debug('Failed to pre-decode animated emoji: $e');
        }
      }
    }

    int? sourceWidth;
    int? sourceHeight;
    bool hasAudio = true;
    try {
      final metadata = await probeVideoMetadata(
        videoPath: project.videoPath,
        ffprobePath: FfmpegLocator.instance.resolveFfprobe(
          configured: SettingsService.instance.ffmpegCliPath,
        ),
      );
      if (metadata != null) {
        sourceWidth = metadata.width;
        sourceHeight = metadata.height;
        hasAudio = metadata.hasAudio;
      }
    } catch (e) {
      LoggerService.instance.debug('Failed to probe source metadata in slow export: $e');
    }

    final isProjectVertical = project.height > project.width;
    final Project projectForExport =
        (conversionMode != null && !isProjectVertical)
            ? (SchemaClones.cloneProjectDeep(project)
              ..width = 1080
              ..height = 1920)
            : project;

    final int renderW = projectForExport.width > 0 ? projectForExport.width : 1080;
    final int renderH = projectForExport.height > 0 ? projectForExport.height : 1920;

    String? frameDir;
    Directory? dir;

    final List<String> baseArgs = ['-y', '-i', project.videoPath];

    if (isDesktop) {
      // ZERO-DISK PIPE STREAMING: Input 1 is rawvideo piped into stdin
      baseArgs.addAll([
        '-f', 'rawvideo',
        '-pix_fmt', 'rgba',
        '-s', '${renderW}x$renderH',
        '-framerate', '$fps',
        '-i', '-',
      ]);
    } else {
      // Mobile fallback: file sequence
      frameDir = p.join(tempDir, 'capstudio_frames_${project.projectId}');
      dir = Directory(frameDir);
      if (dir.existsSync()) {
        try {
          dir.deleteSync(recursive: true);
        } catch (e) {
          LoggerService.instance.debug('Failed to delete existing frameDir: $e');
        }
      }
      dir.createSync(recursive: true);
      final String inputSeqPattern = p.join(frameDir, 'frame_%08d.png');
      baseArgs.addAll(['-framerate', '$fps', '-i', inputSeqPattern]);
    }

    final validBRoll = (bRollClips ?? [])
        .where((c) => c.mediaPath.isNotEmpty && File(c.mediaPath).existsSync())
        .toList();
    for (final clip in validBRoll) {
      if (clip.isVideo) {
        baseArgs.addAll(['-stream_loop', '-1', '-i', clip.mediaPath]);
      } else {
        baseArgs.addAll(['-loop', '1', '-i', clip.mediaPath]);
      }
    }

    final validBgm = (backgroundMusic != null &&
            backgroundMusic.hasMusic &&
            backgroundMusic.musicPath != null &&
            File(backgroundMusic.musicPath!).existsSync())
        ? backgroundMusic
        : null;

    if (validBgm != null) {
      baseArgs.addAll(['-i', validBgm.musicPath!]);
    }

    for (final item in sfxItems) {
      baseArgs.addAll(['-i', item.resolvedPath]);
    }

    final filterComplex = buildFilterComplexSlow(
      project: projectForExport,
      segmentsToUse: segmentsToUse,
      sfxItems: sfxItems,
      conversionMode: conversionMode,
      sourceWidth: sourceWidth,
      sourceHeight: sourceHeight,
      fps: fps,
      enableAudioCrossfade: enableAudioCrossfade,
      audioCrossfadeDuration: audioCrossfadeDuration,
      hasAudio: hasAudio,
      enableStudioSound: enableStudioSound,
      audioMastering: audioMastering,
      progressBarConfig: progressBarConfig,
      backgroundMusic: validBgm,
      speakerIntervals: speakerIntervals,
      bRollClips: validBRoll,
      zoomCues: zoomCues,
      videoBrightness: videoBrightness,
      videoContrast: videoContrast,
      videoSaturation: videoSaturation,
      videoTemperature: videoTemperature,
    );

    baseArgs.addAll(['-filter_complex', filterComplex]);
    baseArgs.addAll(['-map', '[v_final]']);
    baseArgs.addAll(['-map', '[a_final]']);

    final settings = SettingsService.instance;
    final List<String> activeCodecArgs = [];
    bool isHardwareEncoder = false;

    if (!kIsWeb && Platform.isIOS) {
      activeCodecArgs.addAll([
        '-c:v',
        'h264_videotoolbox',
        '-b:v',
        '8M',
        '-pix_fmt',
        'yuv420p',
        '-threads',
        '${_getOptimalExportThreads()}'
      ]);
      isHardwareEncoder = true;
    } else if (!kIsWeb && Platform.isAndroid) {
      final useHwExport = settings.useGpu ||
          (settings.gpuEncoder.isNotEmpty && settings.gpuEncoder != 'none');
      if (useHwExport) {
        activeCodecArgs.addAll([
          '-c:v',
          'h264_mediacodec',
          '-b:v',
          '8M',
          '-pix_fmt',
          'yuv420p',
          '-threads',
          '${_getOptimalExportThreads()}'
        ]);
        isHardwareEncoder = true;
      } else {
        activeCodecArgs.addAll([
          '-c:v',
          'libx264',
          '-preset',
          'veryfast',
          '-crf',
          '20',
          '-pix_fmt',
          'yuv420p',
          '-threads',
          '${_getOptimalExportThreads()}'
        ]);
      }
    } else {
      String? chosenEncoder;

      // User preference if explicitly configured
      if (settings.gpuEncoder.isNotEmpty &&
          settings.gpuEncoder != 'none' &&
          settings.gpuEncoder != 'auto') {
        chosenEncoder = settings.gpuEncoder;
      } else if (settings.gpuEncoder != 'none') {
        // Auto-detect top functional hardware encoder by default on Desktop
        final available = await probeAvailableEncoders(ffmpegCliPath);
        if (available.isNotEmpty) {
          if (available.contains('h264_mf')) {
            chosenEncoder = 'h264_mf';
          } else if (available.contains('h264_nvenc')) {
            chosenEncoder = 'h264_nvenc';
          } else if (available.contains('h264_videotoolbox')) {
            chosenEncoder = 'h264_videotoolbox';
          } else if (available.contains('h264_qsv')) {
            chosenEncoder = 'h264_qsv';
          } else if (available.contains('h264_amf')) {
            chosenEncoder = 'h264_amf';
          } else {
            chosenEncoder = available.first;
          }
        }
      }

      if (chosenEncoder != null) {
        if (chosenEncoder == 'h264_nvenc') {
          activeCodecArgs.addAll(['-c:v', 'h264_nvenc', '-preset', 'p4', '-rc:v', 'vbr', '-cq', '19', '-b:v', '14M', '-maxrate', '22M', '-bufsize', '28M', '-pix_fmt', 'yuv420p']);
        } else if (chosenEncoder == 'h264_mf') {
          activeCodecArgs.addAll(['-c:v', 'h264_mf', '-pix_fmt', 'yuv420p', '-b:v', '14M']);
        } else if (chosenEncoder == 'h264_videotoolbox') {
          activeCodecArgs.addAll(['-c:v', 'h264_videotoolbox', '-pix_fmt', 'yuv420p', '-b:v', '14M']);
        } else {
          activeCodecArgs.addAll(['-c:v', chosenEncoder, '-b:v', '14M', '-pix_fmt', 'yuv420p']);
        }
        isHardwareEncoder = true;
        LoggerService.instance.log(LogLevel.action, 'FfmpegExporter', 'Hardware acceleration enabled using: $chosenEncoder (High Fidelity 14M)');
      } else {
        // High-fidelity CPU encoding fallback (CRF 18 for visually lossless studio quality)
        activeCodecArgs.addAll([
          '-c:v', 'libx264',
          '-preset', 'veryfast',
          '-crf', '18',
          '-pix_fmt', 'yuv420p',
          '-threads', '${_getOptimalExportThreads()}',
        ]);
        LoggerService.instance.log(LogLevel.action, 'FfmpegExporter', 'Hardware acceleration not available, using libx264 veryfast (CRF 18 visually lossless)');
      }
    }

    final ext = p.extension(outputFilePath);
    final safeExt = ext.isNotEmpty ? ext : '.mp4';
    final stagingPath = '${p.withoutExtension(outputFilePath)}_partial$safeExt';
    final stagingFile = File(stagingPath);
    final String containerFormat = safeExt.replaceFirst('.', '').toLowerCase();

    final List<String> primaryArgs = [
      ...baseArgs,
      ...activeCodecArgs,
      '-c:a',
      'aac',
      '-b:a',
      '192k',
      '-t',
      totalDuration.toStringAsFixed(3),
      '-r',
      '$fps',
      '-f',
      containerFormat,
      stagingPath,
    ];

    bool success = false;
    String? lastError;

    try {
      // Smart Gap Skipping helper
      bool hasOverlayAt(double relativeTime) {
        if (videoShadowId != null &&
            videoShadowId.isNotEmpty &&
            videoShadowId != 'none') {
          return true;
        }
        if (textLabelType != null &&
            textLabelType.isNotEmpty &&
            textLabelType != 'none') {
          return true;
        }
        if (progressBarConfig != null) return true;
        if (hookTitleConfig != null && hookTitleConfig.hasText) {
          final htEnd = hookTitleConfig.showForFullVideo
              ? double.infinity
              : hookTitleConfig.durationSeconds;
          if (relativeTime >= 0.0 && relativeTime <= htEnd) {
            return true;
          }
        }
        for (final chunk in trimmedChunks) {
          final start = chunk.startTime - 0.25;
          final end = chunk.endTime + 0.25;
          if (relativeTime >= start && relativeTime <= end) {
            return true;
          }
        }
        return false;
      }

      Uint8List? cachedBlankFrame;
      Future<void> desktopFrameWriter(IOSink stdin) async {
        try {
          for (int i = 0; i < totalFrames; i++) {
            if (_activeProcess == null) break;
            final double time = i * frameDuration;
            final double absoluteTime = _toAbsoluteTime(time, segmentsToUse);

            if (!hasOverlayAt(time)) {
              // Smart Gap Skipping: pipe zeroed RGBA buffer
              cachedBlankFrame ??= Uint8List(renderW * renderH * 4);
              try {
                stdin.add(cachedBlankFrame!);
                if (i % 30 == 0) {
                  await stdin.flush().timeout(
                    const Duration(milliseconds: 500),
                    onTimeout: () {},
                  );
                }
              } on SocketException catch (_) {
                break;
              } on HttpException catch (_) {
                break;
              } on StateError catch (_) {
                break;
              } catch (e) {
                LoggerService.instance.debug('Pipe gap write error: $e');
                break;
              }
            } else {
              final bytes = await renderFrame(
                absoluteTime,
                relativeTime: time,
                exportDuration: totalDuration,
              );
              final frameBytes = bytes ?? (cachedBlankFrame ??= Uint8List(renderW * renderH * 4));
              try {
                stdin.add(frameBytes);
                // Pipeline async pipe writes: flush periodically to prevent main thread blocking
                if (i % 15 == 0) {
                  await stdin.flush().timeout(
                    const Duration(milliseconds: 500),
                    onTimeout: () {},
                  );
                }
              } on SocketException catch (_) {
                break;
              } on HttpException catch (_) {
                break;
              } on StateError catch (_) {
                break;
              } catch (e) {
                LoggerService.instance.debug('Pipe frame write error: $e');
                break;
              }
            }
          }
          try {
            await stdin.flush().timeout(
              const Duration(milliseconds: 500),
              onTimeout: () {},
            );
          } catch (e) {
            LoggerService.instance.debug('desktopFrameWriter stdin flush skipped: $e');
          }
        } catch (e) {
          LoggerService.instance.debug('desktopFrameWriter exception: $e');
        }
      }

      // If mobile, render frames to PNG sequence on disk
      if (!isDesktop) {
        for (int i = 0; i < totalFrames; i++) {
          final double time = i * frameDuration;
          final double absoluteTime = _toAbsoluteTime(time, segmentsToUse);

          final bytes = await renderFrame(
            absoluteTime,
            relativeTime: time,
            exportDuration: totalDuration,
          );
          if (bytes == null) {
            throw Exception('Failed to render frame $i at time $absoluteTime');
          }

          final framePath =
              p.join(frameDir!, 'frame_${i.toString().padLeft(8, '0')}.png');
          await File(framePath).writeAsBytes(bytes);

          final double renderProgress = (i / totalFrames) * 0.70;
          yield ExportProgress(
            progress: renderProgress,
            status: 'rendering',
          );
        }
      }

      if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
        await for (final prog
            in _executeMobileFFmpeg(primaryArgs, totalDuration)) {
          final double mappedProgress = 0.70 + (prog.progress * 0.30);
          yield ExportProgress(
              progress: mappedProgress, status: prog.status, error: prog.error);
          if (prog.status == 'completed') success = true;
          if (prog.status == 'failed') lastError = prog.error;
        }
        if (!success && isHardwareEncoder) {
          LoggerService.instance.log(LogLevel.warning, 'FfmpegExporter',
              'Mobile slow hardware export failed. Falling back to software libx264.');
          if (stagingFile.existsSync()) {
            try {
              await stagingFile.delete();
            } catch (e) {
              LoggerService.instance.debug('Failed to delete stagingFile before mobile slow fallback: $e');
            }
          }
          final List<String> fallbackCodecArgs = [
            '-c:v', 'libx264',
            '-preset', 'veryfast',
            '-crf', '20',
            '-pix_fmt', 'yuv420p',
            '-threads', '${_getOptimalExportThreads()}',
          ];
          final List<String> fallbackArgs = [
            ...baseArgs,
            ...fallbackCodecArgs,
            '-c:a', 'aac',
            '-b:a', '192k',
            '-t', totalDuration.toStringAsFixed(3),
            '-r', '$fps',
            '-f', containerFormat,
            stagingPath,
          ];
          await for (final prog
              in _executeMobileFFmpeg(fallbackArgs, totalDuration)) {
            final double mappedProgress = 0.70 + (prog.progress * 0.30);
            yield ExportProgress(
                progress: mappedProgress, status: prog.status, error: prog.error);
            if (prog.status == 'completed') success = true;
            if (prog.status == 'failed') lastError = prog.error;
          }
        }
      } else {
        try {
          await for (final prog
              in _executeDesktopFFmpegProcess(primaryArgs, totalDuration, frameWriter: isDesktop ? desktopFrameWriter : null)) {
            final double mappedProgress = isDesktop ? prog.progress : (0.70 + (prog.progress * 0.30));
            yield ExportProgress(
                progress: mappedProgress,
                status: prog.status,
                error: prog.error);
          }
          success = true;
        } catch (e) {
          lastError = e.toString();
          if (isHardwareEncoder) {
            LoggerService.instance.log(LogLevel.warning, 'FfmpegExporter',
                'Desktop slow hardware export failed. Falling back to software libx264.');
            final List<String> fallbackCodecArgs = [
              '-c:v',
              'libx264',
              '-preset',
              'veryfast',
              '-crf',
              '20',
              '-pix_fmt',
              'yuv420p',
              '-threads',
              '${_getOptimalExportThreads()}',
            ];
            final List<String> fallbackArgs = [
              ...baseArgs,
              ...fallbackCodecArgs,
              '-c:a',
              'aac',
              '-b:a',
              '192k',
              '-t',
              totalDuration.toStringAsFixed(3),
              '-r',
              '$fps',
              '-f',
              containerFormat,
              stagingPath,
            ];
            try {
              await for (final prog in _executeDesktopFFmpegProcess(
                  fallbackArgs, totalDuration, frameWriter: isDesktop ? desktopFrameWriter : null)) {
                final double mappedProgress = isDesktop ? prog.progress : (0.70 + (prog.progress * 0.30));
                yield ExportProgress(
                    progress: mappedProgress,
                    status: prog.status,
                    error: prog.error);
              }
              success = true;
            } catch (fallbackErr) {
              LoggerService.instance.log(LogLevel.error, 'FfmpegExecutor', 'Fallback export failed: $fallbackErr');
              lastError = fallbackErr.toString();
              success = false;
            }
          }
        }
      }

      if (success) {
        if (stagingFile.existsSync()) {
          try {
            final destFile = File(outputFilePath);
            if (destFile.existsSync()) await destFile.delete();
            try {
              await stagingFile.rename(outputFilePath);
            } catch (renameErr) {
              LoggerService.instance.debug('FfmpegExecution: rename failed, falling back to copy: $renameErr');
              await stagingFile.copy(outputFilePath);
              if (stagingFile.existsSync()) await stagingFile.delete();
            }
          } catch (e) {
            success = false;
            lastError = 'Failed to finalize staged export file: $e';
            LoggerService.instance.log(LogLevel.error, 'FfmpegExecution', lastError);
          }
        }
      }

      if (success) {
        yield const ExportProgress(progress: 1.0, status: 'completed');
      } else {
        yield ExportProgress(
            progress: 0.0,
            status: 'failed',
            error: lastError ?? 'FFmpeg slow export failed.');
      }
    } finally {
      try {
        if (dir != null && dir.existsSync()) {
          dir.deleteSync(recursive: true);
        }
      } catch (e) {
        LoggerService.instance.debug('Failed to delete frame dir in finally: $e');
      }
      for (final item in validEmojiWords) {
        if (item.$2.contains('rendered_emoji_')) {
          try {
            final f = File(item.$2);
            if (f.existsSync()) await f.delete();
          } catch (e) {
            LoggerService.instance.debug('Failed to delete temporary rendered emoji in slow export: $e');
          }
        }
      }
    }
  }

  List<VideoSegmentSchema> _buildSegments(Project project) {
    final maxDur = project.duration > 0 ? project.duration : double.infinity;
    final activeSegments = (project.segments ?? [])
        .where((s) => !(s.isDeleted ?? false))
        .map((s) {
          final start = (s.start ?? 0.0).clamp(0.0, maxDur);
          final end = (s.end ?? maxDur).clamp(start, maxDur);
          return VideoSegmentSchema()
            ..start = start
            ..end = end
            ..isDeleted = false;
        })
        .where((s) => (s.end! - s.start!) > 0.001)
        .toList();

    if (activeSegments.isEmpty) {
      final tStart = project.trimStart.clamp(0.0, maxDur);
      final rawEnd = project.trimEnd > 0 ? project.trimEnd : project.duration;
      final tEnd = rawEnd.clamp(tStart, maxDur);
      return [
        VideoSegmentSchema()
          ..start = tStart
          ..end = tEnd > tStart ? tEnd : maxDur
          ..isDeleted = false,
      ];
    }
    return activeSegments;
  }

  double _toTrimmedTime(
      double absoluteTime, List<VideoSegmentSchema> segmentsToUse) {
    double trimmedTime = 0.0;
    for (final seg in segmentsToUse) {
      final start = seg.start ?? 0.0;
      final end = seg.end ?? 0.0;
      if (absoluteTime >= start && absoluteTime <= end) {
        return trimmedTime + (absoluteTime - start);
      }
      trimmedTime += (end - start);
    }
    if (segmentsToUse.isEmpty) return absoluteTime;
    if (absoluteTime < (segmentsToUse.first.start ?? 0.0)) return 0.0;
    return trimmedTime;
  }

  List<Chunk> _buildTrimmedChunks(
      List<Chunk> chunks, List<VideoSegmentSchema> segmentsToUse) {
    final rawTrimmed = chunks.map((c) {
      final shiftedWords = c.words.map((w) {
        final cloned = WordSchema()
          ..wordId = w.wordId
          ..text = w.text
          ..start =
              w.start != null ? _toTrimmedTime(w.start!, segmentsToUse) : null
          ..end = w.end != null ? _toTrimmedTime(w.end!, segmentsToUse) : null
          ..type = w.type
          ..confidence = w.confidence
          ..splitBefore = w.splitBefore
          ..hidden = w.hidden
          ..emoji = w.emoji
          ..soundEffect = w.soundEffect
          ..soundVolume = w.soundVolume
          ..className = w.className
          ..speaker = w.speaker;
        if (w.emojiConfig != null) {
          cloned.emojiConfig = EmojiConfigSchema()
            ..x = w.emojiConfig!.x
            ..y = w.emojiConfig!.y
            ..scale = w.emojiConfig!.scale
            ..speed = w.emojiConfig!.speed;
        }
        return cloned;
      }).toList();

      return Chunk(
        index: c.index,
        startTime: _toTrimmedTime(c.startTime, segmentsToUse),
        endTime: _toTrimmedTime(c.endTime, segmentsToUse),
        words: shiftedWords,
        speaker: c.speaker,
      );
    }).toList();

    // Enforce strict non-overlapping boundary invariant between consecutive chunks
    final result = <Chunk>[];
    for (int i = 0; i < rawTrimmed.length; i++) {
      final current = rawTrimmed[i];
      double clampedEnd = current.endTime;
      if (i + 1 < rawTrimmed.length) {
        final nextStart = rawTrimmed[i + 1].startTime;
        if (clampedEnd > nextStart) {
          clampedEnd = math.max(current.startTime + 0.01, nextStart);
        }
      }
      result.add(Chunk(
        index: current.index,
        startTime: current.startTime,
        endTime: clampedEnd,
        words: current.words,
        speaker: current.speaker,
      ));
    }
    return result;
  }

  int _getOptimalExportThreads() {
    try {
      final userSetting = SettingsService.instance.exportThreads;
      if (userSetting > 0) {
        return userSetting;
      }
      final cores = kIsWeb ? 4 : Platform.numberOfProcessors;
      if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
        return cores > 4 ? 4 : 2;
      }
      return cores > 8 ? 8 : 4;
    } catch (e) {
      LoggerService.instance.debug('Error detecting optimal export threads: $e');
      return 2;
    }
  }
}
