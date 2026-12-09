// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';
import 'package:ffmpeg_kit_flutter_new/ffmpeg_kit.dart';
import 'package:ffmpeg_kit_flutter_new/return_code.dart';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import '../../../../dashboard/presentation/views/dashboard/ai_thumbnail_dialog.dart';
import 'package:flutter/material.dart';
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/database/schemas/project.dart';
import '../../../../../core/ffmpeg/ffmpeg_locator.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/settings/settings_service.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/video/b_roll_models.dart';
import '../../../../../core/video/hook_title_models.dart';
import '../../../../../core/brand/brand_kit_service.dart';

/// Helper for thumbnail capture/generation and brand watermark overlays.
class EditorPreviewActionsHelper {
  EditorPreviewActionsHelper._();

  /// Captures a high-resolution frame at current playhead position as video thumbnail.
  static Future<void> captureFrameAsThumbnail({
    required BuildContext context,
    required Project project,
    required double currentTime,
    required ValueChanged<String> onThumbnailUpdated,
  }) async {
    if (kIsWeb) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Video frame capture not supported on web.')),
      );
      return;
    }

    try {
      final thumbDir = Directory(p.join(AppDirs.support, 'thumbnails'));
      if (!await thumbDir.exists()) {
        await thumbDir.create(recursive: true);
      }
      final outPath = p.join(thumbDir.path, '${project.projectId}_${currentTime.toInt()}.jpg');

      final ffmpegPath = FfmpegLocator.instance.resolve(
        configured: SettingsService.instance.ffmpegCliPath,
      );

      final ssSeconds = currentTime.toStringAsFixed(2);
      final args = [
        '-y',
        '-ss', ssSeconds,
        '-i', project.videoPath,
        '-vframes', '1',
        '-q:v', '2',
        outPath,
      ];
      bool ok = false;
      String errLog = '';
      if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
        final session = await FFmpegKit.executeWithArguments(args);
        final rc = await session.getReturnCode();
        ok = ReturnCode.isSuccess(rc) && File(outPath).existsSync();
        if (!ok) errLog = await session.getAllLogsAsString() ?? 'FFmpegKit error';
      } else {
        final process = await Process.run(ffmpegPath, args).timeout(const Duration(seconds: 20));
        ok = process.exitCode == 0 && File(outPath).existsSync();
        if (!ok) errLog = 'FFmpeg exited with ${process.exitCode}: ${process.stderr}';
      }

      if (ok) {
        onThumbnailUpdated(outPath);
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text('Captured video frame at ${ssSeconds}s as project thumbnail!'),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 2),
            ),
          );
        }
      } else {
        throw Exception(errLog);
      }
    } catch (e) {
      LoggerService.instance.error('ThumbnailHelper', 'Failed to capture frame: $e');
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Failed to capture video thumbnail: $e'),
            backgroundColor: AppTheme.accentOrange,
          ),
        );
      }
    }
  }

  /// Prompts user to pick a custom graphic/image from disk to set as thumbnail.
  static Future<void> pickCustomThumbnail({
    required BuildContext context,
    required Project project,
    required ValueChanged<String> onThumbnailUpdated,
  }) async {
    try {
      final result = await FilePicker.pickFiles(type: FileType.image);
      final f = result?.files.firstOrNull;
      String? path = f == null ? null : (kIsWeb ? f.name : f.path);
      if (kIsWeb && f != null) {
        final fileBytes = await f.readAsBytes();
        final lower = f.name.toLowerCase();
        final mime = lower.endsWith('.png')
            ? 'image/png'
            : (lower.endsWith('.webp') ? 'image/webp' : 'image/jpeg');
        path = 'data:$mime;base64,${base64Encode(fileBytes)}';
      }
      if (path != null) {
        onThumbnailUpdated(path);
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: const Text('Custom thumbnail image applied!'),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 2),
            ),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.error('ThumbnailHelper', 'Failed picking thumbnail: $e');
    }
  }

  /// AI Thumbnail Generator: extracts opening hook frame and attaches project branding.
  static Future<void> generateAiThumbnail({
    required BuildContext context,
    required Project project,
    required ValueChanged<String> onThumbnailUpdated,
  }) async {
    await AiThumbnailDialog.show(context);
  }

  /// Prompts user to upload a custom brand logo watermark image.
  static Future<void> pickBrandLogo({
    required BuildContext context,
    required Project project,
    ValueChanged<BRollClip>? onWatermarkClipCreated,
  }) async {
    try {
      final result = await FilePicker.pickFiles(type: FileType.image);
      final f = result?.files.firstOrNull;
      String? logoPath = f == null ? null : (kIsWeb ? f.name : f.path);
      if (kIsWeb && f != null) {
        final fileBytes = await f.readAsBytes();
        final lower = f.name.toLowerCase();
        final mime = lower.endsWith('.png')
            ? 'image/png'
            : (lower.endsWith('.webp') ? 'image/webp' : 'image/jpeg');
        logoPath = 'data:$mime;base64,${base64Encode(fileBytes)}';
      }
      if (f != null && logoPath != null) {
        final kits = await BrandKitService.instance.getBrandKits();
        if (kits.isNotEmpty) {
          await BrandKitService.instance.saveBrandKit(
            kits.first.copyWith(logoPath: logoPath),
          );
        }
        final endTime = project.words.isNotEmpty
            ? (project.words.last.end ?? 60.0)
            : 60.0;
        final clip = BRollClip(
          id: 'brand_watermark_${project.projectId}',
          mediaPath: logoPath,
          startTime: 0.0,
          endTime: endTime,
          name: 'Brand Watermark (${f.name})',
          isPictureInPicture: true,
          pipPosition: 'top_right',
          layout: 'pip',
          hasAudio: false,
          mediaType: 'image',
          thumbnailPath: logoPath,
        );
        onWatermarkClipCreated?.call(clip);
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text('Brand watermark attached: ${f.name}'),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 2),
            ),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.error('BrandHelper', 'Failed picking brand logo: $e');
    }
  }

  /// Prompts user to enter custom brand handle/credit text.
  static Future<void> promptBrandText({
    required BuildContext context,
    required Project project,
    ValueChanged<HookTitleConfig>? onHookTitleUpdated,
  }) async {
    final controller = TextEditingController(text: '@${project.name.toLowerCase().replaceAll(' ', '')}');

    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.cardBgElevated,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(AppTheme.radiusMd),
          side: BorderSide(color: AppTheme.borderGlass),
        ),
        title: Row(
          children: [
            Icon(Icons.text_fields, size: 20, color: AppTheme.accentOrange),
            const SizedBox(width: 8),
            Text('Brand Text / Handle', style: TextStyle(fontSize: 16, color: AppTheme.primaryText)),
          ],
        ),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Enter your creator handle or brand credit overlay:',
              style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
            ),
            const SizedBox(height: 12),
            TextField(
              controller: controller,
              style: TextStyle(fontSize: 13, color: AppTheme.primaryText),
              decoration: InputDecoration(
                filled: true,
                fillColor: AppTheme.surfaceDim,
                hintText: '@username',
                hintStyle: TextStyle(color: AppTheme.mutedText),
                border: OutlineInputBorder(
                  borderRadius: BorderRadius.circular(8),
                  borderSide: BorderSide(color: AppTheme.borderGlass),
                ),
                contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
              ),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text('Cancel', style: TextStyle(color: AppTheme.secondaryText)),
          ),
          ElevatedButton(
            onPressed: () async {
              final handle = controller.text.trim();
              if (handle.isNotEmpty) {
                final endTime = project.words.isNotEmpty
                    ? (project.words.last.end ?? 60.0)
                    : 60.0;
                final currentCfg = await HookTitleService.instance.loadConfig(project.projectId);
                final updatedCfg = currentCfg.copyWith(
                  isVisible: true,
                  text: handle,
                  durationSeconds: endTime,
                  showForFullVideo: true,
                );
                await HookTitleService.instance.saveConfig(project.projectId, updatedCfg);
                onHookTitleUpdated?.call(updatedCfg);
              }
              if (ctx.mounted) Navigator.pop(ctx);
              if (context.mounted) {
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(
                    content: Text('Brand text overlay set to "${controller.text}"'),
                    backgroundColor: AppTheme.accentGreen,
                    duration: const Duration(seconds: 2),
                  ),
                );
              }
            },
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.accentOrange,
              foregroundColor: Colors.white,
            ),
            child: const Text('Apply'),
          ),
        ],
      ),
    );
    controller.dispose();
  }
}
