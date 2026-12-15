// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Apple / macOS Liquid Glass Design System Tokens & Primitives
// Module:      apps/capstudio_app/lib/core/theme/studio_glass.dart
// Purpose:     Frosted BackdropFilter layers, 1px top/left specular refraction
//              borders, elevated pill segmented controls, and glass buttons.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded OS paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:ui' show ImageFilter;

import 'package:material_ui/material_ui.dart';

/// Refined Apple macOS Liquid Glass tokens aligned with the CapStudio brand.
class StudioTokens {
  const StudioTokens._();

  static const Color bgCanvas = Color(0xFF07090F);
  static const Color bgWindow = Color(0xCC111520);
  static const Color bgStage = Color(0xDD080B12);
  static const Color cardBg = Color(0xB8151A26);
  static const Color cardElevated = Color(0xCC1C2232);

  static const Color borderGlass = Color(0x1FFFFFFF);
  static const Color borderSpecular = Color(0x3DFFFFFF);
  static const Color borderAccent = Color(0x7A6366F1);
  static const Color divider = Color(0x16FFFFFF);

  static const Color textPrimary = Color(0xFFF8FAFC);
  static const Color textSecondary = Color(0xFFB9C4D6);
  static const Color textMuted = Color(0xFF7B879B);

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
    colors: <Color>[Color(0x1FFFFFFF), Color(0x08FFFFFF), Color(0x00FFFFFF), Color(0x0622D3EE)],
    stops: <double>[0.0, 0.28, 0.72, 1.0],
    begin: Alignment.topLeft,
    end: Alignment.bottomRight,
  );

  static const LinearGradient stageBackdrop = LinearGradient(
    colors: <Color>[Color(0xFF161C2E), Color(0xFF0E1322), Color(0xFF080B14)],
    begin: Alignment.topCenter,
    end: Alignment.bottomCenter,
  );

  static BoxDecoration glassBox({
    double radius = 18,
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
          color: glow ? const Color(0x336366F1) : Colors.black.withValues(alpha: 0.36),
          blurRadius: glow ? 28 : 18,
          offset: const Offset(0, 8),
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
        border: Border.all(color: StudioTokens.borderSpecular, width: 0.9),
        boxShadow: const <BoxShadow>[
          BoxShadow(color: Color(0x4022D3EE), blurRadius: 12, offset: Offset(0, 2)),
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
              child: Icon(Icons.graphic_eq_rounded, size: size * 0.62, color: Colors.white),
            );
          },
        ),
      ),
    );
  }
}

/// True macOS Liquid Glass surface with frosted BackdropFilter blur,
/// diagonal catchlight sheen, and a 1px top/left light-refraction border.
class StudioGlassPanel extends StatelessWidget {
  const StudioGlassPanel({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(14),
    this.radius = 18,
    this.color,
    this.borderColor,
    this.glow = false,
    this.blurSigma = 18.0,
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
    final BorderRadius br = BorderRadius.circular(radius);
    final Widget surface = Container(
      padding: padding,
      decoration: BoxDecoration(
        color: color ?? StudioTokens.cardBg,
        gradient: StudioTokens.liquidSheen,
        borderRadius: br,
      ),
      child: child,
    );
    final Widget glassBody = blurSigma > 0
        ? BackdropFilter(
            filter: ImageFilter.blur(sigmaX: blurSigma, sigmaY: blurSigma),
            child: surface,
          )
        : surface;

    return Container(
      decoration: BoxDecoration(
        borderRadius: br,
        boxShadow: <BoxShadow>[
          BoxShadow(
            color: glow ? const Color(0x306366F1) : Colors.black.withValues(alpha: 0.34),
            blurRadius: glow ? 28 : 18,
            offset: const Offset(0, 8),
          ),
        ],
      ),
      child: ClipRRect(
        borderRadius: br,
        child: CustomPaint(
          foregroundPainter: specularBorder
              ? _SpecularRefractionBorderPainter(
                  radius: radius,
                  accentTint: borderColor,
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
        ? const Color(0x70A5B4FC)
        : (accentTint ?? const Color(0x52FFFFFF));
    final Color mid = glow ? const Color(0x3022D3EE) : const Color(0x1CFFFFFF);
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

/// Option descriptor for [StudioSegmentedControl].
class StudioSegmentItem<T> {
  const StudioSegmentItem({required this.value, required this.label, this.icon});

  final T value;
  final String label;
  final IconData? icon;
}

/// Elevated macOS-style Liquid Glass pill segmented control.
class StudioSegmentedControl<T> extends StatelessWidget {
  const StudioSegmentedControl({
    super.key,
    required this.items,
    required this.selected,
    required this.onChanged,
    this.compact = false,
  });

  final List<StudioSegmentItem<T>> items;
  final T selected;
  final ValueChanged<T> onChanged;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(2.5),
      decoration: BoxDecoration(
        color: Colors.white.withValues(alpha: 0.05),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: StudioTokens.borderGlass, width: 0.8),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: items.map((StudioSegmentItem<T> item) {
          final bool active = item.value == selected;
          return Material(
            color: Colors.transparent,
            child: InkWell(
              onTap: () => onChanged(item.value),
              borderRadius: BorderRadius.circular(999),
              child: AnimatedContainer(
                duration: const Duration(milliseconds: 160),
                curve: Curves.easeOutCubic,
                padding: EdgeInsets.symmetric(
                  horizontal: compact ? 8 : 11,
                  vertical: compact ? 3.5 : 5,
                ),
                decoration: BoxDecoration(
                  color: active ? Colors.white.withValues(alpha: 0.14) : Colors.transparent,
                  borderRadius: BorderRadius.circular(999),
                  border: Border.all(
                    color: active ? StudioTokens.borderSpecular : Colors.transparent,
                    width: 0.8,
                  ),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    if (item.icon != null) ...<Widget>[
                      Icon(
                        item.icon,
                        size: compact ? 11.5 : 13,
                        color: active ? StudioTokens.accentCyan : StudioTokens.textMuted,
                      ),
                      const SizedBox(width: 4),
                    ],
                    Text(
                      item.label,
                      style: TextStyle(
                        color: active ? StudioTokens.textPrimary : StudioTokens.textMuted,
                        fontSize: compact ? 10 : 11,
                        fontWeight: active ? FontWeight.w600 : FontWeight.w500,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          );
        }).toList(growable: false),
      ),
    );
  }
}

/// Tactile frosted glass icon/label pill button for NLE toolbars & transport.
class StudioGlassActionChip extends StatelessWidget {
  const StudioGlassActionChip({
    super.key,
    required this.icon,
    this.label,
    required this.onTap,
    this.active = false,
    this.enabled = true,
    this.accent = StudioTokens.accentCyan,
    this.tooltip,
  });

  final IconData icon;
  final String? label;
  final VoidCallback? onTap;
  final bool active;
  final bool enabled;
  final Color accent;
  final String? tooltip;

  @override
  Widget build(BuildContext context) {
    final bool canTap = enabled && onTap != null;
    final Color fg = !canTap
        ? StudioTokens.textMuted.withValues(alpha: 0.45)
        : (active ? accent : StudioTokens.textPrimary);
    final Widget chip = Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: canTap ? onTap : null,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: label == null ? 7 : 9, vertical: 5),
          decoration: BoxDecoration(
            color: active
                ? accent.withValues(alpha: 0.16)
                : Colors.white.withValues(alpha: canTap ? 0.06 : 0.025),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(
              color: active ? accent.withValues(alpha: 0.55) : StudioTokens.borderGlass,
              width: 0.85,
            ),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Icon(icon, size: 13.5, color: fg),
              if (label != null) ...<Widget>[
                const SizedBox(width: 4),
                Text(label!, style: TextStyle(color: fg, fontSize: 10.5, fontWeight: FontWeight.w600)),
              ],
            ],
          ),
        ),
      ),
    );
    return tooltip != null ? Tooltip(message: tooltip!, child: chip) : chip;
  }
}

/// Refined Indigo-Cyan primary pill button matching the CapStudio logo.
class StudioGradientButton extends StatelessWidget {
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
          padding: EdgeInsets.symmetric(horizontal: compact ? 10 : 16, vertical: compact ? 6 : 9),
          decoration: BoxDecoration(
            gradient: StudioTokens.primaryGradient,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: Colors.white.withValues(alpha: 0.28), width: 0.9),
            boxShadow: const <BoxShadow>[
              BoxShadow(color: Color(0x446366F1), blurRadius: 16, offset: Offset(0, 4)),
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
        color: accent.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: accent.withValues(alpha: 0.34), width: 0.85),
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
