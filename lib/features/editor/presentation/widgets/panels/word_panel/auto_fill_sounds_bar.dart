// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async' show unawaited;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme_provider.dart';
import '../../../../../../core/audio/audio_service.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../controllers/editor_controller.dart';

/// Top action bar for automatically binding sound effects from caption emojis.
class AutoFillSoundsBar extends ConsumerWidget {
  final Project project;

  const AutoFillSoundsBar({
    super.key,
    required this.project,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final appTheme = ref.watch(themeProvider);
    // Check if any word currently has a sound effect attached
    final hasExistingSounds = project.words.any((w) => w.soundEffect != null && w.soundEffect!.isNotEmpty);

    final hasExistingEmojis = project.words.any(
      (w) => w.emoji != null && w.emoji!.isNotEmpty && w.emoji != 'none',
    );

    return Container(
      margin: const EdgeInsets.only(bottom: 12),
      child: Wrap(
        spacing: 8,
        runSpacing: 8,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          // 1-Click Magic Emojis button
          InkWell(
            onTap: () async {
              final count = await ref.read(editorProvider.notifier).autoApplyAiMagicEmojis(overwrite: false);
              if (!context.mounted) return;
              if (count > 0) {
                unawaited(AudioService.instance.playSfx('sparkle', 0.45));
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(
                    content: Text('✨ Added $count contextual Magic Emojis across captions!'),
                    backgroundColor: appTheme.accentGreen,
                    behavior: SnackBarBehavior.floating,
                    duration: const Duration(seconds: 2),
                  ),
                );
              } else {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(
                    content: const Text('All key phrases already have emojis attached.'),
                    backgroundColor: appTheme.cardBgElevated,
                    behavior: SnackBarBehavior.floating,
                    duration: const Duration(seconds: 2),
                  ),
                );
              }
            },
            borderRadius: BorderRadius.circular(8),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
              decoration: BoxDecoration(
                color: appTheme.accentOrange.withValues(alpha: 0.14),
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: appTheme.accentOrange.withValues(alpha: 0.4)),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(Icons.auto_awesome_rounded, size: 13, color: appTheme.accentOrange),
                  const SizedBox(width: 5),
                  Text(
                    'Magic Emojis',
                    style: TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.w700,
                      color: appTheme.accentOrange,
                    ),
                  ),
                ],
              ),
            ),
          ),
          // Auto-fill sounds from emojis button
          InkWell(
            onTap: () {
              final count = ref.read(editorProvider.notifier).autoFillSoundsFromEmojis();
              if (count > 0) {
                AudioService.instance.playSfx('coin', 0.4);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(
                    content: Row(
                      children: [
                        Icon(Icons.check_circle_rounded, size: 16, color: appTheme.onAccentText),
                        const SizedBox(width: 8),
                        Text('Added $count sounds from caption emojis.'),
                      ],
                    ),
                    backgroundColor: appTheme.accentGreen,
                    behavior: SnackBarBehavior.floating,
                    duration: const Duration(seconds: 3),
                  ),
                );
              } else {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(
                    content: const Text('No emojis found to map sounds. Add emojis to words first.'),
                    backgroundColor: appTheme.cardBgElevated,
                    behavior: SnackBarBehavior.floating,
                    duration: const Duration(seconds: 3),
                  ),
                );
              }
            },
            borderRadius: BorderRadius.circular(8),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
              decoration: BoxDecoration(
                color: appTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: appTheme.borderGlass),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(Icons.volume_up_outlined, size: 14, color: appTheme.secondaryText),
                  const SizedBox(width: 6),
                  Text(
                    'Auto-fill sounds from emojis',
                    style: TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.w600,
                      color: appTheme.primaryText,
                    ),
                  ),
                ],
              ),
            ),
          ),
          if (hasExistingEmojis)
            InkWell(
              onTap: () {
                final count = ref.read(editorProvider.notifier).clearAllEmojis();
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(
                    content: Text('Cleared $count emojis from captions.'),
                    backgroundColor: appTheme.cardBgElevated,
                    behavior: SnackBarBehavior.floating,
                    duration: const Duration(seconds: 2),
                  ),
                );
              },
              borderRadius: BorderRadius.circular(8),
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                decoration: BoxDecoration(
                  color: appTheme.cardBgElevated,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: appTheme.borderGlass),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.sentiment_neutral_outlined, size: 12, color: appTheme.mutedText),
                    const SizedBox(width: 4),
                    Text(
                      'Clear emojis',
                      style: TextStyle(
                        fontSize: 10.5,
                        fontWeight: FontWeight.w500,
                        color: appTheme.secondaryText,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          if (hasExistingSounds) ...[
            InkWell(
              onTap: () {
                final count = ref.read(editorProvider.notifier).clearAllEmojiSounds();
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(
                    content: Text('Cleared all $count sounds from caption emojis.'),
                    backgroundColor: appTheme.accentOrange,
                    behavior: SnackBarBehavior.floating,
                    duration: const Duration(seconds: 3),
                  ),
                );
              },
              borderRadius: BorderRadius.circular(8),
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                decoration: BoxDecoration(
                  color: appTheme.cardBgElevated,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: appTheme.borderGlass),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(Icons.clear_rounded, size: 12, color: appTheme.mutedText),
                    const SizedBox(width: 4),
                    Text(
                      'Clear all',
                      style: TextStyle(
                        fontSize: 10.5,
                        fontWeight: FontWeight.w500,
                        color: appTheme.secondaryText,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ],
        ],
      ),
    );
  }
}
