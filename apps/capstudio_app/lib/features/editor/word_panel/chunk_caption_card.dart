// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../../../core/theme/studio_glass_theme.dart';
import '../editor_studio_controller.dart';
import 'caption_chunk_engine.dart';

const List<String> _kSpeakers = <String>[
  'Speaker 1',
  'Speaker 2',
  'Speaker 3',
  'Narrator',
];

/// Clean-room v1.0-parity `Chunk N` caption card with Speaker selector, inline
/// word chips, `A-roll +` strip, timestamp pill, emoji/SFX pickers, and action
/// toolbar (`T / Eye / Split / Add / Duplicate / Auto-SFX / Delete`).
class ChunkCaptionCard extends StatelessWidget {
  const ChunkCaptionCard({
    super.key,
    required this.chunk,
    required this.isActive,
    required this.activeWordId,
    required this.isMicro,
    required this.onSelectWord,
    required this.onSpeakerChanged,
    required this.onOpenEmojiPackPicker,
    required this.onOpenAiCustomEmoji,
    required this.onToggleVisibility,
    required this.onSplitChunk,
    required this.onAddWord,
    required this.onDuplicateChunk,
    required this.onApplyChunkSfx,
    required this.onDeleteChunk,
  });

  final CaptionChunk chunk;
  final bool isActive;
  final String? activeWordId;
  final bool isMicro;
  final ValueChanged<CaptionWord> onSelectWord;
  final ValueChanged<String> onSpeakerChanged;
  final ValueChanged<CaptionWord> onOpenEmojiPackPicker;
  final ValueChanged<CaptionWord> onOpenAiCustomEmoji;
  final VoidCallback onToggleVisibility;
  final VoidCallback onSplitChunk;
  final VoidCallback onAddWord;
  final VoidCallback onDuplicateChunk;
  final VoidCallback onApplyChunkSfx;
  final VoidCallback onDeleteChunk;

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color amber = adaptiveAccentInk(context, glass.accent);
    final Color surfaceBg = glass.cardSurface;
    final Color pillBg = glass.isLight ? glass.elevatedSurface : const Color(0xFF1A1A20);
    final CaptionWord primaryWord = chunk.words.first;

    return Container(
      key: ValueKey<String>('caption_chunk_card_${chunk.chunkIndex}'),
      padding: EdgeInsets.all(isMicro ? 6 : 10),
      decoration: BoxDecoration(
        color: isActive ? amber.withValues(alpha: 0.06) : surfaceBg,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(
          color: isActive ? amber.withValues(alpha: 0.7) : glass.borderGlass,
          width: isActive ? 1.2 : 0.85,
        ),
      ),
      child: Opacity(
        opacity: chunk.isHidden ? 0.45 : 1.0,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            // Header: Chunk N + Speaker dropdown + ACTIVE badge
            Wrap(
              spacing: 6,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  'Chunk ${chunk.chunkIndex + 1}',
                  style: TextStyle(
                    color: glass.textSecondary,
                    fontSize: 11,
                    fontWeight: FontWeight.w800,
                  ),
                ),
                PopupMenuButton<String>(
                  key: ValueKey<String>('chunk_speaker_${chunk.chunkIndex}'),
                  onSelected: onSpeakerChanged,
                  itemBuilder: (BuildContext _) => _kSpeakers
                      .map((String s) => PopupMenuItem<String>(value: s, child: Text(s)))
                      .toList(growable: false),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2.5),
                    decoration: BoxDecoration(
                      color: pillBg,
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(color: glass.borderGlass),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Icon(Icons.person_outline_rounded, size: 11.5, color: glass.textMuted),
                        const SizedBox(width: 4),
                        Flexible(
                          child: Text(
                            isMicro ? 'S1' : chunk.speaker,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(color: glass.textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
                          ),
                        ),
                        Icon(Icons.arrow_drop_down_rounded, size: 13, color: glass.textMuted),
                      ],
                    ),
                  ),
                ),
                if (isActive)
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: amber.withValues(alpha: 0.18),
                      borderRadius: BorderRadius.circular(5),
                      border: Border.all(color: amber.withValues(alpha: 0.55)),
                    ),
                    child: Text(
                      'ACTIVE',
                      style: TextStyle(color: amber, fontSize: 9, fontWeight: FontWeight.w900),
                    ),
                  ),
              ],
            ),
            const SizedBox(height: 8),

            // Inline word chips
            Wrap(
              spacing: 6,
              runSpacing: 5,
              children: chunk.words.map((CaptionWord w) {
                final bool wordActive = w.id == activeWordId;
                return Semantics(
                  button: true,
                  label: 'Select word ${w.text}',
                  child: InkWell(
                  key: ValueKey<String>('chunk_word_${w.id}'),
                  onTap: () => onSelectWord(w),
                  borderRadius: BorderRadius.circular(6),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 3),
                    decoration: BoxDecoration(
                      color: wordActive ? amber.withValues(alpha: 0.18) : Colors.transparent,
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(
                        color: wordActive ? amber : Colors.transparent,
                        width: 0.9,
                      ),
                    ),
                    child: Text(
                      w.emoji.isEmpty ? w.text : '${w.emoji} ${w.text}',
                      style: TextStyle(
                        color: wordActive ? amber : glass.textPrimary,
                        fontSize: isMicro ? 11.5 : 13.5,
                        fontWeight: wordActive ? FontWeight.w800 : FontWeight.w600,
                      ),
                    ),
                  ),
                  ),
                );
              }).toList(growable: false),
            ),

            if (!isMicro) ...<Widget>[
              const SizedBox(height: 8),
              // A-roll + strip
              Wrap(
                spacing: 6,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: <Widget>[
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                    decoration: BoxDecoration(
                      color: pillBg,
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(color: glass.borderGlass),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Icon(Icons.person_pin_outlined, size: 11.5, color: glass.textSecondary),
                        const SizedBox(width: 4),
                        Text('A-roll', style: TextStyle(color: glass.textSecondary, fontSize: 10, fontWeight: FontWeight.w600)),
                      ],
                    ),
                  ),
                  Semantics(
                    button: true,
                    label: 'Add word to chunk',
                    child: Tooltip(
                      message: 'Add word',
                      child: InkWell(
                        onTap: onAddWord,
                        borderRadius: BorderRadius.circular(6),
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 3),
                          decoration: BoxDecoration(
                            color: pillBg,
                            borderRadius: BorderRadius.circular(6),
                            border: Border.all(color: glass.borderGlass),
                          ),
                          child: Icon(Icons.add_rounded, size: 12, color: glass.textSecondary),
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ],

            const SizedBox(height: 8),
            // Timestamp pill + Emoji/SFX/Style icons + Emoji text action
            Wrap(
              spacing: 8,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                  decoration: BoxDecoration(
                    color: pillBg,
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: glass.borderGlass),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: <Widget>[
                      Icon(Icons.schedule_rounded, size: 11.5, color: amber),
                      const SizedBox(width: 4),
                      Flexible(
                        child: Text(
                          CaptionChunkEngine.formatRange(chunk.startMs, chunk.endMs),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(color: glass.textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
                        ),
                      ),
                    ],
                  ),
                ),
                Semantics(
                  button: true,
                  label: 'Choose emoji for chunk ${chunk.chunkIndex + 1}',
                  child: Tooltip(
                    message: 'Choose emoji',
                    child: InkWell(
                      key: ValueKey<String>('chunk_emoji_pack_btn_${chunk.chunkIndex}'),
                      onTap: () => onOpenEmojiPackPicker(primaryWord),
                      borderRadius: BorderRadius.circular(6),
                      child: Padding(
                        padding: const EdgeInsets.all(3),
                        child: Text(
                          chunk.firstEmoji.isEmpty ? '😀' : chunk.firstEmoji,
                          style: const TextStyle(fontSize: 14),
                        ),
                      ),
                    ),
                  ),
                ),
                Semantics(
                  button: true,
                  label: 'Apply sound effect to chunk ${chunk.chunkIndex + 1}',
                  child: Tooltip(
                    message: 'Apply SFX',
                    child: InkWell(
                      key: ValueKey<String>('chunk_sfx_btn_${chunk.chunkIndex}'),
                      onTap: onApplyChunkSfx,
                      borderRadius: BorderRadius.circular(6),
                      child: Padding(
                        padding: const EdgeInsets.all(3),
                        child: Icon(
                          Icons.volume_up_outlined,
                          size: 15,
                          color: chunk.firstSfx.isNotEmpty ? amber : glass.textMuted,
                        ),
                      ),
                    ),
                  ),
                ),
                TextButton(
                  style: TextButton.styleFrom(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    minimumSize: const Size(0, 24),
                    tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                  ),
                  onPressed: () => onOpenAiCustomEmoji(primaryWord),
                  child: const Text('Emoji', style: TextStyle(fontSize: 10.5)),
                ),
              ],
            ),

            const SizedBox(height: 6),
            // Per-chunk action toolbar (T / Eye / Split / Add / Duplicate / Delete)
            Wrap(
              spacing: 6,
              runSpacing: 4,
              alignment: WrapAlignment.end,
              children: <Widget>[
                _toolIcon(
                  icon: chunk.isHidden ? Icons.visibility_off_outlined : Icons.visibility_outlined,
                  tooltip: chunk.isHidden ? 'Show chunk' : 'Hide chunk',
                  color: glass.textSecondary,
                  onTap: onToggleVisibility,
                ),
                _toolIcon(icon: Icons.content_cut_rounded, tooltip: 'Split chunk', color: glass.textSecondary, onTap: onSplitChunk),
                _toolIcon(icon: Icons.add_circle_outline_rounded, tooltip: 'Add word', color: glass.textSecondary, onTap: onAddWord),
                _toolIcon(icon: Icons.content_copy_rounded, tooltip: 'Duplicate chunk', color: glass.textSecondary, onTap: onDuplicateChunk),
                _toolIcon(
                  icon: Icons.delete_outline_rounded,
                  tooltip: 'Delete chunk',
                  color: StudioTokens.accentRose,
                  onTap: onDeleteChunk,
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _toolIcon({
    required IconData icon,
    required String tooltip,
    required VoidCallback onTap,
    required Color color,
  }) {
    return Semantics(
      button: true,
      label: tooltip,
      child: Tooltip(
        message: tooltip,
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(5),
          child: Padding(
            padding: const EdgeInsets.all(4),
            child: Icon(icon, size: 14.5, color: color),
          ),
        ),
      ),
    );
  }
}
