// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Rich Multi-Effect Caption Style Preview Renderer (v1.0 Parity)
// Module:      apps/capstudio_app/lib/features/studio/caption_style_rich_preview.dart
// Purpose:     Renders authentic multi-layer caption styles (true stroked
//              outlines, neon bloom, full-phrase & active-word pills, progress
//              underlines, 3D shadows, chromatic split, typewriter cursor, and
//              light vs. dark studio preview surfaces) across all 141 presets.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly < 350 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/caption_style_registry.dart';
import 'caption_style_preset_model.dart';

/// Visual card surface & effect recipe derived deterministically per preset.
class StyleCardVisualRecipe {
  const StyleCardVisualRecipe({
    required this.lightSurface,
    required this.cardGradient,
    required this.fullPhrasePill,
    required this.activeWordPill,
    required this.showProgressBar,
    required this.showTrueStroke,
    required this.showChromaticSplit,
    required this.showExtrude3d,
    required this.showTypewriterCursor,
    required this.showMusicWave,
    required this.tiltActiveWord,
    required this.pillColor,
    required this.progressColor,
  });

  /// Resolves a rich, visually distinct recipe for [preset] so all 141 styles
  /// showcase authentic variety in the 3-column gallery and on the live stage.
  factory StyleCardVisualRecipe.forPreset(ProCaptionStylePreset preset) {
    final String key = '${preset.id} ${preset.name}'.toLowerCase();
    final int hash = preset.id.codeUnits.fold<int>(0, (int a, int b) => (a * 31 + b) & 0x7fffffff);

    final bool lightSurface = key.contains('album') ||
        key.contains('music_box') ||
        key.contains('far_from') ||
        key.contains('paper') ||
        key.contains('minimal') ||
        key.contains('editorial') ||
        key.contains('magazine') ||
        key.contains('field_notes') ||
        (preset.variant == CaptionVisualVariant.minimalClean && hash % 2 == 0) ||
        (preset.variant == CaptionVisualVariant.italicSerif && hash % 3 == 0);

    final bool showProgressBar = key.contains('progress') ||
        key.contains('festival') ||
        key.contains('gold') ||
        key.contains('karaoke') ||
        key.contains('timer') ||
        preset.animationPreset == CaptionAnimationPreset.karaokeSweep;

    final bool fullPhrasePill = key.contains('popular') ||
        key.contains('stamp') ||
        key.contains('headline') ||
        key.contains('breaking') ||
        key.contains('news') ||
        (preset.variant == CaptionVisualVariant.pillHighlight && hash % 3 == 0);

    final bool activeWordPill = !fullPhrasePill &&
        (preset.highlightBg != null ||
            preset.variant == CaptionVisualVariant.pillHighlight ||
            key.contains('box') ||
            key.contains('candy') ||
            key.contains('colored') ||
            key.contains('bounce') ||
            (preset.styleCategory == CaptionStyleCategory.kineticPop && hash % 2 == 0));

    final bool showChromaticSplit = key.contains('glitch') ||
        key.contains('cyber') ||
        key.contains('rgb') ||
        key.contains('retro') ||
        (preset.variant == CaptionVisualVariant.neonGlow && hash % 3 == 1);

    final bool showExtrude3d = key.contains('3d') ||
        key.contains('beast') ||
        key.contains('impact') ||
        key.contains('comic') ||
        key.contains('punch') ||
        (preset.variant == CaptionVisualVariant.boldOutline && hash % 3 == 2);

    final bool showMusicWave = preset.variant == CaptionVisualVariant.musicWave ||
        key.contains('music') ||
        key.contains('lyric') ||
        key.contains('beat');

    final bool showTypewriterCursor = preset.variant == CaptionVisualVariant.typewriterMono ||
        key.contains('typewriter') ||
        key.contains('terminal') ||
        key.contains('code');

    final bool showTrueStroke = !lightSurface &&
        (preset.strokeWidth >= 1.2 ||
            preset.variant == CaptionVisualVariant.boldOutline ||
            showExtrude3d);

    final Color pillColor = preset.highlightBg ??
        (fullPhrasePill
            ? preset.highlightColor.withValues(alpha: 0.90)
            : preset.highlightColor);

    final List<Color> grad = lightSurface
        ? const <Color>[Color(0xFFF6F5F1), Color(0xFFEAE8E1)]
        : preset.variant == CaptionVisualVariant.neonGlow
            ? <Color>[
                Color.lerp(const Color(0xFF121218), preset.highlightColor, 0.16)!,
                const Color(0xFF0D0D12),
              ]
            : <Color>[const Color(0xFF1A1A20), const Color(0xFF121216)];

    return StyleCardVisualRecipe(
      lightSurface: lightSurface,
      cardGradient: grad,
      fullPhrasePill: fullPhrasePill,
      activeWordPill: activeWordPill,
      showProgressBar: showProgressBar,
      showTrueStroke: showTrueStroke,
      showChromaticSplit: showChromaticSplit,
      showExtrude3d: showExtrude3d,
      showTypewriterCursor: showTypewriterCursor,
      showMusicWave: showMusicWave,
      tiltActiveWord: activeWordPill && (hash % 2 == 1),
      pillColor: pillColor,
      progressColor: preset.highlightColor,
    );
  }

  final bool lightSurface;
  final List<Color> cardGradient;
  final bool fullPhrasePill;
  final bool activeWordPill;
  final bool showProgressBar;
  final bool showTrueStroke;
  final bool showChromaticSplit;
  final bool showExtrude3d;
  final bool showTypewriterCursor;
  final bool showMusicWave;
  final bool tiltActiveWord;
  final Color pillColor;
  final Color progressColor;
}

/// Renders a single caption word with authentic stroke, neon bloom, 3D shadow,
/// chromatic RGB split, or active-word karaoke pill highlight.
class RichStyledWordSpan extends StatelessWidget {
  const RichStyledWordSpan({
    super.key,
    required this.token,
    required this.preset,
    required this.recipe,
    required this.isActive,
    required this.fontSize,
    required this.onLightSurface,
  });

  final String token;
  final ProCaptionStylePreset preset;
  final StyleCardVisualRecipe recipe;
  final bool isActive;
  final double fontSize;
  final bool onLightSurface;

  Color _effectiveInk(Color candidate, Color surfaceBg) {
    final double candLum = candidate.computeLuminance();
    final double bgLum = surfaceBg.computeLuminance();
    if ((candLum - bgLum).abs() < 0.28) {
      return bgLum > 0.45 ? const Color(0xFF141418) : const Color(0xFFFAFAFC);
    }
    return candidate;
  }

  @override
  Widget build(BuildContext context) {
    final Color surfaceRef = onLightSurface ? const Color(0xFFF3F2EE) : const Color(0xFF121216);
    final Color activeBg = recipe.pillColor;
    final bool useWordPill = isActive && recipe.activeWordPill && !recipe.fullPhrasePill;

    final Color fillColor = useWordPill
        ? _effectiveInk(Colors.white, activeBg)
        : recipe.fullPhrasePill
            ? _effectiveInk(isActive ? Colors.white : const Color(0xFFF3F4F6), activeBg)
            : _effectiveInk(isActive ? preset.highlightColor : preset.baseColor, surfaceRef);

    final double strokeW = (preset.strokeWidth * (fontSize / 16.0)).clamp(1.2, 4.0);
    final FontWeight weight = preset.variant == CaptionVisualVariant.minimalClean
        ? (isActive ? FontWeight.w700 : FontWeight.w500)
        : preset.fontWeight;
    final double spacing = preset.variant == CaptionVisualVariant.typewriterMono
        ? (preset.letterSpacing < 1.1 ? 1.1 : preset.letterSpacing)
        : preset.letterSpacing;

    final List<Shadow> shadows = <Shadow>[
      if (recipe.showExtrude3d && !onLightSurface) ...<Shadow>[
        Shadow(color: preset.strokeColor.withValues(alpha: 0.95), offset: const Offset(1.8, 2.2), blurRadius: 0),
        Shadow(color: preset.highlightColor.withValues(alpha: 0.42), offset: const Offset(0, 3.2), blurRadius: 6),
      ] else if (!onLightSurface)
        Shadow(color: preset.strokeColor.withValues(alpha: 0.85), offset: const Offset(0, 1.4), blurRadius: 3.5),
      if (isActive && preset.glowColor != null && !onLightSurface) ...<Shadow>[
        Shadow(color: preset.glowColor!.withValues(alpha: 0.92), blurRadius: 10),
        Shadow(color: preset.glowColor!.withValues(alpha: 0.55), blurRadius: 18),
      ],
    ];

    final TextStyle fillStyle = TextStyle(
      fontSize: fontSize,
      height: 1.12,
      fontWeight: weight,
      fontStyle: preset.italic ? FontStyle.italic : FontStyle.normal,
      letterSpacing: spacing,
      color: fillColor,
      shadows: shadows,
    );

    Widget textLayer = Text(token, style: fillStyle);

    if (recipe.showChromaticSplit && isActive && !onLightSurface) {
      textLayer = Stack(
        clipBehavior: Clip.none,
        children: <Widget>[
          Transform.translate(
            offset: const Offset(-1.4, 0),
            child: Text(token, style: fillStyle.copyWith(color: const Color(0xBB22D3EE), shadows: const <Shadow>[])),
          ),
          Transform.translate(
            offset: const Offset(1.4, 0),
            child: Text(token, style: fillStyle.copyWith(color: const Color(0xBBF43F5E), shadows: const <Shadow>[])),
          ),
          textLayer,
        ],
      );
    } else if (recipe.showTrueStroke && !useWordPill && !recipe.fullPhrasePill) {
      final Paint strokePaint = Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = strokeW
        ..strokeJoin = StrokeJoin.round
        ..color = preset.strokeColor;
      textLayer = Stack(
        children: <Widget>[
          Text(token, style: fillStyle.copyWith(color: null, foreground: strokePaint, shadows: const <Shadow>[])),
          textLayer,
        ],
      );
    }

    if (useWordPill) {
      textLayer = Container(
        padding: EdgeInsets.symmetric(horizontal: fontSize * 0.34, vertical: fontSize * 0.12),
        decoration: BoxDecoration(
          color: activeBg,
          borderRadius: BorderRadius.circular(fontSize * 0.32),
          boxShadow: <BoxShadow>[
            BoxShadow(color: activeBg.withValues(alpha: 0.42), blurRadius: 8, offset: const Offset(0, 2)),
          ],
        ),
        child: textLayer,
      );
      if (recipe.tiltActiveWord) {
        textLayer = Transform.rotate(angle: -0.035, child: textLayer);
      }
    }

    return textLayer;
  }
}

/// Decorative progress underline or audio wave strip paired with styled captions.
class CaptionEffectAccentBar extends StatelessWidget {
  const CaptionEffectAccentBar({
    super.key,
    required this.recipe,
    required this.fontSize,
  });

  final StyleCardVisualRecipe recipe;
  final double fontSize;

  @override
  Widget build(BuildContext context) {
    if (recipe.showMusicWave) {
      return Padding(
        padding: EdgeInsets.only(top: fontSize * 0.24),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: const <double>[4, 10, 6, 12, 7, 9, 4]
              .map((double h) => Container(
                    width: 2.4,
                    height: h,
                    margin: const EdgeInsets.symmetric(horizontal: 1.4),
                    decoration: BoxDecoration(
                      color: recipe.lightSurface ? const Color(0xFF18181B) : StudioTokens.accentAmber,
                      borderRadius: BorderRadius.circular(2),
                    ),
                  ))
              .toList(growable: false),
        ),
      );
    }
    if (recipe.showProgressBar) {
      final double barW = (fontSize * 4.4).clamp(44.0, 120.0);
      return Padding(
        padding: EdgeInsets.only(top: fontSize * 0.28),
        child: SizedBox(
          width: barW,
          height: 5,
          child: Stack(
            alignment: AlignmentDirectional.centerStart,
            children: <Widget>[
              Container(
                height: 2,
                decoration: BoxDecoration(
                  color: Colors.white.withValues(alpha: 0.20),
                  borderRadius: BorderRadius.circular(999),
                ),
              ),
              Container(
                width: barW * 0.56,
                height: 2.2,
                decoration: BoxDecoration(
                  color: recipe.progressColor,
                  borderRadius: BorderRadius.circular(999),
                  boxShadow: <BoxShadow>[
                    BoxShadow(color: recipe.progressColor.withValues(alpha: 0.65), blurRadius: 6),
                  ],
                ),
              ),
              PositionedDirectional(
                start: barW * 0.56 - 2.5,
                child: Container(
                  width: 5,
                  height: 5,
                  decoration: BoxDecoration(color: recipe.progressColor, shape: BoxShape.circle),
                ),
              ),
            ],
          ),
        ),
      );
    }
    return const SizedBox.shrink();
  }
}
