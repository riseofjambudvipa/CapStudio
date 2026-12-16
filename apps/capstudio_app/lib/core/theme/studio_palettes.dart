// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

/// Cross-platform system emoji & symbol font fallback chain so Linux, macOS,
/// and Windows resolve emoji glyphs cleanly instead of rendering tofu boxes.
const List<String> kStudioFontFamilyFallback = <String>[
  'Noto Color Emoji',
  'Apple Color Emoji',
  'Segoe UI Emoji',
  'Noto Emoji',
  'DejaVu Sans',
];

/// Identifiers for the 6 curated WCAG-AA CapStudio studio palettes.
enum StudioPaletteId {
  obsidianPro,
  midnightIndigo,
  emeraldStudio,
  sunsetCreator,
  paperLight,
  highContrastAccessible,
}

/// Computes the WCAG 2.1 relative luminance of [color] in `[0.0, 1.0]`.
double relativeLuminance(Color color) {
  double linearize(double channel) {
    if (channel <= 0.04045) {
      return channel / 12.92;
    }
    return math.pow((channel + 0.055) / 1.055, 2.4).toDouble();
  }

  final double r = linearize(color.r);
  final double g = linearize(color.g);
  final double b = linearize(color.b);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/// Computes the WCAG 2.1 contrast ratio between [fg] and [bg] in `[1.0, 21.0]`.
double contrastRatio(Color fg, Color bg) {
  final double l1 = relativeLuminance(fg);
  final double l2 = relativeLuminance(bg);
  final double lighter = math.max(l1, l2);
  final double darker = math.min(l1, l2);
  return (lighter + 0.05) / (darker + 0.05);
}

/// Returns `true` when [fg] against [bg] satisfies WCAG AA (`>= 4.5` normal,
/// `>= 3.0` large text).
bool meetsWcagAa(Color fg, Color bg, {bool largeText = false}) {
  return contrastRatio(fg, bg) >= (largeText ? 3.0 : 4.5);
}

/// Returns a high-contrast foreground ink (`Color(0xFF141414)` on bright/amber
/// surfaces or `Color(0xFFF8FAFC)` on dark surfaces) meeting WCAG AA `>= 4.5`.
Color highContrastInkFor(Color bg) {
  const Color darkInk = Color(0xFF141414);
  const Color lightInk = Color(0xFFF8FAFC);
  return contrastRatio(darkInk, bg) >= contrastRatio(lightInk, bg)
      ? darkInk
      : lightInk;
}

TextTheme _applyEmojiFontFallback(TextTheme base) {
  TextStyle patch(TextStyle? style) =>
      (style ?? const TextStyle()).copyWith(
        fontFamilyFallback: kStudioFontFamilyFallback,
      );

  return base.copyWith(
    displayLarge: patch(base.displayLarge),
    displayMedium: patch(base.displayMedium),
    displaySmall: patch(base.displaySmall),
    headlineLarge: patch(base.headlineLarge),
    headlineMedium: patch(base.headlineMedium),
    headlineSmall: patch(base.headlineSmall),
    titleLarge: patch(base.titleLarge),
    titleMedium: patch(base.titleMedium),
    titleSmall: patch(base.titleSmall),
    bodyLarge: patch(base.bodyLarge),
    bodyMedium: patch(base.bodyMedium),
    bodySmall: patch(base.bodySmall),
    labelLarge: patch(base.labelLarge),
    labelMedium: patch(base.labelMedium),
    labelSmall: patch(base.labelSmall),
  );
}

/// Immutable WCAG-AA studio color palette definition.
class StudioPalette {
  const StudioPalette({
    required this.id,
    required this.name,
    required this.brightness,
    required this.background,
    required this.surface,
    required this.onBackground,
    required this.onSurface,
    required this.secondaryText,
    required this.accent,
    required this.onAccent,
    required this.border,
  });

  final StudioPaletteId id;
  final String name;
  final Brightness brightness;
  final Color background;
  final Color surface;
  final Color onBackground;
  final Color onSurface;
  final Color secondaryText;
  final Color accent;
  final Color onAccent;
  final Color border;

  /// Minimum contrast ratio across all primary text and accent pairings.
  double get minimumContrastRatio {
    final List<double> ratios = <double>[
      contrastRatio(onBackground, background),
      contrastRatio(onSurface, surface),
      contrastRatio(secondaryText, background),
      contrastRatio(secondaryText, surface),
      contrastRatio(accent, background),
      contrastRatio(accent, surface),
      contrastRatio(onAccent, accent),
    ];
    return ratios.reduce(math.min);
  }

  /// Returns `true` if every foreground/background pair meets WCAG AA (>= 4.5).
  bool get passesWcagAa => minimumContrastRatio >= 4.5;

  /// Builds a Material 3 [ThemeData] configured with this studio palette and
  /// cross-platform emoji font fallbacks on its [TextTheme].
  ThemeData toThemeData() {
    final ColorScheme scheme = ColorScheme(
      brightness: brightness,
      primary: accent,
      onPrimary: onAccent,
      secondary: accent,
      onSecondary: onAccent,
      error: brightness == Brightness.dark
          ? const Color(0xFFFF8A80)
          : const Color(0xFFB00020),
      onError: brightness == Brightness.dark
          ? const Color(0xFF000000)
          : const Color(0xFFFFFFFF),
      surface: surface,
      onSurface: onSurface,
      outline: border,
    );

    final ThemeData baseTheme = ThemeData(
      useMaterial3: true,
      brightness: brightness,
      colorScheme: scheme,
      fontFamilyFallback: kStudioFontFamilyFallback,
      scaffoldBackgroundColor: background,
      cardColor: surface,
      dividerColor: border,
    );

    return baseTheme.copyWith(
      textTheme: _applyEmojiFontFallback(baseTheme.textTheme),
      primaryTextTheme: _applyEmojiFontFallback(baseTheme.primaryTextTheme),
    );
  }
}

/// Registry of all 6 WCAG-AA contrast-verified CapStudio studio palettes.
class StudioPalettes {
  StudioPalettes._();

  static const StudioPalette obsidianPro = StudioPalette(
    id: StudioPaletteId.obsidianPro,
    name: 'Obsidian Pro',
    brightness: Brightness.dark,
    background: Color(0xFF0B0D12),
    surface: Color(0xFF151923),
    onBackground: Color(0xFFF5F7FA),
    onSurface: Color(0xFFECEFF4),
    secondaryText: Color(0xFFB5BECE),
    accent: Color(0xFFFFB347),
    onAccent: Color(0xFF121212),
    border: Color(0xFF2D3546),
  );

  static const StudioPalette midnightIndigo = StudioPalette(
    id: StudioPaletteId.midnightIndigo,
    name: 'Midnight Indigo',
    brightness: Brightness.dark,
    background: Color(0xFF0C1024),
    surface: Color(0xFF161C3A),
    onBackground: Color(0xFFF2F5FF),
    onSurface: Color(0xFFE8EDFF),
    secondaryText: Color(0xFFB5C0E6),
    accent: Color(0xFF99AEFF),
    onAccent: Color(0xFF0B1024),
    border: Color(0xFF303B6B),
  );

  static const StudioPalette emeraldStudio = StudioPalette(
    id: StudioPaletteId.emeraldStudio,
    name: 'Emerald Studio',
    brightness: Brightness.dark,
    background: Color(0xFF091612),
    surface: Color(0xFF122620),
    onBackground: Color(0xFFF0FDF7),
    onSurface: Color(0xFFE3FAEF),
    secondaryText: Color(0xFFA9D6C5),
    accent: Color(0xFF5CE6B0),
    onAccent: Color(0xFF071A13),
    border: Color(0xFF264D40),
  );

  static const StudioPalette sunsetCreator = StudioPalette(
    id: StudioPaletteId.sunsetCreator,
    name: 'Sunset Creator',
    brightness: Brightness.dark,
    background: Color(0xFF170D14),
    surface: Color(0xFF261621),
    onBackground: Color(0xFFFFF5F7),
    onSurface: Color(0xFFFCECEF),
    secondaryText: Color(0xFFE2B8C6),
    accent: Color(0xFFFF9B73),
    onAccent: Color(0xFF1A0B0E),
    border: Color(0xFF4F2E43),
  );

  static const StudioPalette paperLight = StudioPalette(
    id: StudioPaletteId.paperLight,
    name: 'Paper Light',
    brightness: Brightness.light,
    background: Color(0xFFFAF9F6),
    surface: Color(0xFFFFFFFF),
    onBackground: Color(0xFF16181D),
    onSurface: Color(0xFF1A1D24),
    secondaryText: Color(0xFF4A5160),
    accent: Color(0xFF2B4ACB),
    onAccent: Color(0xFFFFFFFF),
    border: Color(0xFFD6DBE6),
  );

  static const StudioPalette highContrastAccessible = StudioPalette(
    id: StudioPaletteId.highContrastAccessible,
    name: 'High-Contrast Accessible',
    brightness: Brightness.dark,
    background: Color(0xFF000000),
    surface: Color(0xFF121212),
    onBackground: Color(0xFFFFFFFF),
    onSurface: Color(0xFFFFFFFF),
    secondaryText: Color(0xFFE0E0E0),
    accent: Color(0xFFFFE047),
    onAccent: Color(0xFF000000),
    border: Color(0xFFFFFFFF),
  );

  /// All 6 curated studio palettes in canonical order.
  static const List<StudioPalette> all = <StudioPalette>[
    obsidianPro,
    midnightIndigo,
    emeraldStudio,
    sunsetCreator,
    paperLight,
    highContrastAccessible,
  ];

  /// Looks up a palette by [id].
  static StudioPalette byId(StudioPaletteId id) {
    return all.firstWhere((StudioPalette p) => p.id == id);
  }
}
