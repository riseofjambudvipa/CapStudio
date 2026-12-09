// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/audio/audio_service.dart';
import '../../../../../../core/emoji/emoji_service.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../../../../core/database/schemas/word.dart';
import '../../../../domain/caption_engine.dart';
import '../../../controllers/editor_controller.dart';
import 'emoji_picker_dialog.dart';

/// Semantic Emoji Finder & Classic Picker Dialog:
/// - Segmented mode switch: `Classic` vs `AI Custom Emoji`
/// - Multi-language CLDR semantic keyword emoji matcher with prompt input ("Ex: Cute cat")
/// - Quick suggestion chips: `Cute cat`, `Rocket ship`, `Cash money`, `Trending fire`, `Smiling robot`
/// - Emoji preview and direct attachment to word
class AiCustomEmojiDialog extends ConsumerStatefulWidget {
  final Project project;
  final Chunk chunk;
  final WordSchema? targetWord;
  final void Function(String selectedPack, String selectedGlyph)? onEmojiSelected;

  const AiCustomEmojiDialog({
    super.key,
    required this.project,
    required this.chunk,
    this.targetWord,
    this.onEmojiSelected,
  });

  static Future<void> show(
    BuildContext context, {
    required Project project,
    required Chunk chunk,
    WordSchema? targetWord,
    void Function(String selectedPack, String selectedGlyph)? onEmojiSelected,
  }) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.35),
      builder: (ctx) => Dialog(
        backgroundColor: AppTheme.cardBgElevated,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(14),
          side: BorderSide(color: AppTheme.borderGlass, width: 1.2),
        ),
        insetPadding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
        child: SizedBox(
          width: 340,
          child: AiCustomEmojiDialog(
            project: project,
            chunk: chunk,
            targetWord: targetWord,
            onEmojiSelected: onEmojiSelected,
          ),
        ),
      ),
    );
  }

  @override
  ConsumerState<AiCustomEmojiDialog> createState() => _AiCustomEmojiDialogState();
}

class _AiCustomEmojiDialogState extends ConsumerState<AiCustomEmojiDialog> {
  String _mode = 'ai'; // 'classic' | 'ai'
  late TextEditingController _promptController;
  String _generatedGlyph = '🐱';

  static const List<({String label, String glyph, String query})> _kSuggestions = [
    (label: 'Cute cat', glyph: '🐱', query: 'Cute cat'),
    (label: 'Rocket ship', glyph: '🚀', query: 'Rocket ship'),
    (label: 'Cash money', glyph: '💰', query: 'Cash money'),
    (label: 'Trending fire', glyph: '🔥', query: 'Trending fire'),
    (label: 'Smiling robot', glyph: '🤖', query: 'Smiling robot'),
    (label: 'Golden crown', glyph: '👑', query: 'Golden crown'),
    (label: 'Party blast', glyph: '🥳', query: 'Party blast'),
  ];

  @override
  void initState() {
    super.initState();
    _promptController = TextEditingController();
  }

  @override
  void dispose() {
    _promptController.dispose();
    super.dispose();
  }

  void _generateAiEmoji(String query) {
    if (query.trim().isEmpty) return;

    // Contextual semantic matching across all 153 CLDR languages + curated keywords
    final q = query.toLowerCase().trim();
    String glyph = '✨';

    if (EmojiService.instance.isLoaded) {
      final matches = EmojiService.instance.search(q, limit: 5, filterIneligible: true);
      if (matches.isNotEmpty) {
        glyph = matches.first.glyph;
      } else {
        final words = q.split(RegExp(r'\s+')).where((w) => w.length >= 2);
        for (final w in words) {
          final wMatches = EmojiService.instance.search(w, limit: 3, filterIneligible: true);
          if (wMatches.isNotEmpty) {
            glyph = wMatches.first.glyph;
            break;
          }
        }
      }
    }

    if (glyph != '✨') {
      // Matched via multilingual CLDR EmojiService
    } else if (q.contains('cat') || q.contains('kitten')) {
      glyph = '🐱';
    } else if (q.contains('dog') || q.contains('puppy')) {
      glyph = '🐶';
    } else if (q.contains('rocket') || q.contains('launch')) {
      glyph = '🚀';
    } else if (q.contains('money') || q.contains('cash') || q.contains('dollar')) {
      glyph = '💰';
    } else if (q.contains('fire') || q.contains('hot') || q.contains('flame')) {
      glyph = '🔥';
    } else if (q.contains('robot') || q.contains('ai')) {
      glyph = '🤖';
    } else if (q.contains('crown') || q.contains('king') || q.contains('queen')) {
      glyph = '👑';
    } else if (q.contains('party') || q.contains('celebrate')) {
      glyph = '🥳';
    } else if (q.contains('star') || q.contains('sparkle')) {
      glyph = '⭐';
    } else if (q.contains('skull') || q.contains('dead')) {
      glyph = '💀';
    } else if (q.contains('heart') || q.contains('love')) {
      glyph = '❤️';
    } else if (q.contains('laugh') || q.contains('lol')) {
      glyph = '😂';
    } else if (q.contains('cool') || q.contains('sunglass')) {
      glyph = '😎';
    } else if (q.contains('mind') || q.contains('blown') || q.contains('brain')) {
      glyph = '🤯';
    } else if (q.contains('muscle') || q.contains('strong')) {
      glyph = '💪';
    } else if (q.contains('warning') || q.contains('alert')) {
      glyph = '⚠️';
    } else if (q.contains('clap')) {
      glyph = '👏';
    }

    setState(() {
      _generatedGlyph = glyph;
    });
  }

  void _applySelectedEmoji(String glyph) {
    AudioService.instance.playSfx('ding', 0.4);
    final target = widget.targetWord ?? (widget.chunk.words.isNotEmpty ? widget.chunk.words.first : null);
    if (target != null && target.wordId != null) {
      final pack = widget.project.config.emojiPack ?? 'notoColorEmoji';
      if (widget.onEmojiSelected != null) {
        widget.onEmojiSelected!(pack, glyph);
      } else {
        ref.read(editorProvider.notifier).updateWord(
          target.wordId!,
          emoji: '$pack:$glyph',
        );
      }
    }
    Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Header: Type + Segmented Pill Selector
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Type',
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
              Container(
                padding: const EdgeInsets.all(2),
                decoration: BoxDecoration(
                  color: AppTheme.surfaceDim,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: Row(
                  children: [
                    _buildSegmentButton('Classic', _mode == 'classic', () {
                      setState(() => _mode = 'classic');
                    }),
                    _buildSegmentButton('AI Custom Emoji', _mode == 'ai', () {
                      setState(() => _mode = 'ai');
                    }),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 14),

          // Body Content
          if (_mode == 'ai') ...[
            _buildAiSection(),
          ] else ...[
            _buildClassicSection(),
          ],
        ],
      ),
    );
  }

  Widget _buildSegmentButton(String label, bool isSelected, VoidCallback onTap) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        decoration: BoxDecoration(
          color: isSelected ? AppTheme.cardBgElevated : AppTheme.transparent,
          borderRadius: BorderRadius.circular(6),
          boxShadow: isSelected
              ? [BoxShadow(color: Colors.black.withValues(alpha: 0.15), blurRadius: 4)]
              : null,
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 11,
            fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
            color: isSelected ? AppTheme.primaryText : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildAiSection() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // Title + Badge
        Row(
          children: [
            Text(
              'AI Emoji Generate',
              style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
            const SizedBox(width: 6),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1),
              decoration: BoxDecoration(
                color: AppTheme.accentOrange.withValues(alpha: 0.15),
                borderRadius: BorderRadius.circular(4),
              ),
              child: Text(
                'CLDR',
                style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold, color: AppTheme.accentOrange),
              ),
            ),
          ],
        ),
        const SizedBox(height: 4),
        Text(
          'Create an emoji by describing it in the text area below.',
          style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
        ),
        const SizedBox(height: 12),

        // Search Input
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 2),
          decoration: BoxDecoration(
            color: AppTheme.cardBg,
            borderRadius: BorderRadius.circular(8),
            border: Border.all(color: AppTheme.borderGlass),
          ),
          child: Row(
            children: [
              Icon(Icons.search, size: 16, color: AppTheme.mutedText),
              const SizedBox(width: 8),
              Expanded(
                child: TextField(
                  controller: _promptController,
                  style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                  decoration: const InputDecoration(
                    border: InputBorder.none,
                    hintText: 'Ex: Cute cat',
                    isDense: true,
                    contentPadding: EdgeInsets.symmetric(vertical: 8),
                  ),
                  onSubmitted: _generateAiEmoji,
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),

        // Quick Suggestion Chips
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: _kSuggestions.map((item) {
            return GestureDetector(
              onTap: () {
                _promptController.text = item.query;
                _generateAiEmoji(item.query);
              },
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                decoration: BoxDecoration(
                  color: AppTheme.surfaceDim,
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(item.glyph, style: const TextStyle(fontSize: 11)),
                    const SizedBox(width: 4),
                    Text(
                      item.label,
                      style: TextStyle(fontSize: 10, color: AppTheme.secondaryText),
                    ),
                  ],
                ),
              ),
            );
          }).toList(),
        ),
        const SizedBox(height: 14),

        // Generated Emoji Preview Box
        Center(
          child: GestureDetector(
            onTap: () => _applySelectedEmoji(_generatedGlyph),
            child: Container(
              width: 140,
              height: 110,
              decoration: BoxDecoration(
                color: AppTheme.cardBg,
                borderRadius: BorderRadius.circular(12),
                border: Border.all(color: AppTheme.accentOrange.withValues(alpha: 0.5)),
                boxShadow: [
                  BoxShadow(
                    color: AppTheme.accentOrange.withValues(alpha: 0.08),
                    blurRadius: 10,
                  ),
                ],
              ),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Text(
                    _generatedGlyph,
                    style: const TextStyle(fontSize: 38, fontFamily: 'Noto Color Emoji'),
                  ),
                  const SizedBox(height: 6),
                  Text(
                    'Attach Emoji',
                    style: TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.accentOrange,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildClassicSection() {
    final commonEmojis = ['😀', '🔥', '🚀', '💯', '👏', '🥳', '😎', '💡', '💰', '⭐', '❤️', '🤯'];

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          'Popular Classic Emojis',
          style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
        ),
        const SizedBox(height: 10),
        GridView.builder(
          shrinkWrap: true,
          physics: const NeverScrollableScrollPhysics(),
          itemCount: commonEmojis.length,
          gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: 6,
            crossAxisSpacing: 8,
            mainAxisSpacing: 8,
          ),
          itemBuilder: (ctx, index) {
            final emoji = commonEmojis[index];
            return GestureDetector(
              onTap: () => _applySelectedEmoji(emoji),
              child: Container(
                decoration: BoxDecoration(
                  color: AppTheme.cardBg,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: Center(
                  child: Text(
                    emoji,
                    style: const TextStyle(fontSize: 20, fontFamily: 'Noto Color Emoji'),
                  ),
                ),
              ),
            );
          },
        ),
        const SizedBox(height: 12),
        SizedBox(
          width: double.infinity,
          child: OutlinedButton(
            onPressed: () {
              Navigator.pop(context);
              showDialog<void>(
                context: context,
                builder: (ctx) => EmojiPickerDialog(
                  project: widget.project,
                  chunk: widget.chunk,
                  targetWord: widget.targetWord,
                  onEmojiSelected: widget.onEmojiSelected,
                ),
              );
            },
            style: OutlinedButton.styleFrom(
              foregroundColor: AppTheme.primaryText,
              side: BorderSide(color: AppTheme.borderGlass),
              padding: const EdgeInsets.symmetric(vertical: 8),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
            ),
            child: const Text('Browse All Emoji Packs', style: TextStyle(fontSize: 11)),
          ),
        ),
      ],
    );
  }
}
