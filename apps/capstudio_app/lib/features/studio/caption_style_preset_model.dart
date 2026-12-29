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

import '../editor/caption_style_parity_ext.dart';
import '../editor/caption_style_registry.dart';
import 'caption_style_rich_preview.dart';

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

/// Renders a live miniature or full-stage styled caption preview with authentic
/// multi-layer visual effects (true strokes, pills, neon bloom, progress bars).
class LiveStyledCaptionText extends StatelessWidget {
  const LiveStyledCaptionText({
    super.key,
    required this.preset,
    required this.words,
    required this.activeIndex,
    this.fontSize = 14,
    this.onLightSurface = false,
  });

  final ProCaptionStylePreset preset;
  final List<String> words;
  final int activeIndex;
  final double fontSize;
  final bool onLightSurface;

  @override
  Widget build(BuildContext context) {
    final StyleCardVisualRecipe recipe = StyleCardVisualRecipe.forPreset(preset);
    final List<Widget> spans = <Widget>[];
    for (int i = 0; i < words.length; i++) {
      final bool isActive = i == activeIndex;
      final String token = preset.uppercase ? words[i].toUpperCase() : words[i];
      spans.add(
        RichStyledWordSpan(
          token: token,
          preset: preset,
          recipe: recipe,
          isActive: isActive,
          fontSize: fontSize,
          onLightSurface: onLightSurface,
        ),
      );
    }
    if (recipe.showTypewriterCursor) {
      spans.add(
        Container(
          width: (fontSize * 0.14).clamp(1.6, 3.0),
          height: fontSize * 1.05,
          decoration: BoxDecoration(
            color: preset.highlightColor,
            borderRadius: BorderRadius.circular(1),
          ),
        ),
      );
    }

    Widget phraseRow = Wrap(
      spacing: fontSize * 0.26,
      runSpacing: fontSize * 0.16,
      alignment: WrapAlignment.center,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: spans,
    );

    if (recipe.fullPhrasePill) {
      phraseRow = Container(
        padding: EdgeInsets.symmetric(horizontal: fontSize * 0.52, vertical: fontSize * 0.20),
        decoration: BoxDecoration(
          color: recipe.pillColor,
          borderRadius: BorderRadius.circular(fontSize * 0.36),
          boxShadow: <BoxShadow>[
            BoxShadow(color: recipe.pillColor.withValues(alpha: 0.38), blurRadius: 10, offset: const Offset(0, 2)),
          ],
        ),
        child: phraseRow,
      );
    }

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        phraseRow,
        CaptionEffectAccentBar(recipe: recipe, fontSize: fontSize),
      ],
    );
  }
}
