import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../l10n/app_localizations.dart';

class DemoSelectorDialog extends StatelessWidget {
  final ValueChanged<bool> onSelectDemo;

  const DemoSelectorDialog({
    super.key,
    required this.onSelectDemo,
  });

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return PremiumBlurDialog(
      maxWidth: 580,
      borderOpacity: 0.08,
      useScrollView: true,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Expanded(
                child: Text(
                  l10n?.selectDemoFormat ?? 'SELECT DEMO FORMAT',
                  style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.w900,
                    letterSpacing: 1.2,
                    color: AppTheme.accentCyan,
                  ),
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              IconButton(
                icon: Icon(Icons.close, color: AppTheme.secondaryText, size: 20),
                onPressed: () => Navigator.pop(context),
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Text(
            l10n?.selectDemoDesc ??
                'Select a layout format to preview CapStudio\'s high-fidelity caption engine, live word-level animations, and audio waveforms instantly.',
            style: TextStyle(
              fontSize: 13,
              color: AppTheme.secondaryText,
              height: 1.45,
            ),
          ),
          const SizedBox(height: 24),
          LayoutBuilder(
            builder: (context, constraints) {
              final isStacked = constraints.maxWidth < 420;
              final cards = [
                _buildDemoCard(
                  context: context,
                  title: l10n?.landscapeDemo ?? 'Landscape Demo',
                  subtitle: l10n?.landscapeDemoDesc ?? 'Perfect for YouTube, desktop & presentations.',
                  aspectRatio: l10n?.format16x9 ?? '16:9 Format',
                  icon: Icons.desktop_windows_outlined,
                  gradientColor: AppTheme.accentCyan,
                  isStacked: isStacked,
                  onTap: () {
                    Navigator.pop(context);
                    onSelectDemo(true);
                  },
                ),
                _buildDemoCard(
                  context: context,
                  title: l10n?.portraitDemo ?? 'Portrait Demo',
                  subtitle: l10n?.portraitDemoDesc ?? 'Ideal for TikTok, Shorts, Reels & mobile.',
                  aspectRatio: l10n?.format9x16 ?? '9:16 Format',
                  icon: Icons.phone_android_outlined,
                  gradientColor: AppTheme.accentOrange,
                  isStacked: isStacked,
                  onTap: () {
                    Navigator.pop(context);
                    onSelectDemo(false);
                  },
                ),
              ];

              if (isStacked) {
                return Column(
                  children: [
                    cards[0],
                    const SizedBox(height: 10),
                    cards[1],
                  ],
                );
              }

              return Row(
                children: [
                  Expanded(child: cards[0]),
                  const SizedBox(width: 12),
                  Expanded(child: cards[1]),
                ],
              );
            },
          ),
        ],
      ),
    );
  }

  Widget _buildDemoCard({
    required BuildContext context,
    required String title,
    required String subtitle,
    required String aspectRatio,
    required IconData icon,
    required Color gradientColor,
    required VoidCallback onTap,
    required bool isStacked,
  }) {
    final screenWidth = MediaQuery.of(context).size.width;
    final isNarrow = screenWidth < 500;

    if (isStacked) {
      return InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(12),
        child: GlassContainer(
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
          borderRadius: 12,
          borderOpacity: 0.12,
          glowColor: gradientColor,
          glowOpacity: 0.04,
          color: AppTheme.cardBgElevated,
          child: Row(
            children: [
              Container(
                padding: const EdgeInsets.all(10),
                decoration: AppTheme.glassDecoration(
                  color: gradientColor.withValues(alpha: 0.1),
                  borderRadius: 20,
                  borderOpacity: 0.15,
                ),
                child: Icon(icon, color: gradientColor, size: 22),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Wrap(
                      spacing: 8,
                      runSpacing: 4,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: [
                        Text(
                          title,
                          style: TextStyle(
                            fontSize: 13,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.primaryText,
                          ),
                        ),
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                          decoration: AppTheme.glassDecoration(
                            color: gradientColor.withValues(alpha: 0.15),
                            borderRadius: 4,
                            borderOpacity: 0.2,
                          ),
                          child: Text(
                            aspectRatio,
                            style: TextStyle(
                              fontSize: 9,
                              fontWeight: FontWeight.bold,
                              color: gradientColor,
                            ),
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 4),
                    Text(
                      subtitle,
                      style: TextStyle(
                        fontSize: 11,
                        color: AppTheme.mutedText,
                        height: 1.3,
                      ),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.iconMuted, size: 14),
            ],
          ),
        ),
      );
    }

    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(12),
      child: GlassContainer(
        padding: EdgeInsets.all(isNarrow ? 12 : 20),
        borderRadius: 12,
        borderOpacity: 0.12,
        glowColor: gradientColor,
        glowOpacity: 0.04,
        color: AppTheme.cardBgElevated,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Container(
              padding: EdgeInsets.all(isNarrow ? 8 : 10),
              decoration: AppTheme.glassDecoration(
                color: gradientColor.withValues(alpha: 0.1),
                borderRadius: 24,
                borderOpacity: 0.15,
              ),
              child: Icon(icon, color: gradientColor, size: isNarrow ? 20 : 28),
            ),
            SizedBox(height: isNarrow ? 10 : 16),
            Text(
              title,
              style: TextStyle(
                fontSize: isNarrow ? 12 : 15,
                fontWeight: FontWeight.bold,
                color: AppTheme.primaryText,
              ),
            ),
            const SizedBox(height: 6),
            Text(
              subtitle,
              style: TextStyle(
                fontSize: isNarrow ? 10 : 12,
                color: AppTheme.mutedText,
                height: 1.35,
              ),
              maxLines: 3,
              overflow: TextOverflow.ellipsis,
            ),
            SizedBox(height: isNarrow ? 10 : 16),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              decoration: AppTheme.glassDecoration(
                color: gradientColor.withValues(alpha: 0.15),
                borderRadius: 4,
                borderOpacity: 0.2,
              ),
              child: Text(
                aspectRatio,
                style: TextStyle(
                  fontSize: isNarrow ? 8 : 10,
                  fontWeight: FontWeight.bold,
                  color: gradientColor,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  /// Organises and prepares pre-bundled demo media assets for studio testing.
  static Future<String> prepareDemoVideo(bool isLandscape) async {
    final folder = isLandscape ? 'landscape' : 'portrait';

    if (kIsWeb) {
      return 'assets/demo/$folder/demo.mp4';
    }

    final legacyFiles = [
      p.join(AppDirs.support, 'demo_landscape.mp4'),
      p.join(AppDirs.support, 'demo_landscape_subtitles.srt'),
      p.join(AppDirs.support, 'demo_portrait.mp4'),
      p.join(AppDirs.support, 'demo_portrait_subtitles.srt'),
      p.join(AppDirs.support, 'demo.mp4'),
    ];
    for (final path in legacyFiles) {
      try {
        final f = File(path);
        if (f.existsSync()) f.deleteSync();
      } catch (e) {
        LoggerService.instance.debug('Failed to delete legacy demo file $path: $e');
      }
    }

    final targetDir = p.join(AppDirs.assets, 'demo', folder);
    final targetPath = p.join(targetDir, 'demo.mp4');
    final targetFile = File(targetPath);
    if (!await targetFile.exists()) {
      final byteData = await rootBundle.load('assets/demo/$folder/demo.mp4');
      await targetFile.parent.create(recursive: true);
      await targetFile.writeAsBytes(
        byteData.buffer.asUint8List(byteData.offsetInBytes, byteData.lengthInBytes),
        flush: true,
      );
    }

    final srtPath = p.join(targetDir, 'demo_subtitles.srt');
    final srtFile = File(srtPath);
    try {
      final byteData = await rootBundle.load('assets/demo/$folder/demo_subtitles.srt');
      await srtFile.parent.create(recursive: true);
      await srtFile.writeAsBytes(
        byteData.buffer.asUint8List(byteData.offsetInBytes, byteData.lengthInBytes),
        flush: true,
      );
    } catch (e) {
      LoggerService.instance.log(LogLevel.warning, 'Dashboard', 'Failed to prepare demo subtitles: $e');
    }

    return targetPath;
  }
}
