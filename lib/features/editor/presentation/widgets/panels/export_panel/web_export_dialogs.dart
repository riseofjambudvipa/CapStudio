import 'dart:async';
import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:path/path.dart' as p;
import '../../../../../../app/theme.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../../core/utils/web_wasm_bridge.dart';
import '../../../../../../core/video/hook_title_models.dart';
import '../../../../../../core/video/video_web_helper.dart';
import '../../../../../exporter/data/subtitle_exporter.dart';
import '../../../../../../l10n/app_localizations.dart';

/// Modal dialogs and WebAssembly video rendering helpers for browser export.
class WebExportDialogs {
  WebExportDialogs._();

  /// Displays a warning dialog when the local FFmpeg binary is missing.
  static void showFfmpegWarning(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;
    showDialog<void>(
      context: context,
      builder: (ctx) {
        return PremiumBlurDialog(
          maxWidth: 380,
          glowColor: AppTheme.accentOrange,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Icon(Icons.warning_amber_rounded,
                      color: AppTheme.accentOrange, size: 20),
                  const SizedBox(width: 8),
                  Flexible(
                    child: Text(
                      l10n.ffmpegRequiredTitle,
                      style: TextStyle(
                        fontSize: 16,
                        fontWeight: FontWeight.bold,
                        color: AppTheme.primaryText,
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 12),
              Text(
                l10n.ffmpegRequiredBody,
                style: TextStyle(color: AppTheme.secondaryText, fontSize: 13),
              ),
              const SizedBox(height: 20),
              Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  TextButton(
                    onPressed: () => Navigator.pop(ctx),
                    child: Text(l10n.okLabel,
                        style: TextStyle(color: AppTheme.secondaryText)),
                  ),
                ],
              ),
            ],
          ),
        );
      },
    );
  }

  /// Initiates WebAssembly video rendering and subtitle burning inside browser memory.
  static Future<void> startVideoExportWeb({
    required BuildContext context,
    required Project project,
    required String outputName,
    required bool enableStudioSound,
    String? strokeColorHex,
    bool punctuationEnabled = true,
    HookTitleConfig? hookTitleConfig,
  }) async {
    final l10n = AppLocalizations.of(context)!;
    double progress = 0.0;
    String status = 'Initializing...';

    BuildContext? dialogContext;
    StateSetter? dialogSetState;
    unawaited(showDialog(
      context: context,
      barrierDismissible: false,
      builder: (dCtx) {
        dialogContext = dCtx;
        return StatefulBuilder(
          builder: (ctx, setDialogState) {
            dialogSetState = setDialogState;
            return PremiumBlurDialog(
              maxWidth: 400,
              glowColor: AppTheme.accentOrange,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    l10n.exportWebTitle,
                    style: TextStyle(
                      fontSize: 16,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.primaryText,
                    ),
                  ),
                  const SizedBox(height: 16),
                  LinearProgressIndicator(
                    value: progress,
                    color: AppTheme.accentOrange,
                    backgroundColor: AppTheme.dividerColor,
                  ),
                  const SizedBox(height: 16),
                  Text(status,
                      style: TextStyle(
                          color: AppTheme.secondaryText, fontSize: 12)),
                  const SizedBox(height: 8),
                  Text(
                    '${(progress * 100).toStringAsFixed(0)}%',
                    style: TextStyle(
                      color: AppTheme.accentOrange,
                      fontWeight: FontWeight.bold,
                      fontSize: 16,
                    ),
                  ),
                ],
              ),
            );
          },
        );
      },
    ));

    try {
      final assContent = SubtitleExporter.toAss(
        project,
        strokeColorHex: strokeColorHex,
        punctuationEnabled: punctuationEnabled,
        hookTitleConfig: hookTitleConfig,
      );

      final String rawBaseName = outputName.trim().isNotEmpty
          ? outputName.trim()
          : '${p.basenameWithoutExtension(project.name)}_capped';
      final String sanitized =
          rawBaseName.replaceAll(RegExp(r'[^\w\s-]'), '').trim();
      final String baseName =
          sanitized.isNotEmpty ? sanitized : 'export_video';
      final String cleanName =
          baseName.endsWith('.mp4') ? baseName : '$baseName.mp4';

      final optionsJson = jsonEncode({
        'trimStart': project.trimStart,
        'trimEnd': project.trimEnd,
        'duration': project.duration,
        'fileName': cleanName,
        'enableStudioSound': enableStudioSound,
      });

      await WebWasmBridge.exportVideo(
        videoUrl: resolveWebVideoUrl(project.videoPath),
        assContent: assContent,
        optionsJson: optionsJson,
        onProgress: (prg, stat) {
          progress = prg.clamp(0.0, 1.0);
          status = stat;
          if (dialogContext != null && dialogContext!.mounted && dialogSetState != null) {
            dialogSetState!(() {});
          }
        },
      );

      if (dialogContext != null && dialogContext!.mounted) {
        Navigator.pop(dialogContext!);
      }
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(l10n.exportWebSuccess(cleanName)),
            backgroundColor: AppTheme.accentGreen,
          ),
        );
      }
    } catch (e) {
      if (dialogContext != null && dialogContext!.mounted) {
        Navigator.pop(dialogContext!);
      }
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(l10n.exportWebFailed('$e')),
            backgroundColor: AppTheme.accentRed,
          ),
        );
      }
    }
  }
}
