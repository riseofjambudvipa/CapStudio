// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../../../core/theme/studio_glass_theme.dart';

/// Descriptor for one inter-chunk transition preset mapped to Studio SFX IDs.
class ChunkTransitionOption {
  const ChunkTransitionOption({
    required this.id,
    required this.label,
    required this.sfxId,
    required this.icon,
  });

  final String id;
  final String label;
  final String sfxId;
  final IconData icon;
}

/// 8 v1.0-parity inter-chunk transition options mapped to bundled SFX IDs.
const List<ChunkTransitionOption> kChunkTransitionOptions = <ChunkTransitionOption>[
  ChunkTransitionOption(id: 'none', label: 'None', sfxId: '', icon: Icons.block_rounded),
  ChunkTransitionOption(id: 'paper_slide', label: 'Paper Slide', sfxId: 'swipe_right', icon: Icons.link_rounded),
  ChunkTransitionOption(id: 'whoosh_fast', label: 'Whoosh Fast', sfxId: 'whoosh_fast', icon: Icons.air_rounded),
  ChunkTransitionOption(id: 'swish_futuristic', label: 'Swish Tech', sfxId: 'swish_futuristic', icon: Icons.bolt_rounded),
  ChunkTransitionOption(id: 'swipe_left', label: 'Swipe Left', sfxId: 'swipe_left', icon: Icons.swipe_left_rounded),
  ChunkTransitionOption(id: 'glitch', label: 'Glitch Cut', sfxId: 'glitch', icon: Icons.broken_image_outlined),
  ChunkTransitionOption(id: 'tape_stop', label: 'Tape Stop', sfxId: 'tape_stop', icon: Icons.slow_motion_video_rounded),
  ChunkTransitionOption(id: 'riser_subtle', label: 'Subtle Riser', sfxId: 'riser_subtle', icon: Icons.trending_up_rounded),
];

/// Centered inter-chunk transition pill (v1.0 `Paper Slide` badge).
class TransitionBadge extends StatelessWidget {
  const TransitionBadge({
    super.key,
    required this.chunkIndex,
    required this.transitionId,
    required this.onChanged,
  });

  final int chunkIndex;
  final String transitionId;
  final ValueChanged<ChunkTransitionOption> onChanged;

  ChunkTransitionOption get _current {
    for (final ChunkTransitionOption opt in kChunkTransitionOptions) {
      if (opt.id == transitionId) return opt;
    }
    return kChunkTransitionOptions[1];
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color amberInk = adaptiveAccentInk(context, StudioTokens.accentAmber);
    final ChunkTransitionOption active = _current;
    final bool hasTransition = active.id != 'none';
    return Center(
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 4),
        child: PopupMenuButton<ChunkTransitionOption>(
          key: ValueKey<String>('chunk_transition_badge_$chunkIndex'),
          tooltip: 'Chunk transition',
          onSelected: onChanged,
          itemBuilder: (BuildContext _) => kChunkTransitionOptions
              .map(
                (ChunkTransitionOption opt) => PopupMenuItem<ChunkTransitionOption>(
                  value: opt,
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: <Widget>[
                      Icon(opt.icon, size: 15, color: opt.id == active.id ? amberInk : g.textSecondary),
                      const SizedBox(width: 8),
                      Flexible(
                        child: Text(
                          opt.label,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: opt.id == active.id ? FontWeight.w700 : FontWeight.w500,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              )
              .toList(growable: false),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
            decoration: BoxDecoration(
              color: g.windowSurface,
              borderRadius: BorderRadius.circular(999),
              border: Border.all(
                color: hasTransition ? g.borderSpecular : g.borderGlass,
                width: 0.85,
              ),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: <Widget>[
                Icon(
                  active.icon,
                  size: 12.5,
                  color: hasTransition ? g.textPrimary : g.textMuted,
                ),
                const SizedBox(width: 5),
                Flexible(
                  child: Text(
                    active.label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: hasTransition ? g.textPrimary : g.textMuted,
                      fontSize: 10.5,
                      fontWeight: FontWeight.w700,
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
