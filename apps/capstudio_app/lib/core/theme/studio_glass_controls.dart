// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'studio_glass.dart';
import 'studio_glass_theme.dart';
import 'studio_palettes.dart';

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
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color trackBg = g.reduceTransparency
        ? g.elevatedSurface
        : (g.isLight ? Colors.black.withValues(alpha: 0.05) : Colors.white.withValues(alpha: 0.05));
    final Color pillBg = g.reduceTransparency
        ? g.windowSurface
        : (g.isLight ? Colors.black.withValues(alpha: 0.10) : Colors.white.withValues(alpha: 0.14));
    final Color activeIconColor = g.isLight
        ? Color.lerp(g.accent, const Color(0xFF0F172A), 0.35)!
        : g.accent;
    return Container(
      padding: const EdgeInsets.all(2.5),
      decoration: BoxDecoration(
        color: trackBg,
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: g.borderGlass, width: g.reduceTransparency ? 1.1 : 0.8),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
        mainAxisSize: MainAxisSize.min,
        children: items.map((StudioSegmentItem<T> item) {
          final bool active = item.value == selected;
          return Semantics(
            button: true,
            selected: active,
            label: item.label,
            child: Material(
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
                    color: active ? pillBg : Colors.transparent,
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(
                      color: active ? g.borderSpecular : Colors.transparent,
                      width: g.reduceTransparency ? 1.0 : 0.8,
                    ),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: <Widget>[
                      if (item.icon != null) ...<Widget>[
                        Icon(
                          item.icon,
                          size: compact ? 11.5 : 13,
                          color: active ? activeIconColor : g.textMuted,
                        ),
                        const SizedBox(width: 4),
                      ],
                      Flexible(
                        child: Text(
                          item.label,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                          color: active ? g.textPrimary : g.textMuted,
                          fontSize: compact ? 10 : 11,
                          fontWeight: active ? FontWeight.w600 : FontWeight.w500,
                        ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          );
        }).toList(growable: false),
      ),
      ),
    );
  }
}

/// Tactile frosted glass icon/label pill button for NLE toolbars & transport.

/// Darkens [accent] against a light [surface] until WCAG-AA (>= 4.5:1) is met.
Color ensureLightContrast(Color accent, Color surface) {
  const Color darkInk = Color(0xFF0F172A);
  Color candidate = Color.lerp(accent, darkInk, 0.45)!;
  for (double t = 0.55; t <= 1.0; t += 0.15) {
    if (contrastRatio(candidate, surface) >= 4.5) {
      return candidate;
    }
    candidate = Color.lerp(accent, darkInk, t.clamp(0.0, 1.0))!;
  }
  return darkInk;
}

/// Returns [accent] unchanged on dark themes, or a WCAG-AA (>= 4.5:1) ink on light themes.
Color adaptiveAccentInk(BuildContext context, [Color accent = StudioTokens.accentCyan]) {
  final StudioGlassTheme g = StudioGlassTheme.of(context);
  return g.isLight ? ensureLightContrast(accent, g.cardSurface) : accent;
}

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
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final bool canTap = enabled && onTap != null;
    final Color chipBgEstimate = Color.alphaBlend(
      accent.withValues(alpha: 0.18),
      g.cardSurface,
    );
    final Color resolvedAccent = g.isLight
        ? ensureLightContrast(accent, chipBgEstimate)
        : accent;
    final Color fg = !canTap
        ? g.textMuted.withValues(alpha: 0.45)
        : (active ? resolvedAccent : g.textPrimary);
    final Color bg = g.reduceTransparency
        ? (active ? g.elevatedSurface : g.cardSurface)
        : (active
            ? accent.withValues(alpha: g.isLight ? 0.18 : 0.16)
            : (g.isLight
                ? Colors.black.withValues(alpha: canTap ? 0.06 : 0.025)
                : Colors.white.withValues(alpha: canTap ? 0.06 : 0.025)));
    final Widget chip = Semantics(
      button: true,
      enabled: canTap,
      toggled: active,
      label: label ?? tooltip,
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          onTap: canTap ? onTap : null,
          borderRadius: BorderRadius.circular(999),
          child: Container(
            padding: EdgeInsets.symmetric(horizontal: label == null ? 7 : 9, vertical: 5),
            decoration: BoxDecoration(
              color: bg,
              borderRadius: BorderRadius.circular(999),
              border: Border.all(
                color: active
                    ? resolvedAccent.withValues(alpha: g.reduceTransparency ? 0.9 : 0.55)
                    : g.borderGlass,
                width: g.reduceTransparency ? 1.1 : 0.85,
              ),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: <Widget>[
                Icon(icon, size: 13.5, color: fg),
                if (label != null) ...<Widget>[
                  const SizedBox(width: 4),
                  Flexible(child: Text(label!, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: fg, fontSize: 10.5, fontWeight: FontWeight.w600))),
                ],
              ],
            ),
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
    return Semantics(
      button: true,
      label: label,
      child: Material(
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
                Icon(icon, size: compact ? 13 : 15, color: const Color(0xFF141414)),
                const SizedBox(width: 6),
              ],
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: const Color(0xFF141414),
                    fontWeight: FontWeight.w700,
                    fontSize: compact ? 11 : 12.5,
                    letterSpacing: 0.15,
                  ),
                ),
              ),
            ],
          ),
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
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color pillBgEstimate = Color.alphaBlend(
      accent.withValues(alpha: 0.12),
      g.cardSurface,
    );
    final Color fg = g.isLight
        ? ensureLightContrast(accent, pillBgEstimate)
        : accent;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
      decoration: BoxDecoration(
        color: g.reduceTransparency ? g.elevatedSurface : accent.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(
          color: fg.withValues(alpha: g.reduceTransparency ? 0.85 : 0.34),
          width: g.reduceTransparency ? 1.1 : 0.85,
        ),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          if (icon != null) ...<Widget>[
            Icon(icon, size: 11, color: fg),
            const SizedBox(width: 4),
          ],
          Flexible(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: fg,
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
