// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../../../core/theme/studio_glass_theme.dart';
import '../editor_studio_controller.dart';

import 'word_popover_models.dart';

export 'word_popover_models.dart' show WordStyleOverride;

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
                      PopoverChip(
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
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color previewColor = _current.highlightColor ?? glass.textPrimary;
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
            PopoverChip(
              icon: Icons.restart_alt_rounded,
              label: isMicro ? null : 'Reset',
              onTap: () {
                _emit(const WordStyleOverride());
                widget.onReset?.call();
              },
            ),
            if (widget.onClose != null)
              PopoverChip(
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
          style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 11),
        ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            PopoverChip(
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
              color: selected ? StudioGlassTheme.of(context).textPrimary : StudioGlassTheme.of(context).borderGlass,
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
              style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 11),
            ),
            Text(
              '${_current.clampedScale.toStringAsFixed(2)}x',
              style: TextStyle(
                color: adaptiveAccentInk(context),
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
          label: '${_current.clampedScale.toStringAsFixed(2)}x',
          semanticFormatterCallback: (double v) => 'Emphasis scale ${v.toStringAsFixed(2)} times',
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
          style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 11),
        ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 4,
          runSpacing: 4,
          children: <Widget>[
            PopoverChip(
              icon: Icons.block_rounded,
              label: isMicro ? null : 'Auto',
              active: _current.emojiOverride == null,
              onTap: () => _emit(_current.copyWith(clearEmoji: true)),
            ),
            for (final String emoji in WordPopoverCard.emojiPresets)
              PopoverChip(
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
            PopoverChip(
              icon: Icons.volume_off_rounded,
              label: isMicro ? null : 'Auto',
              active: _current.sfxOverride == null,
              onTap: () => _emit(_current.copyWith(clearSfx: true)),
            ),
            for (final String sfx in WordPopoverCard.sfxPresets)
              PopoverChip(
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

