// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Apple / macOS Liquid Glass Design System Tokens & Primitives
// Module:      apps/capstudio_app/lib/core/theme/studio_glass.dart
// Purpose:     Minimalist macOS-grade curved liquid glass surfaces, hairline
//              specular borders, official CapStudio indigo-cyan brand mark,
//              and adaptive frosted studio controls.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded OS paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

/// Refined macOS Liquid Glass tokens aligned with the official CapStudio logo.
class StudioTokens {
  const StudioTokens._();

  static const Color bgCanvas = Color(0xFF0A0B0F);
  static const Color bgWindow = Color(0xFF11131A);
  static const Color bgStage = Color(0xFF07080C);
  static const Color cardBg = Color(0xFF141720);
  static const Color cardElevated = Color(0xFF1B1F2B);

  static const Color borderGlass = Color(0x18FFFFFF);
  static const Color borderSpecular = Color(0x2EFFFFFF);
  static const Color borderAccent = Color(0x666366F1);
  static const Color divider = Color(0x14FFFFFF);

  static const Color textPrimary = Color(0xFFF5F7FA);
  static const Color textSecondary = Color(0xFFB8C0CC);
  static const Color textMuted = Color(0xFF7D8696);

  // Official CapStudio Brand Palette (Indigo -> Electric Cyan)
  static const Color accentIndigo = Color(0xFF6366F1);
  static const Color accentBlue = Color(0xFF3B82F6);
  static const Color accentCyan = Color(0xFF22D3EE);
  static const Color accentViolet = Color(0xFF818CF8);
  static const Color accentMint = Color(0xFF34D399);
  static const Color accentAmber = Color(0xFFFBBF24);
  static const Color accentRose = Color(0xFFF472B6);

  static const LinearGradient primaryGradient = LinearGradient(
    colors: <Color>[accentIndigo, Color(0xFF4F46E5), Color(0xFF06B6D4)],
    begin: Alignment.topLeft,
    end: Alignment.bottomRight,
  );

  static const LinearGradient liquidSheen = LinearGradient(
    colors: <Color>[
      Color(0x14FFFFFF),
      Color(0x05FFFFFF),
      Color(0x00FFFFFF),
    ],
    begin: Alignment.topLeft,
    end: Alignment.bottomRight,
  );

  static const LinearGradient stageBackdrop = LinearGradient(
    colors: <Color>[
      Color(0xFF171B2A),
      Color(0xFF0F1320),
      Color(0xFF0B0E17),
    ],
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
          color: glow
              ? const Color(0x286366F1)
              : Colors.black.withValues(alpha: 0.32),
          blurRadius: glow ? 24 : 16,
          offset: const Offset(0, 6),
        ),
      ],
    );
  }
}

/// Official CapStudio squircle logo mark backed by `assets/logo/capstudio_logo.png`.
class CapStudioBrandMark extends StatelessWidget {
  /// Creates the official CapStudio brand mark.
  const CapStudioBrandMark({
    super.key,
    this.size = 28,
    this.radius = 8,
  });

  final double size;
  final double radius;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(radius),
        border: Border.all(color: StudioTokens.borderSpecular, width: 0.8),
        boxShadow: const <BoxShadow>[
          BoxShadow(
            color: Color(0x3822D3EE),
            blurRadius: 10,
            offset: Offset(0, 2),
          ),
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
              decoration: const BoxDecoration(
                gradient: StudioTokens.primaryGradient,
              ),
              child: Icon(
                Icons.graphic_eq_rounded,
                size: size * 0.62,
                color: Colors.white,
              ),
            );
          },
        ),
      ),
    );
  }
}

/// Curved macOS liquid-glass window surface with specular top sheen.
class StudioGlassPanel extends StatelessWidget {
  /// Creates a curved frosted liquid-glass studio panel.
  const StudioGlassPanel({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(14),
    this.radius = 16,
    this.color,
    this.borderColor,
    this.glow = false,
  });

  final Widget child;
  final EdgeInsetsGeometry padding;
  final double radius;
  final Color? color;
  final Color? borderColor;
  final bool glow;

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: StudioTokens.glassBox(
        radius: radius,
        color: color,
        borderColor: borderColor,
        glow: glow,
      ),
      child: Container(
        padding: padding,
        decoration: BoxDecoration(
          gradient: StudioTokens.liquidSheen,
          borderRadius: BorderRadius.circular(radius),
        ),
        child: child,
      ),
    );
  }
}

/// Refined Indigo-Cyan primary pill button matching the CapStudio logo.
class StudioGradientButton extends StatelessWidget {
  /// Creates a primary pill CTA button.
  const StudioGradientButton({
    super.key,
    required this.label,
    required this.onPressed,
    this.icon,
    this.compact = false,
  });

  final String label;
  final VoidCallback onPressed;
  final IconData? icon;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onPressed,
        borderRadius: BorderRadius.circular(999),
        child: Ink(
          padding: EdgeInsets.symmetric(
            horizontal: compact ? 10 : 16,
            vertical: compact ? 6 : 9,
          ),
          decoration: BoxDecoration(
            gradient: StudioTokens.primaryGradient,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(
              color: Colors.white.withValues(alpha: 0.22),
              width: 0.8,
            ),
            boxShadow: const <BoxShadow>[
              BoxShadow(
                color: Color(0x3D6366F1),
                blurRadius: 14,
                offset: Offset(0, 4),
              ),
            ],
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              if (icon != null) ...<Widget>[
                Icon(icon, size: compact ? 13 : 15, color: Colors.white),
                const SizedBox(width: 6),
              ],
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: Colors.white,
                    fontWeight: FontWeight.w600,
                    fontSize: compact ? 11 : 12.5,
                    letterSpacing: 0.15,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// Minimal translucent glass pill badge for metadata and status tags.
class StudioBadgePill extends StatelessWidget {
  /// Creates a minimal glass pill badge.
  const StudioBadgePill({
    super.key,
    required this.label,
    this.accent = StudioTokens.accentCyan,
    this.icon,
  });

  final String label;
  final Color accent;
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
      decoration: BoxDecoration(
        color: accent.withValues(alpha: 0.11),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: accent.withValues(alpha: 0.3), width: 0.8),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          if (icon != null) ...<Widget>[
            Icon(icon, size: 11, color: accent),
            const SizedBox(width: 4),
          ],
          Flexible(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: accent,
                fontSize: 10.5,
                fontWeight: FontWeight.w600,
                letterSpacing: 0.1,
              ),
            ),
          ),
        ],
      ),
    );
  }
}
