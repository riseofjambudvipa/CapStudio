// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Adaptive Liquid Glass ThemeExtension (6 WCAG-AA Palettes)
// Module:      apps/capstudio_app/lib/core/theme/studio_glass_theme.dart
// Purpose:     Derives frosted Liquid Glass tokens dynamically from any
//              StudioPalette, supports Reduce Transparency & OS High Contrast
//              opaque fallbacks, and exports the concentricRadius helper.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;
import 'dart:ui' show lerpDouble;

import 'package:material_ui/material_ui.dart';

import 'studio_palettes.dart';

/// Computes a nested corner radius concentric with [outerRadius] inset by
/// [inset], clamped to at least `4.0` logical pixels for crisp geometry.
double concentricRadius(double outerRadius, double inset) {
  return math.max(4.0, outerRadius - inset);
}

/// Adaptive macOS Liquid Glass [ThemeExtension] derived from a [StudioPalette].
@immutable
class StudioGlassTheme extends ThemeExtension<StudioGlassTheme> {
  /// Creates a [StudioGlassTheme] with explicit resolved surface tokens.
  const StudioGlassTheme({
    required this.paletteId,
    required this.paletteName,
    required this.brightness,
    required this.reduceTransparency,
    required this.canvasBackground,
    required this.windowSurface,
    required this.cardSurface,
    required this.elevatedSurface,
    required this.borderGlass,
    required this.borderSpecular,
    required this.divider,
    required this.textPrimary,
    required this.textSecondary,
    required this.textMuted,
    required this.accent,
    required this.onAccent,
    required this.shadowColor,
    required this.blurSigma,
    required this.glassOpacity,
  });

  /// Builds a [StudioGlassTheme] dynamically from any [StudioPalette].
  ///
  /// When [reduceTransparency] is `true`, translucent frosted surfaces fall
  /// back to crisp opaque surfaces with `blurSigma == 0.0` and
  /// `glassOpacity == 1.0`.
  factory StudioGlassTheme.fromPalette(
    StudioPalette palette, {
    bool reduceTransparency = false,
  }) {
    final bool isLight = palette.brightness == Brightness.light;
    final bool isHighContrastPalette =
        palette.id == StudioPaletteId.highContrastAccessible;

    final Color elevatedBase = isLight
        ? Color.lerp(palette.surface, palette.background, 0.35)!
        : Color.lerp(palette.surface, palette.onSurface, 0.07)!;

    final double resolvedOpacity = reduceTransparency
        ? 1.0
        : (isLight ? 0.84 : (isHighContrastPalette ? 0.90 : 0.78));
    final double cardOpacity = reduceTransparency
        ? 1.0
        : (isLight ? 0.80 : (isHighContrastPalette ? 0.88 : 0.72));
    final double elevatedOpacity = reduceTransparency
        ? 1.0
        : (isLight ? 0.90 : (isHighContrastPalette ? 0.94 : 0.84));
    final double resolvedBlur = reduceTransparency
        ? 0.0
        : (isLight ? 16.0 : 18.0);

    final Color resolvedBorder = reduceTransparency || isHighContrastPalette
        ? palette.border
        : palette.border.withValues(alpha: isLight ? 0.85 : 0.72);

    final Color resolvedSpecular = reduceTransparency || isHighContrastPalette
        ? palette.border
        : (isLight
            ? Color.lerp(palette.border, Colors.white, 0.45)!
            : palette.onSurface.withValues(alpha: 0.24));

    final Color resolvedMuted = Color.lerp(
      palette.secondaryText,
      palette.surface,
      isHighContrastPalette ? 0.12 : (isLight ? 0.15 : 0.16),
    )!;

    return StudioGlassTheme(
      paletteId: palette.id,
      paletteName: palette.name,
      brightness: palette.brightness,
      reduceTransparency: reduceTransparency,
      canvasBackground: palette.background,
      windowSurface: palette.surface.withValues(alpha: resolvedOpacity),
      cardSurface: palette.surface.withValues(alpha: cardOpacity),
      elevatedSurface: elevatedBase.withValues(alpha: elevatedOpacity),
      borderGlass: resolvedBorder,
      borderSpecular: resolvedSpecular,
      divider: palette.border.withValues(alpha: isLight ? 0.75 : 0.55),
      textPrimary: palette.onSurface,
      textSecondary: palette.secondaryText,
      textMuted: resolvedMuted,
      accent: palette.accent,
      onAccent: palette.onAccent,
      shadowColor: Colors.black.withValues(alpha: isLight ? 0.08 : 0.34),
      blurSigma: resolvedBlur,
      glassOpacity: resolvedOpacity,
    );
  }

  /// Resolves the active [StudioGlassTheme] from [context], automatically
  /// enforcing crisp opaque surfaces when `MediaQuery.highContrastOf(context)`
  /// is enabled by the OS.
  static StudioGlassTheme of(BuildContext context) {
    final StudioGlassTheme base =
        Theme.of(context).extension<StudioGlassTheme>() ??
        StudioGlassTheme.fromPalette(StudioPalettes.obsidianPro);
    final bool osHighContrast = MediaQuery.highContrastOf(context);
    if (osHighContrast && !base.reduceTransparency) {
      return base.asOpaque();
    }
    return base;
  }

  final StudioPaletteId paletteId;
  final String paletteName;
  final Brightness brightness;
  final bool reduceTransparency;
  final Color canvasBackground;
  final Color windowSurface;
  final Color cardSurface;
  final Color elevatedSurface;
  final Color borderGlass;
  final Color borderSpecular;
  final Color divider;
  final Color textPrimary;
  final Color textSecondary;
  final Color textMuted;
  final Color accent;
  final Color onAccent;
  final Color shadowColor;
  final double blurSigma;
  final double glassOpacity;

  /// Whether this theme uses a light surface polarity.
  bool get isLight => brightness == Brightness.light;

  /// Whether this theme is the High-Contrast Accessible palette.
  bool get isHighContrast =>
      paletteId == StudioPaletteId.highContrastAccessible;

  /// Returns an opaque variant of this theme with `reduceTransparency == true`
  /// and zero blur for accessibility or high-contrast environments.
  StudioGlassTheme asOpaque() {
    if (reduceTransparency && blurSigma == 0.0 && glassOpacity == 1.0) {
      return this;
    }
    final StudioPalette palette = StudioPalettes.byId(paletteId);
    return StudioGlassTheme.fromPalette(palette, reduceTransparency: true);
  }

  /// Subtle diagonal sheen gradient for translucent glass layers; returns
  /// `null` when [reduceTransparency] is enabled.
  LinearGradient? get liquidSheen {
    if (reduceTransparency) {
      return null;
    }
    final Color highlight = isLight ? Colors.white : textPrimary;
    return LinearGradient(
      begin: Alignment.topLeft,
      end: Alignment.bottomRight,
      colors: <Color>[
        highlight.withValues(alpha: isLight ? 0.32 : 0.05),
        highlight.withValues(alpha: isLight ? 0.08 : 0.03),
        Colors.transparent,
        accent.withValues(alpha: isLight ? 0.04 : 0.05),
      ],
      stops: const <double>[0.0, 0.30, 0.72, 1.0],
    );
  }

  /// Builds a standard surface [BoxDecoration] honoring [reduceTransparency].
  BoxDecoration surfaceDecoration({
    double radius = 16.0,
    bool elevated = false,
    bool glow = false,
  }) {
    return BoxDecoration(
      color: elevated ? elevatedSurface : windowSurface,
      gradient: liquidSheen,
      borderRadius: BorderRadius.circular(radius),
      border: Border.all(
        color: glow ? accent.withValues(alpha: 0.65) : borderSpecular,
        width: reduceTransparency || isHighContrast ? 1.2 : 0.9,
      ),
      boxShadow: reduceTransparency
          ? const <BoxShadow>[]
          : <BoxShadow>[
              BoxShadow(
                color: glow ? accent.withValues(alpha: 0.22) : shadowColor,
                blurRadius: glow ? 24 : 16,
                offset: const Offset(0, 6),
              ),
            ],
    );
  }

  @override
  StudioGlassTheme copyWith({
    StudioPaletteId? paletteId,
    String? paletteName,
    Brightness? brightness,
    bool? reduceTransparency,
    Color? canvasBackground,
    Color? windowSurface,
    Color? cardSurface,
    Color? elevatedSurface,
    Color? borderGlass,
    Color? borderSpecular,
    Color? divider,
    Color? textPrimary,
    Color? textSecondary,
    Color? textMuted,
    Color? accent,
    Color? onAccent,
    Color? shadowColor,
    double? blurSigma,
    double? glassOpacity,
  }) {
    return StudioGlassTheme(
      paletteId: paletteId ?? this.paletteId,
      paletteName: paletteName ?? this.paletteName,
      brightness: brightness ?? this.brightness,
      reduceTransparency: reduceTransparency ?? this.reduceTransparency,
      canvasBackground: canvasBackground ?? this.canvasBackground,
      windowSurface: windowSurface ?? this.windowSurface,
      cardSurface: cardSurface ?? this.cardSurface,
      elevatedSurface: elevatedSurface ?? this.elevatedSurface,
      borderGlass: borderGlass ?? this.borderGlass,
      borderSpecular: borderSpecular ?? this.borderSpecular,
      divider: divider ?? this.divider,
      textPrimary: textPrimary ?? this.textPrimary,
      textSecondary: textSecondary ?? this.textSecondary,
      textMuted: textMuted ?? this.textMuted,
      accent: accent ?? this.accent,
      onAccent: onAccent ?? this.onAccent,
      shadowColor: shadowColor ?? this.shadowColor,
      blurSigma: blurSigma ?? this.blurSigma,
      glassOpacity: glassOpacity ?? this.glassOpacity,
    );
  }

  @override
  StudioGlassTheme lerp(
    covariant ThemeExtension<StudioGlassTheme>? other,
    double t,
  ) {
    if (other is! StudioGlassTheme) {
      return this;
    }
    return StudioGlassTheme(
      paletteId: t < 0.5 ? paletteId : other.paletteId,
      paletteName: t < 0.5 ? paletteName : other.paletteName,
      brightness: t < 0.5 ? brightness : other.brightness,
      reduceTransparency:
          t < 0.5 ? reduceTransparency : other.reduceTransparency,
      canvasBackground:
          Color.lerp(canvasBackground, other.canvasBackground, t)!,
      windowSurface: Color.lerp(windowSurface, other.windowSurface, t)!,
      cardSurface: Color.lerp(cardSurface, other.cardSurface, t)!,
      elevatedSurface: Color.lerp(elevatedSurface, other.elevatedSurface, t)!,
      borderGlass: Color.lerp(borderGlass, other.borderGlass, t)!,
      borderSpecular: Color.lerp(borderSpecular, other.borderSpecular, t)!,
      divider: Color.lerp(divider, other.divider, t)!,
      textPrimary: Color.lerp(textPrimary, other.textPrimary, t)!,
      textSecondary: Color.lerp(textSecondary, other.textSecondary, t)!,
      textMuted: Color.lerp(textMuted, other.textMuted, t)!,
      accent: Color.lerp(accent, other.accent, t)!,
      onAccent: Color.lerp(onAccent, other.onAccent, t)!,
      shadowColor: Color.lerp(shadowColor, other.shadowColor, t)!,
      blurSigma: lerpDouble(blurSigma, other.blurSigma, t) ?? blurSigma,
      glassOpacity:
          lerpDouble(glassOpacity, other.glassOpacity, t) ?? glassOpacity,
    );
  }
}

/// Builds a full Material 3 [ThemeData] for [palette] with [StudioGlassTheme]
/// registered in [ThemeData.extensions].
ThemeData buildStudioThemeData(
  StudioPalette palette, {
  bool reduceTransparency = false,
}) {
  final StudioGlassTheme glass = StudioGlassTheme.fromPalette(
    palette,
    reduceTransparency: reduceTransparency,
  );
  final ThemeData base = palette.toThemeData();
  return base.copyWith(
    cardTheme: CardThemeData(
      color: glass.cardSurface,
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(16),
        side: BorderSide(color: glass.borderGlass, width: 0.9),
      ),
    ),
    dividerColor: glass.divider,
    extensions: <ThemeExtension<dynamic>>[glass],
  );
}
