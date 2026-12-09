// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/audio/audio_service.dart';
import '../../../../domain/caption_engine.dart';
import '../../../controllers/editor_controller.dart';

/// Inter-line transition badge connecting sequential caption lines.
class TransitionBadge extends ConsumerStatefulWidget {
  final int chunkIndex;
  final Chunk currentChunk;
  final Chunk nextChunk;

  const TransitionBadge({
    super.key,
    required this.chunkIndex,
    required this.currentChunk,
    required this.nextChunk,
  });

  @override
  ConsumerState<TransitionBadge> createState() => _TransitionBadgeState();
}

class _TransitionBadgeState extends ConsumerState<TransitionBadge> {
  String _selectedTransition = 'Paper Slide';

  static const Map<String, String?> _transitionSfxMap = {
    'None': null,
    'Paper Slide': 'swish_futuristic',
    'Fade to Black': 'cymbal_swell',
    'Whip Pan': 'whoosh_fast',
    'Zoom In': 'pop',
    'Glitch': 'glitch',
    'Dissolve': 'ding',
  };

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Center(
        child: PopupMenuButton<String>(
          color: AppTheme.cardBgElevated,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(8),
            side: BorderSide(color: AppTheme.borderGlass),
          ),
          onSelected: (trans) {
            setState(() => _selectedTransition = trans);
            final sfx = _transitionSfxMap[trans];
            if (sfx != null) {
              AudioService.instance.playSfx(sfx, 0.35);
            } else {
              AudioService.instance.playSfx('click', 0.3);
            }
            if (widget.nextChunk.words.isNotEmpty && widget.nextChunk.words.first.wordId != null) {
              ref.read(editorProvider.notifier).updateWord(
                widget.nextChunk.words.first.wordId!,
                soundEffect: sfx ?? '',
                soundVolume: 90,
              );
            }
            ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(
                content: Text(
                  'Applied "$trans" transition between Line ${widget.chunkIndex + 1} and ${widget.chunkIndex + 2}',
                ),
                backgroundColor: AppTheme.accentGreen,
                duration: const Duration(seconds: 1),
              ),
            );
          },
          itemBuilder: (ctx) => _transitionSfxMap.keys
              .map((t) => PopupMenuItem(
                    value: t,
                    child: Text(t, style: TextStyle(fontSize: 11, color: AppTheme.primaryText)),
                  ))
              .toList(),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
            decoration: BoxDecoration(
              color: AppTheme.surfaceDim,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.all_inclusive_rounded, size: 12, color: AppTheme.secondaryText),
                const SizedBox(width: 4),
                Text(
                  _selectedTransition,
                  style: TextStyle(fontSize: 9.5, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
