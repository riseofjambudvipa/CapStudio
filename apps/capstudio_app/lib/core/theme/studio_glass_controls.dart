// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'studio_glass.dart';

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
