// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Obsidian Amber & Liquid Glass Design System Tokens & Primitives
// Module:      apps/capstudio_app/lib/core/theme/studio_glass.dart
// Purpose:     Warm Obsidian Amber studio surfaces, frosted BackdropFilter
//              layers, 1px specular refraction borders, and glass primitives.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded OS paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:ui' show ImageFilter;

import 'package:material_ui/material_ui.dart';

import 'studio_glass_theme.dart';

export 'studio_glass_controls.dart';

/// Refined Obsidian Amber + Liquid Glass studio tokens aligned with CapStudio.
class StudioTokens {
  const StudioTokens._();

  static const Color bgCanvas = Color(0xFF0D0D0F);
  static const Color bgWindow = Color(0xE6141417);
  static const Color bgStage = Color(0xEE0B0B0D);
  static const Color cardBg = Color(0xD918181C);
  static const Color cardElevated = Color(0xE6202026);

  static const Color borderGlass = Color(0x1EFFFFFF);
  static const Color borderSpecular = Color(0x38FFFFFF);
  static const Color borderAccent = Color(0x99F97316);
  static const Color divider = Color(0x18FFFFFF);

  static const Color textPrimary = Color(0xFFFAFAFC);
  static const Color textSecondary = Color(0xFFD4D4D8);
  static const Color textMuted = Color(0xFF9A9AA6);

  static const Color accentIndigo = Color(0xFFF97316);
  static const Color accentBlue = Color(0xFF60A5FA);
  static const Color accentCyan = Color(0xFFFB923C);
  static const Color accentViolet = Color(0xFFA78BFA);
  static const Color accentMint = Color(0xFF34D399);
  static const Color accentAmber = Color(0xFFF97316);
  static const Color accentRose = Color(0xFFF472B6);

  static const LinearGradient primaryGradient = LinearGradient(
    colors: <Color>[Color(0xFFF97316), Color(0xFFEA580C), Color(0xFFFB923C)],
    begin: Alignment.topLeft,
    end: Alignment.bottomRight,
  );

  static const LinearGradient liquidSheen = LinearGradient(
    colors: <Color>[Color(0x14FFFFFF), Color(0x05FFFFFF), Color(0x00FFFFFF), Color(0x08F97316)],
    stops: <double>[0.0, 0.28, 0.72, 1.0],
    begin: Alignment.topLeft,
    end: Alignment.bottomRight,
  );

  static const LinearGradient stageBackdrop = LinearGradient(
    colors: <Color>[Color(0xFF161519), Color(0xFF101013), Color(0xFF09090B)],
    begin: Alignment.topCenter,
    end: Alignment.bottomCenter,
  );

  static BoxDecoration glassBox({
    double radius = 16,
    Color? color,
    Color? borderColor,
    bool glow = false,
  }) {
    return BoxDecoration(
      color: color ?? cardBg,
      borderRadius: BorderRadius.circular(radius),
      border: Border.all(color: borderColor ?? borderGlass, width: 0.9),
      boxShadow: <BoxShadow>[
        BoxShadow(
          color: glow ? const Color(0x36F97316) : Colors.black.withValues(alpha: 0.42),
          blurRadius: glow ? 26 : 16,
          offset: const Offset(0, 6),
        ),
      ],
    );
  }
}

/// Official CapStudio squircle logo mark backed by `assets/logo/capstudio_logo.png`.
class CapStudioBrandMark extends StatelessWidget {
  const CapStudioBrandMark({super.key, this.size = 28, this.radius = 8});

  final double size;
  final double radius;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(radius),
        border: Border.all(color: StudioTokens.borderAccent, width: 0.9),
        boxShadow: const <BoxShadow>[
          BoxShadow(color: Color(0x44F97316), blurRadius: 12, offset: Offset(0, 2)),
        ],
      ),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(radius - 0.5),
        child: Image.asset(
          'assets/logo/capstudio_logo.png',
          width: size,
          height: size,
          fit: BoxFit.cover,
          errorBuilder: (BuildContext _, Object _, StackTrace? _) {
            return Container(
              decoration: const BoxDecoration(gradient: StudioTokens.primaryGradient),
              child: Icon(Icons.movie_filter_rounded, size: size * 0.62, color: Colors.white),
            );
          },
        ),
      ),
    );
  }
}

/// True studio glass surface with frosted BackdropFilter blur,
/// diagonal catchlight sheen, and a 1px top/left light-refraction border.
class StudioGlassPanel extends StatelessWidget {
  const StudioGlassPanel({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(14),
    this.radius = 16,
    this.color,
    this.borderColor,
    this.glow = false,
    this.blurSigma = 16.0,
    this.specularBorder = true,
  });

  final Widget child;
  final EdgeInsetsGeometry padding;
  final double radius;
  final Color? color;
  final Color? borderColor;
  final bool glow;
  final double blurSigma;
  final bool specularBorder;

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final bool opaque = g.reduceTransparency;
    final double effectiveBlur = opaque ? 0.0 : blurSigma;
    final BorderRadius br = BorderRadius.circular(radius);
    final Color surfaceColor = opaque
        ? (color != null ? color!.withValues(alpha: 1.0) : g.cardSurface)
        : (color ?? g.cardSurface);
    final Widget surface = Container(
      padding: padding,
      decoration: BoxDecoration(
        color: surfaceColor,
        gradient: opaque ? null : (color != null ? StudioTokens.liquidSheen : g.liquidSheen),
        borderRadius: br,
        border: opaque ? Border.all(color: borderColor ?? g.borderGlass, width: 1.2) : null,
      ),
      child: child,
    );
    final Widget glassBody = effectiveBlur > 0
        ? BackdropFilter(
            filter: ImageFilter.blur(sigmaX: effectiveBlur, sigmaY: effectiveBlur),
            child: surface,
          )
        : surface;

    return Container(
      decoration: BoxDecoration(
        borderRadius: br,
        boxShadow: opaque
            ? const <BoxShadow>[]
            : <BoxShadow>[
                BoxShadow(
                  color: glow ? g.accent.withValues(alpha: 0.22) : g.shadowColor,
                  blurRadius: glow ? 26 : 16,
                  offset: const Offset(0, 6),
                ),
              ],
      ),
      child: ClipRRect(
        borderRadius: br,
        child: CustomPaint(
          foregroundPainter: (specularBorder && !opaque)
              ? _SpecularRefractionBorderPainter(
                  radius: radius,
                  accentTint: borderColor ?? g.borderSpecular,
                  glow: glow,
                )
              : null,
          child: glassBody,
        ),
      ),
    );
  }
}

class _SpecularRefractionBorderPainter extends CustomPainter {
  const _SpecularRefractionBorderPainter({
    required this.radius,
    required this.accentTint,
    required this.glow,
  });

  final double radius;
  final Color? accentTint;
  final bool glow;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    final Rect rect = Offset.zero & size;
    final RRect rrect = RRect.fromRectAndRadius(rect.deflate(0.5), Radius.circular(radius));
    final Color topLeft = glow
        ? const Color(0x88FB923C)
        : (accentTint ?? const Color(0x38FFFFFF));
    final Color mid = glow ? const Color(0x3CF97316) : const Color(0x16FFFFFF);
    final Paint paint = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.0
      ..shader = LinearGradient(
        begin: Alignment.topLeft,
        end: Alignment.bottomRight,
        colors: <Color>[topLeft, mid, const Color(0x0AFFFFFF)],
        stops: const <double>[0.0, 0.42, 1.0],
      ).createShader(rect);
    canvas.drawRRect(rrect, paint);
  }

  @override
  bool shouldRepaint(covariant _SpecularRefractionBorderPainter old) =>
      old.radius != radius || old.accentTint != accentTint || old.glow != glow;
}
