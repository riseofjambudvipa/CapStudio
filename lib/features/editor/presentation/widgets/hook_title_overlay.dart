// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../app/theme.dart';
import '../../../../core/utils/color_utils.dart';
import '../../../../core/video/hook_title_models.dart';

/// Floating live Hook Title card rendered over the video viewport.
///
/// Implements 1:1 creator hook banners matching viral short-form studios:
/// - Dynamic vertical positioning via `positionYPct`
/// - Visual typography scaling via `sizePct`
/// - 17 creator hook styles (`Tiktok`, `Pierre`, `NEO`, `Sam`, `Bold Impact`, etc.)
/// - Entrance and exit fade/scale animations
/// - Live display duration or full-video persistence toggle
class HookTitleOverlay extends StatelessWidget {
  final double currentTime;
  final HookTitleConfig config;
  final double videoWidth;
  final double videoHeight;

  const HookTitleOverlay({
    super.key,
    required this.currentTime,
    required this.config,
    required this.videoWidth,
    required this.videoHeight,
  });

  @override
  Widget build(BuildContext context) {
    if (!config.hasText || kHookTitleThemes.isEmpty) {
      return const SizedBox.shrink();
    }

    // Check display time window
    final inTimeWindow = config.showForFullVideo || (currentTime <= config.durationSeconds);
    if (!inTimeWindow) return const SizedBox.shrink();

    // Find active theme preset safely
    HookTitleTheme? matchedTheme;
    for (final t in kHookTitleThemes) {
      if (t.id == config.themeId) {
        matchedTheme = t;
        break;
      }
    }
    final theme = matchedTheme ?? kHookTitleThemes[0];

    final bgColor = ColorUtils.fromHex(
      config.backgroundColorHex,
      fallback: theme.backgroundColor,
    );

    final textColor = ColorUtils.fromHex(
      config.fontColorHex,
      fallback: theme.textColor,
    );

    // Compute animation parameters (fade & subtle scale)
    double opacity = 1.0;
    double scale = 1.0;

    if (config.enableAnimation) {
      const enterDur = 0.35;
      const exitDur = 0.35;

      // Entrance animation
      final enterProgress = (currentTime / enterDur).clamp(0.0, 1.0);
      opacity = enterProgress;
      scale = 0.88 + (0.12 * enterProgress);

      // Exit fade animation if not showing for full video
      if (!config.showForFullVideo && currentTime > (config.durationSeconds - exitDur)) {
        final exitProgress = ((config.durationSeconds - currentTime) / exitDur).clamp(0.0, 1.0);
        opacity = opacity * exitProgress;
        scale = 0.88 + (0.12 * exitProgress);
      }
    }

    if (opacity <= 0.01) return const SizedBox.shrink();

    // Font weight mapping
    final fontWeight = switch (config.fontWeight.toLowerCase()) {
      'extrabold' || 'heavy' => FontWeight.w800,
      'black' => FontWeight.w900,
      'semibold' => FontWeight.w600,
      'medium' => FontWeight.w500,
      'normal' || 'regular' => FontWeight.w400,
      _ => FontWeight.w700,
    };

    return Positioned.fill(
      child: LayoutBuilder(
        builder: (context, constraints) {
          final renderWidth = constraints.maxWidth > 0
              ? constraints.maxWidth
              : (videoWidth > 0 ? videoWidth : 360.0);
          final renderHeight = constraints.maxHeight > 0
              ? constraints.maxHeight
              : (videoHeight > 0 ? videoHeight : 640.0);
          final fontSize = (renderWidth * (config.sizePct / 100.0) * 0.16).clamp(11.0, 24.0);
          final maxTop = (renderHeight - 50.0) > 8.0 ? (renderHeight - 50.0) : 8.0;
          final topPosition = (renderHeight * (config.positionYPct / 100.0)).clamp(8.0, maxTop);

          return Align(
            alignment: Alignment.topCenter,
            child: Padding(
              padding: EdgeInsets.only(top: topPosition, left: 16, right: 16),
              child: Opacity(
                opacity: opacity.clamp(0.0, 1.0),
                child: Transform.scale(
                  scale: scale.clamp(0.8, 1.2),
                  child: Container(
                    constraints: BoxConstraints(
                      maxWidth: (renderWidth * 0.88).clamp(160.0, 480.0),
                    ),
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                    decoration: BoxDecoration(
                      color: bgColor,
                      borderRadius: BorderRadius.circular(10),
                      border: (theme.hasBorder || theme.accentColor != null)
                          ? Border.all(
                              color: theme.accentColor ?? textColor.withValues(alpha: 0.3),
                              width: 1.5,
                            )
                          : null,
                      boxShadow: theme.hasGlow
                          ? [
                              BoxShadow(
                                color: (theme.accentColor ?? textColor).withValues(alpha: 0.45),
                                blurRadius: 18,
                                spreadRadius: 2,
                              ),
                            ]
                          : [
                              BoxShadow(
                                color: Colors.black.withValues(alpha: 0.28),
                                blurRadius: 12,
                                offset: const Offset(0, 4),
                              ),
                            ],
                    ),
                    child: Text(
                      config.text,
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        fontFamily: config.fontFamily.isNotEmpty ? config.fontFamily : theme.fontFamily,
                        fontFamilyFallback: AppThemeData.fontFallbacks,
                        fontSize: fontSize,
                        fontWeight: fontWeight,
                        color: textColor,
                        height: 1.2,
                        letterSpacing: theme.id == 'bold_impact' ? 0.8 : 0.2,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          );
        },
      ),
    );
  }
}
