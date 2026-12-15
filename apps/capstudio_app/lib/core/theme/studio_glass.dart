// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Obsidian Glass Design System Tokens & Primitives
// Module:      apps/capstudio_app/lib/core/theme/studio_glass.dart
// Purpose:     Submagic / ZapCap / CapCut-grade Obsidian-Amber glassmorphism
//              tokens, glass panels, glowing gradient CTAs, and Pro Studio
//              top header bar with zero-overflow responsive adaptation.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded OS paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

/// Obsidian-Amber Pro Studio design tokens inspired by modern AI video studios.
class StudioTokens {
  const StudioTokens._();

  static const Color bgCanvas = Color(0xFF09090B);
  static const Color bgStage = Color(0xFF040406);
  static const Color cardBg = Color(0xFF141418);
  static const Color cardElevated = Color(0xFF1E1E24);
  static const Color borderGlass = Color(0x26FFFFFF);
  static const Color borderAccent = Color(0x55F97316);
  static const Color divider = Color(0x1AFFFFFF);

  static const Color textPrimary = Color(0xFFFAFAFA);
  static const Color textSecondary = Color(0xFFD4D4D8);
  static const Color textMuted = Color(0xFF9CA3AF);

  static const Color accentOrange = Color(0xFFF97316);
  static const Color accentAmber = Color(0xFFF59E0B);
  static const Color accentCyan = Color(0xFF06B6D4);
  static const Color accentPink = Color(0xFFEC4899);
  static const Color accentPurple = Color(0xFF8B5CF6);
  static const Color accentEmerald = Color(0xFF22C55E);

  static const LinearGradient primaryGradient = LinearGradient(
    colors: <Color>[accentOrange, Color(0xFFEA580C), accentPink],
    begin: Alignment.centerLeft,
    end: Alignment.centerRight,
  );

  static const LinearGradient heroGradient = LinearGradient(
    colors: <Color>[Color(0xFF1E120B), Color(0xFF15121E), Color(0xFF0C151A)],
    begin: Alignment.topLeft,
    end: Alignment.bottomRight,
  );

  static BoxDecoration glassBox({
    double radius = 14,
    Color? color,
    Color? borderColor,
    bool glow = false,
  }) {
    return BoxDecoration(
      color: color ?? cardBg,
      borderRadius: BorderRadius.circular(radius),
      border: Border.all(color: borderColor ?? borderGlass, width: 1),
      boxShadow: glow
          ? const <BoxShadow>[
              BoxShadow(
                color: Color(0x28F97316),
                blurRadius: 20,
                offset: Offset(0, 6),
              ),
            ]
          : null,
    );
  }
}

/// Reusable glassmorphic card container for studio panels and inspectors.
class StudioGlassPanel extends StatelessWidget {
  /// Creates a glassmorphic studio panel.
  const StudioGlassPanel({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(12),
    this.radius = 14,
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
      padding: padding,
      decoration: StudioTokens.glassBox(
        radius: radius,
        color: color,
        borderColor: borderColor,
        glow: glow,
      ),
      child: child,
    );
  }
}

/// Glowing gradient action button (e.g. Export Video, New Project).
class StudioGradientButton extends StatelessWidget {
  /// Creates a glowing gradient studio button.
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
        borderRadius: BorderRadius.circular(10),
        child: Ink(
          padding: EdgeInsets.symmetric(
            horizontal: compact ? 10 : 16,
            vertical: compact ? 6 : 9,
          ),
          decoration: BoxDecoration(
            gradient: StudioTokens.primaryGradient,
            borderRadius: BorderRadius.circular(10),
            boxShadow: const <BoxShadow>[
              BoxShadow(
                color: Color(0x44F97316),
                blurRadius: 12,
                offset: Offset(0, 3),
              ),
            ],
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              if (icon != null) ...<Widget>[
                Icon(icon, size: compact ? 14 : 16, color: Colors.white),
                const SizedBox(width: 6),
              ],
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: Colors.white,
                    fontWeight: FontWeight.w700,
                    fontSize: compact ? 11 : 13,
                    letterSpacing: 0.2,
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

/// Small colored status pill badge for resolution, FPS, or engine state.
class StudioBadgePill extends StatelessWidget {
  /// Creates a studio badge pill.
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
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: accent.withValues(alpha: 0.14),
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: accent.withValues(alpha: 0.4)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          if (icon != null) ...<Widget>[
            Icon(icon, size: 12, color: accent),
            const SizedBox(width: 4),
          ],
          Flexible(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: accent,
                fontSize: 11,
                fontWeight: FontWeight.w600,
              ),
            ),
          ),
        ],
      ),
    );
  }
}
