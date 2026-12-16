// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../editor_studio_controller.dart';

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

/// Instant tap-to-style Liquid Glass popover card (120x240–4K zero-overflow).
class WordPopoverCard extends StatefulWidget {
  const WordPopoverCard({
    super.key,
    required this.word,
    this.initialOverride = const WordStyleOverride(),
    required this.onChanged,
    this.onReset,
    this.onClose,
  });

  final CaptionWord word;
  final WordStyleOverride initialOverride;
  final ValueChanged<WordStyleOverride> onChanged;
  final VoidCallback? onReset;
  final VoidCallback? onClose;

  static const List<String> highlightSwatches = <String>[
    '#22D3EE', '#FBBF24', '#F472B6', '#34D399', '#6366F1', '#FFFFFF',
  ];

  static const List<String> emojiPresets = <String>['🔥', '🚀', '⚡', '✨', '💡', '🎯'];

  static const List<String> sfxPresets = <String>[
    'Impact Boom', 'Soft Pop', 'Whoosh Soft', 'Spark Chime', 'Pop Crisp',
  ];

  static Future<void> showSheet(
    BuildContext context, {
    required CaptionWord word,
    WordStyleOverride initialOverride = const WordStyleOverride(),
    required ValueChanged<WordStyleOverride> onChanged,
  }) {
    return showModalBottomSheet<void>(
      context: context,
      backgroundColor: Colors.transparent,
      isScrollControlled: true,
      builder: (BuildContext sheetContext) => SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(10),
          child: WordPopoverCard(
            word: word,
            initialOverride: initialOverride,
            onChanged: onChanged,
            onClose: () => Navigator.of(sheetContext).pop(),
          ),
        ),
      ),
    );
  }

  @override
  State<WordPopoverCard> createState() => _WordPopoverCardState();
}

class _WordPopoverCardState extends State<WordPopoverCard> {
  late WordStyleOverride _current = widget.initialOverride;

  void _emit(WordStyleOverride next) {
    setState(() => _current = next);
    widget.onChanged(next);
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 220 || constraints.maxHeight < 260;
        final double maxW = constraints.maxWidth.isFinite
            ? constraints.maxWidth.clamp(100.0, 440.0)
            : 380.0;

        return ConstrainedBox(
          constraints: BoxConstraints(maxWidth: maxW),
          child: StudioGlassPanel(
            padding: EdgeInsets.all(isMicro ? 6 : 12),
            radius: isMicro ? 10 : 16,
            blurSigma: isMicro ? 0 : 16,
            glow: _current.hasOverrides,
            child: SingleChildScrollView(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildHeader(isMicro),
                  SizedBox(height: isMicro ? 6 : 10),
                  _buildHighlightSection(isMicro),
                  SizedBox(height: isMicro ? 6 : 10),
                  _buildScaleSection(isMicro),
                  SizedBox(height: isMicro ? 4 : 8),
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    children: <Widget>[
                      _PopoverChip(
                        key: const ValueKey<String>('word_linebreak_toggle'),
                        icon: Icons.keyboard_return_rounded,
                        label: isMicro ? 'Break' : 'Line Break Before',
                        active: _current.lineBreakBefore,
                        accent: StudioTokens.accentViolet,
                        onTap: () => _emit(
                          _current.copyWith(lineBreakBefore: !_current.lineBreakBefore),
                        ),
                      ),
                    ],
                  ),
                  SizedBox(height: isMicro ? 6 : 10),
                  _buildEmojiSection(isMicro),
                  SizedBox(height: isMicro ? 6 : 10),
                  _buildSfxSection(isMicro),
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildHeader(bool isMicro) {
    final Color previewColor = _current.highlightColor ?? StudioTokens.textPrimary;
    return Wrap(
      spacing: 6,
      runSpacing: 4,
      alignment: WrapAlignment.spaceBetween,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Wrap(
          spacing: 6,
          runSpacing: 4,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            Text(
              widget.word.text,
              style: TextStyle(
                color: previewColor,
                fontSize: isMicro ? 12 : 15,
                fontWeight: FontWeight.w700,
              ),
            ),
            StudioBadgePill(
              label: '${widget.word.startMs}–${widget.word.endMs}ms',
              accent: StudioTokens.accentCyan,
            ),
          ],
        ),
        Wrap(
          spacing: 4,
          children: <Widget>[
            _PopoverChip(
              icon: Icons.restart_alt_rounded,
              label: isMicro ? null : 'Reset',
              onTap: () {
                _emit(const WordStyleOverride());
                widget.onReset?.call();
              },
            ),
            if (widget.onClose != null)
              _PopoverChip(
                icon: Icons.close_rounded,
                onTap: widget.onClose!,
              ),
          ],
        ),
      ],
    );
  }

  Widget _buildHighlightSection(bool isMicro) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(
          isMicro ? 'Color' : 'Highlight Color',
          style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11),
        ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            _PopoverChip(
              icon: Icons.format_color_reset_rounded,
              label: isMicro ? null : 'None',
              active: _current.highlightHex == null,
              onTap: () => _emit(_current.copyWith(clearHighlight: true)),
            ),
            for (final String hex in WordPopoverCard.highlightSwatches)
              _buildSwatch(hex, isMicro),
          ],
        ),
      ],
    );
  }

  Widget _buildSwatch(String hex, bool isMicro) {
    final Color swatchColor = WordStyleOverride.parseHexColor(hex) ?? StudioTokens.accentCyan;
    final bool selected = _current.highlightHex?.toUpperCase() == hex.toUpperCase();
    final double size = isMicro ? 18 : 24;
    return Semantics(
      label: 'Highlight $hex',
      button: true,
      selected: selected,
      child: InkWell(
        key: ValueKey<String>('swatch_$hex'),
        onTap: () => _emit(_current.copyWith(highlightHex: hex)),
        borderRadius: BorderRadius.circular(999),
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(
            color: swatchColor,
            shape: BoxShape.circle,
            border: Border.all(
              color: selected ? Colors.white : Colors.white.withValues(alpha: 0.25),
              width: selected ? 2.2 : 1.0,
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildScaleSection(bool isMicro) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(
          spacing: 6,
          alignment: WrapAlignment.spaceBetween,
          children: <Widget>[
            Text(
              isMicro ? 'Scale' : 'Emphasis Scale',
              style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11),
            ),
            Text(
              '${_current.clampedScale.toStringAsFixed(2)}x',
              style: const TextStyle(
                color: StudioTokens.accentCyan,
                fontSize: 11,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
        Slider(
          key: const ValueKey<String>('word_emphasis_slider'),
          min: WordStyleOverride.minScale,
          max: WordStyleOverride.maxScale,
          divisions: 16,
          value: _current.clampedScale,
          onChanged: (double v) => _emit(_current.copyWith(emphasisScale: v)),
        ),
      ],
    );
  }

  Widget _buildEmojiSection(bool isMicro) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(
          isMicro ? 'Emoji' : 'Emoji Override',
          style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11),
        ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 4,
          runSpacing: 4,
          children: <Widget>[
            _PopoverChip(
              icon: Icons.block_rounded,
              label: isMicro ? null : 'Auto',
              active: _current.emojiOverride == null,
              onTap: () => _emit(_current.copyWith(clearEmoji: true)),
            ),
            for (final String emoji in WordPopoverCard.emojiPresets)
              _PopoverChip(
                key: ValueKey<String>('emoji_$emoji'),
                icon: Icons.emoji_emotions_outlined,
                label: emoji,
                active: _current.emojiOverride == emoji,
                accent: StudioTokens.accentAmber,
                onTap: () => _emit(_current.copyWith(emojiOverride: emoji)),
              ),
          ],
        ),
      ],
    );
  }

  Widget _buildSfxSection(bool isMicro) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(
          isMicro ? 'SFX' : 'SFX Cue Override',
          style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11),
        ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 4,
          runSpacing: 4,
          children: <Widget>[
            _PopoverChip(
              icon: Icons.volume_off_rounded,
              label: isMicro ? null : 'Auto',
              active: _current.sfxOverride == null,
              onTap: () => _emit(_current.copyWith(clearSfx: true)),
            ),
            for (final String sfx in WordPopoverCard.sfxPresets)
              _PopoverChip(
                key: ValueKey<String>('sfx_$sfx'),
                icon: Icons.graphic_eq_rounded,
                label: sfx,
                active: _current.sfxOverride == sfx,
                accent: StudioTokens.accentMint,
                onTap: () => _emit(_current.copyWith(sfxOverride: sfx)),
              ),
          ],
        ),
      ],
    );
  }
}

class _PopoverChip extends StatelessWidget {
  const _PopoverChip({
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
