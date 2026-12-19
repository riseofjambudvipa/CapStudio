// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Caption Style Preset Models, Catalogs & Live Preview Renderer
// Module:      apps/capstudio_app/lib/features/studio/caption_style_preset_model.dart
// Purpose:     Defines CaptionVisualVariant, ProCaptionStylePreset, the 120-
//              and 141-style catalogs, and LiveStyledCaptionText renderer.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly < 450 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/caption_style_parity_ext.dart';
import '../editor/caption_style_registry.dart';

/// Visual rendering mode for each CapStudio caption style template.
enum CaptionVisualVariant { boldOutline, pillHighlight, neonGlow, minimalClean, italicSerif, typewriterMono, musicWave }

/// Rich visual preset specification for CapStudio's authentic style cards.
class ProCaptionStylePreset {
  const ProCaptionStylePreset({
    required this.id,
    required this.name,
    required this.category,
    required this.variant,
    required this.baseColor,
    required this.highlightColor,
    this.styleCategory,
    this.highlightBg,
    this.glowColor,
    this.strokeColor = Colors.black,
    this.strokeWidth = 2.5,
    this.letterSpacing = 0.4,
    this.fontWeight = FontWeight.w800,
    this.animationPreset = CaptionAnimationPreset.popBounce,
    this.defaultSfx = '',
    this.uppercase = true,
    this.italic = false,
    this.hasSfx = false,
  });

  /// Converts a registry [KineticCaptionStyle] into a live card preset.
  factory ProCaptionStylePreset.fromKinetic(KineticCaptionStyle spec) {
    final bool hasBg = spec.backgroundColor.a > 0.01;
    final bool hasGlow = spec.category == CaptionStyleCategory.neonCyber ||
        spec.animationPreset == CaptionAnimationPreset.neonPulse ||
        spec.animationPreset == CaptionAnimationPreset.fadeGlow;
    return ProCaptionStylePreset(
      id: spec.id,
      name: spec.name,
      category: spec.category.label,
      styleCategory: spec.category,
      variant: _variantFor(spec.category, hasBg: hasBg),
      baseColor: spec.fillColor,
      highlightColor: spec.highlightColor,
      highlightBg: hasBg ? spec.backgroundColor : null,
      glowColor: hasGlow ? spec.highlightColor : null,
      strokeColor: spec.strokeColor,
      strokeWidth: spec.strokeWidth,
      letterSpacing: spec.letterSpacing,
      fontWeight: spec.fontWeight,
      animationPreset: spec.animationPreset,
      defaultSfx: spec.defaultSfx,
      uppercase: spec.uppercaseDefault,
      italic: spec.category == CaptionStyleCategory.editorialSerif,
      hasSfx: spec.defaultSfx.trim().isNotEmpty,
    );
  }

  final String id;
  final String name;
  final String category;
  final CaptionStyleCategory? styleCategory;
  final CaptionVisualVariant variant;
  final Color baseColor;
  final Color highlightColor;
  final Color? highlightBg;
  final Color? glowColor;
  final Color strokeColor;
  final double strokeWidth;
  final double letterSpacing;
  final FontWeight fontWeight;
  final CaptionAnimationPreset animationPreset;
  final String defaultSfx;
  final bool uppercase;
  final bool italic;
  final bool hasSfx;

  /// Returns a copy with overridden visual properties for live customization.
  ProCaptionStylePreset copyWith({
    Color? highlightColor,
    double? strokeWidth,
    bool? uppercase,
    CaptionAnimationPreset? animationPreset,
    bool? hasSfx,
  }) =>
      ProCaptionStylePreset(
        id: id,
        name: name,
        category: category,
        styleCategory: styleCategory,
        variant: variant,
        baseColor: baseColor,
        highlightColor: highlightColor ?? this.highlightColor,
        highlightBg: highlightBg,
        glowColor: glowColor != null ? (highlightColor ?? glowColor) : null,
        strokeColor: strokeColor,
        strokeWidth: strokeWidth ?? this.strokeWidth,
        letterSpacing: letterSpacing,
        fontWeight: fontWeight,
        animationPreset: animationPreset ?? this.animationPreset,
        defaultSfx: defaultSfx,
        uppercase: uppercase ?? this.uppercase,
        italic: italic,
        hasSfx: hasSfx ?? this.hasSfx,
      );

  static CaptionVisualVariant _variantFor(CaptionStyleCategory cat, {required bool hasBg}) {
    switch (cat) {
      case CaptionStyleCategory.neonCyber:
        return CaptionVisualVariant.neonGlow;
      case CaptionStyleCategory.editorialSerif:
        return CaptionVisualVariant.italicSerif;
      case CaptionStyleCategory.typewriterSfx:
        return CaptionVisualVariant.typewriterMono;
      case CaptionStyleCategory.cinemaSub:
      case CaptionStyleCategory.minimalGlass:
        return CaptionVisualVariant.minimalClean;
      case CaptionStyleCategory.newsroom:
      case CaptionStyleCategory.comicBold:
        return CaptionVisualVariant.pillHighlight;
      case CaptionStyleCategory.kineticPop:
        return hasBg ? CaptionVisualVariant.pillHighlight : CaptionVisualVariant.boldOutline;
      case CaptionStyleCategory.viralShorts:
      case CaptionStyleCategory.devanagariPro:
        return CaptionVisualVariant.boldOutline;
    }
  }
}

/// Alias matching Milestone 6 specification naming while preserving callers.
typedef ProCaptionPreset = ProCaptionStylePreset;

/// Core 120-style catalog converted directly from [CaptionStyleRegistry.allStyles].
final List<ProCaptionStylePreset> kProCaptionPresets = List<ProCaptionStylePreset>.unmodifiable(
  CaptionStyleRegistry.allStyles.map(ProCaptionStylePreset.fromKinetic),
);

/// Unified 141-style parity catalog (120 core + 21 extended creator styles)
/// converted directly from [CaptionStyleParityCatalog.allPresets].
final List<ProCaptionStylePreset> kProCaptionParityPresets = List<ProCaptionStylePreset>.unmodifiable(
  CaptionStyleParityCatalog.allPresets.map(ProCaptionStylePreset.fromKinetic),
);

/// Renders a live miniature or full-stage styled caption preview.
class LiveStyledCaptionText extends StatelessWidget {
  const LiveStyledCaptionText({
    super.key,
    required this.preset,
    required this.words,
    required this.activeIndex,
    this.fontSize = 14,
  });

  final ProCaptionStylePreset preset;
  final List<String> words;
  final int activeIndex;
  final double fontSize;

  @override
  Widget build(BuildContext context) {
    final List<Widget> spans = <Widget>[];
    final double blur = (preset.strokeWidth * 1.6).clamp(1.0, 12.0);
    for (int i = 0; i < words.length; i++) {
      final bool isActive = i == activeIndex;
      final String token = preset.uppercase ? words[i].toUpperCase() : words[i];
      final TextStyle style = TextStyle(
        fontSize: fontSize,
        fontWeight: preset.variant == CaptionVisualVariant.minimalClean
            ? (isActive ? FontWeight.w700 : FontWeight.w500)
            : preset.fontWeight,
        fontStyle: preset.italic ? FontStyle.italic : FontStyle.normal,
        letterSpacing: preset.variant == CaptionVisualVariant.typewriterMono
            ? (preset.letterSpacing < 1.0 ? 1.0 : preset.letterSpacing)
            : preset.letterSpacing,
        color: isActive ? preset.highlightColor : preset.baseColor,
        shadows: <Shadow>[
          Shadow(color: preset.strokeColor.withValues(alpha: 0.9), blurRadius: blur, offset: const Offset(0, 1.4)),
          if (isActive && preset.glowColor != null) Shadow(color: preset.glowColor!.withValues(alpha: 0.88), blurRadius: 14),
        ],
      );
      Widget wordWidget = Text(token, style: style);
      if (isActive && preset.highlightBg != null) {
        wordWidget = Container(
          padding: EdgeInsets.symmetric(horizontal: fontSize * 0.32, vertical: fontSize * 0.1),
          decoration: BoxDecoration(color: preset.highlightBg, borderRadius: BorderRadius.circular(fontSize * 0.3)),
          child: wordWidget,
        );
      }
      spans.add(wordWidget);
    }

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Wrap(
          spacing: fontSize * 0.26,
          runSpacing: fontSize * 0.16,
          alignment: WrapAlignment.center,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: spans,
        ),
        if (preset.variant == CaptionVisualVariant.musicWave) ...<Widget>[
          SizedBox(height: fontSize * 0.25),
          Row(
            mainAxisSize: MainAxisSize.min,
            children: const <double>[5, 11, 7, 13, 8, 10, 5]
                .map((double h) => Container(
                      width: 2.5,
                      height: h,
                      margin: const EdgeInsets.symmetric(horizontal: 1.5),
                      decoration: BoxDecoration(color: StudioTokens.accentCyan, borderRadius: BorderRadius.circular(2)),
                    ))
                .toList(growable: false),
          ),
        ],
      ],
    );
  }
}
