// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';

/// Captions-style per-word visual and audio override specification.
class WordStyleOverride {
  const WordStyleOverride({
    this.highlightHex,
    this.emphasisScale = 1.0,
    this.lineBreakBefore = false,
    this.emojiOverride,
    this.sfxOverride,
  });

  static const double minScale = 0.8;
  static const double maxScale = 1.6;

  final String? highlightHex;
  final double emphasisScale;
  final bool lineBreakBefore;
  final String? emojiOverride;
  final String? sfxOverride;

  double get clampedScale => emphasisScale.clamp(minScale, maxScale);
  Color? get highlightColor => parseHexColor(highlightHex);

  bool get hasOverrides =>
      highlightHex != null ||
      (clampedScale - 1.0).abs() > 0.001 ||
      lineBreakBefore ||
      emojiOverride != null ||
      sfxOverride != null;

  static Color? parseHexColor(String? hex) {
    if (hex == null) return null;
    final String cleaned = hex.trim().replaceFirst('#', '');
    if (cleaned.length != 6 && cleaned.length != 8) return null;
    final String full = cleaned.length == 6 ? 'FF$cleaned' : cleaned;
    final int? value = int.tryParse(full, radix: 16);
    return value == null ? null : Color(value);
  }

  WordStyleOverride copyWith({
    String? highlightHex,
    bool clearHighlight = false,
    double? emphasisScale,
    bool? lineBreakBefore,
    String? emojiOverride,
    bool clearEmoji = false,
    String? sfxOverride,
    bool clearSfx = false,
  }) {
    return WordStyleOverride(
      highlightHex: clearHighlight ? null : (highlightHex ?? this.highlightHex),
      emphasisScale: (emphasisScale ?? this.emphasisScale).clamp(minScale, maxScale),
      lineBreakBefore: lineBreakBefore ?? this.lineBreakBefore,
      emojiOverride: clearEmoji ? null : (emojiOverride ?? this.emojiOverride),
      sfxOverride: clearSfx ? null : (sfxOverride ?? this.sfxOverride),
    );
  }

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is WordStyleOverride &&
          other.highlightHex == highlightHex &&
          (other.clampedScale - clampedScale).abs() < 0.0001 &&
          other.lineBreakBefore == lineBreakBefore &&
          other.emojiOverride == emojiOverride &&
          other.sfxOverride == sfxOverride;

  @override
  int get hashCode => Object.hash(
        highlightHex,
        (clampedScale * 1000).round(),
        lineBreakBefore,
        emojiOverride,
        sfxOverride,
      );
}

/// Compact pill chip used inside word popover sections.
class PopoverChip extends StatelessWidget {
  const PopoverChip({
    super.key,
    required this.icon,
    this.label,
    required this.onTap,
    this.active = false,
    this.accent = StudioTokens.accentCyan,
  });

  final IconData icon;
  final String? label;
  final VoidCallback onTap;
  final bool active;
  final Color accent;

  @override
  Widget build(BuildContext context) {
    final Color fg = active ? accent : StudioTokens.textPrimary;
    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: label == null ? 6 : 8, vertical: 4),
          decoration: BoxDecoration(
            color: active
                ? accent.withValues(alpha: 0.16)
                : Colors.white.withValues(alpha: 0.06),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(
              color: active ? accent.withValues(alpha: 0.55) : StudioTokens.borderGlass,
              width: 0.85,
            ),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Icon(icon, size: 12.5, color: fg),
              if (label != null) ...<Widget>[
                const SizedBox(width: 4),
                Flexible(
                  child: Text(
                    label!,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: fg, fontSize: 10.5, fontWeight: FontWeight.w600),
                  ),
                ),
              ],
            ],
          ),
        ),
      ),
    );
  }
}
