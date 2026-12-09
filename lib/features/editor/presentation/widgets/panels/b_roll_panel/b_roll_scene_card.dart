// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:io';
import 'dart:math' as math;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/database/schemas/word.dart';
import '../../../../../../core/video/b_roll_models.dart';
import 'b_roll_settings_dialog.dart';

/// Scene-by-sentence director card representing a single transcript scene.
///
/// Displays:
/// - Start and end time range button
/// - Interactive transcript sentence with keyword highlighting & word action popups
/// - Attached media chips (A-roll, Zoom, B-roll cutaway, Picture-in-Picture, Sound)
/// - Add element action button (+)
class BRollSceneCard extends StatelessWidget {
  final int index;
  final ({double startTime, double endTime, String text, List<WordSchema> words}) scene;
  final List<BRollClip> clips;
  final bool isCurrent;
  final bool hasZoom;
  final bool hasSound;
  final bool? isLight;
  final VoidCallback onSeekToStart;
  final VoidCallback onToggleZoom;
  final VoidCallback onToggleSound;
  final void Function(Offset position) onAddElement;
  final void Function(String clipId) onRemoveClip;
  final void Function(BRollClip clip) onTogglePip;
  final void Function(BRollClip clip) onReplaceClip;
  final void Function(String word, String mode) onWordSearch;
  final ValueChanged<BRollClip>? onUpdateClip;
  final void Function(int sceneIndex)? onOpenZooms;
  final void Function(String wordId)? onSplitScene;

  const BRollSceneCard({
    super.key,
    required this.index,
    required this.scene,
    required this.clips,
    required this.isCurrent,
    required this.hasZoom,
    required this.hasSound,
    this.isLight,
    required this.onSeekToStart,
    required this.onToggleZoom,
    required this.onToggleSound,
    required this.onAddElement,
    required this.onRemoveClip,
    required this.onTogglePip,
    required this.onReplaceClip,
    required this.onWordSearch,
    this.onUpdateClip,
    this.onOpenZooms,
    this.onSplitScene,
  });

  @override
  Widget build(BuildContext context) {
    final bool isLight = this.isLight ?? (Theme.of(context).brightness == Brightness.light || AppTheme.isLight);
    final explicitHighlights = scene.words
        .where((w) => w.className != null && w.className!.isNotEmpty)
        .map((w) => (w.text ?? '').toLowerCase().replaceAll(RegExp(r'[^a-zA-Z0-9]'), ''))
        .where((s) => s.isNotEmpty)
        .toSet();

    // Statistical acoustic saliency: if no explicit AI highlights exist,
    // dynamically pick the 1-2 most emphatically spoken content words in this scene.
    final Set<String> highlightWords;
    if (explicitHighlights.isNotEmpty) {
      highlightWords = explicitHighlights;
    } else {
      final candidates = <({String clean, double score})>[];
      for (final w in scene.words) {
        final raw = (w.text ?? '').trim();
        final clean = raw.toLowerCase().replaceAll(RegExp(r'[^\w]', unicode: true), '');
        if (clean.length <= 2) continue;

        final duration = ((w.end ?? w.start ?? 0.0) - (w.start ?? 0.0)).clamp(0.0, 5.0);
        final score = (duration * 2.5) + (clean.length * 0.08);
        candidates.add((clean: clean, score: score));
      }
      candidates.sort((a, b) => b.score.compareTo(a.score));
      final maxCount = math.max(1, (scene.words.length * 0.20).round());
      highlightWords = candidates.take(maxCount).map((c) => c.clean).toSet();
    }

    final cardBg = isCurrent
        ? (isLight
            ? const Color(0xFFFFF7ED)
            : Color.alphaBlend(AppTheme.accentOrange.withValues(alpha: 0.12), AppTheme.cardBgElevated))
        : (isLight ? Colors.white : AppTheme.cardBgElevated);
    final cardBorder = isCurrent
        ? Border.all(color: AppTheme.accentOrange, width: 1.5)
        : Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass, width: 1.0);
    final cardShadow = isLight && !isCurrent
        ? [
            BoxShadow(
              color: Colors.black.withValues(alpha: 0.04),
              blurRadius: 4,
              offset: const Offset(0, 1),
            ),
          ]
        : null;

    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: cardBg,
        borderRadius: BorderRadius.circular(12),
        border: cardBorder,
        boxShadow: cardShadow,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // 1. Time Range Header (e.g. 0 - 5.76)
          InkWell(
            onTap: onSeekToStart,
            borderRadius: BorderRadius.circular(4),
            child: Text(
              '${scene.startTime.toStringAsFixed(2)} - ${scene.endTime.toStringAsFixed(2)}',
              style: TextStyle(
                fontSize: 10.5,
                color: isLight ? const Color(0xFF6B7280) : AppTheme.mutedText,
                fontWeight: FontWeight.w500,
              ),
            ),
          ),
          const SizedBox(height: 8),

          // 2. Transcript Sentence Text with Highlighted Keywords
          _buildHighlightedText(context, highlightWords, isLight: isLight),
          const SizedBox(height: 12),

          // 3. Media Elements Row (A-roll, Zoom, B-roll, Sound, [+])
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              children: [
                // A-roll chip
                Builder(
                  builder: (aRollCtx) => InkWell(
                    onTap: () {
                      final box = aRollCtx.findRenderObject() as RenderBox?;
                      final pos = box != null
                          ? box.localToGlobal(Offset.zero)
                          : const Offset(100, 100);
                      final messenger = ScaffoldMessenger.of(context);
                      showMenu<String>(
                        context: context,
                        position: RelativeRect.fromLTRB(
                          pos.dx,
                          pos.dy + 32,
                          pos.dx + 140,
                          pos.dy + 80,
                        ),
                        color: isLight ? Colors.white : AppTheme.cardBgElevated,
                        shape: RoundedRectangleBorder(
                          borderRadius: BorderRadius.circular(10),
                          side: BorderSide(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
                        ),
                        items: [
                          PopupMenuItem<String>(
                            enabled: false,
                            height: 24,
                            child: Text(
                              'Video',
                              style: TextStyle(
                                fontSize: 10,
                                color: isLight ? const Color(0xFF6B7280) : AppTheme.mutedText,
                                fontWeight: FontWeight.bold,
                              ),
                            ),
                          ),
                          PopupMenuItem<String>(
                            value: 'zoom',
                            height: 36,
                            child: Row(
                              children: [
                                Icon(Icons.zoom_in, size: 14, color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText),
                                const SizedBox(width: 8),
                                Expanded(
                                  child: Text(
                                    'Zoom',
                                    style: TextStyle(fontSize: 12, color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText),
                                  ),
                                ),
                                Text(
                                  hasZoom ? 'Smooth Hold' : 'None',
                                  style: TextStyle(fontSize: 10.5, color: isLight ? const Color(0xFF4B5563) : AppTheme.secondaryText),
                                ),
                                const SizedBox(width: 4),
                                Icon(Icons.chevron_right, size: 14, color: isLight ? const Color(0xFF9CA3AF) : AppTheme.mutedText),
                              ],
                            ),
                          ),
                          PopupMenuItem<String>(
                            value: 'crop',
                            height: 36,
                            child: Row(
                              children: [
                                Icon(Icons.crop, size: 14, color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText),
                                const SizedBox(width: 8),
                                Text(
                                  'Crop',
                                  style: TextStyle(fontSize: 12, color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText),
                                ),
                              ],
                            ),
                          ),
                        ],
                      ).then((val) {
                        if (val == 'zoom') {
                          if (onOpenZooms != null) {
                            onOpenZooms!(index);
                          } else {
                            onToggleZoom();
                          }
                        } else if (val == 'crop') {
                          onSeekToStart();
                          onToggleZoom();
                          messenger.showSnackBar(
                            const SnackBar(
                              content: Text('Applied 1.25x close-up crop for scene'),
                              duration: Duration(seconds: 1),
                            ),
                          );
                        }
                      });
                    },
                    borderRadius: BorderRadius.circular(6),
                    child: Container(
                      height: 28,
                      padding: const EdgeInsets.symmetric(horizontal: 8),
                      decoration: BoxDecoration(
                        color: isLight ? const Color(0xFFF3F4F6) : AppTheme.cardBg,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Container(
                            width: 16,
                            height: 16,
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              color: isLight ? const Color(0xFFE5E7EB) : AppTheme.surfaceDim,
                            ),
                            child: Icon(Icons.person, size: 11, color: isLight ? const Color(0xFF4B5563) : AppTheme.secondaryText),
                          ),
                          const SizedBox(width: 5),
                          Text(
                            'A-roll',
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w600,
                              color: isLight ? const Color(0xFF374151) : AppTheme.secondaryText,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
                const SizedBox(width: 6),

                // Zoom chip (if active)
                if (hasZoom) ...[
                  InkWell(
                    onTap: () {
                      if (onOpenZooms != null) {
                        onOpenZooms!(index);
                      } else {
                        onToggleZoom();
                      }
                    },
                    borderRadius: BorderRadius.circular(6),
                    child: Container(
                      height: 28,
                      padding: const EdgeInsets.symmetric(horizontal: 8),
                      decoration: BoxDecoration(
                        color: isLight ? const Color(0xFFECFEFF) : AppTheme.cardBg,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(
                          color: AppTheme.accentCyan,
                          width: 1.2,
                        ),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.zoom_in, size: 13, color: isLight ? const Color(0xFF0891B2) : AppTheme.accentCyan),
                          const SizedBox(width: 4),
                          Text(
                            'Zoom',
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w600,
                              color: isLight ? const Color(0xFF0891B2) : AppTheme.accentCyan,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(width: 6),
                ],

                // Attached B-roll & Picture-in-Picture & Split clips
                for (final clip in clips) ...[
                  Builder(
                    builder: (clipContext) {
                      final isSplit = clip.isSplit3565 || clip.isSplit5050;
                      final isPip = clip.isPictureInPicture || clip.isPip;
                      final String chipLabel;
                      if (clip.isSplit3565) {
                        chipLabel = 'Split 35-65 ${clip.duration.toStringAsFixed(1)} s';
                      } else if (clip.isSplit5050) {
                        chipLabel = 'Split 50-50 ${clip.duration.toStringAsFixed(1)} s';
                      } else if (isPip) {
                        chipLabel = 'PiP ${clip.duration.toStringAsFixed(1)} s';
                      } else {
                        chipLabel = 'B-roll ${clip.duration.toStringAsFixed(1)} s';
                      }

                      final Color chipBorderColor = isSplit
                          ? AppTheme.accentLime
                          : (isPip ? AppTheme.accentCyan : AppTheme.accentOrange.withValues(alpha: 0.65));

                      return InkWell(
                        onTap: () {
                          BRollSettingsDialog.show(
                            context,
                            clip: clip,
                            onUpdateClip: (updated) {
                              onUpdateClip?.call(updated);
                            },
                            onReplaceMedia: () => onReplaceClip(clip),
                            onRemove: () => onRemoveClip(clip.id),
                          );
                        },
                        borderRadius: BorderRadius.circular(6),
                        child: Container(
                          height: 28,
                          padding: const EdgeInsets.symmetric(horizontal: 6),
                          decoration: BoxDecoration(
                            color: isLight ? const Color(0xFFFFF7ED) : AppTheme.cardBg,
                            borderRadius: BorderRadius.circular(6),
                            border: Border.all(
                              color: chipBorderColor,
                              width: 1.2,
                            ),
                          ),
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              ClipRRect(
                                borderRadius: BorderRadius.circular(3),
                                child: Container(
                                  width: 16,
                                  height: 16,
                                  color: isLight ? const Color(0xFFFFEDD5) : AppTheme.surfaceDim,
                                  child: clip.thumbnailPath.startsWith('http')
                                      ? Image.network(
                                          clip.thumbnailPath,
                                          fit: BoxFit.cover,
                                          errorBuilder: (_, __, ___) => Icon(
                                            isPip
                                                ? Icons.picture_in_picture
                                                : (isSplit ? Icons.vertical_split : Icons.movie),
                                            size: 10,
                                            color: isLight ? const Color(0xFFC2410C) : Colors.white,
                                          ),
                                        )
                                      : (clip.thumbnailPath.startsWith('assets/')
                                          ? Image.asset(
                                              clip.thumbnailPath,
                                              fit: BoxFit.cover,
                                              errorBuilder: (_, __, ___) => Icon(
                                                isPip
                                                    ? Icons.picture_in_picture
                                                    : (isSplit ? Icons.vertical_split : Icons.movie),
                                                size: 10,
                                                color: isLight ? const Color(0xFFC2410C) : Colors.white,
                                              ),
                                            )
                                          : (!kIsWeb && clip.thumbnailPath.isNotEmpty && File(clip.thumbnailPath).existsSync()
                                              ? Image.file(
                                                  File(clip.thumbnailPath),
                                                  fit: BoxFit.cover,
                                                  errorBuilder: (_, __, ___) => Icon(
                                                    isPip
                                                        ? Icons.picture_in_picture
                                                        : (isSplit ? Icons.vertical_split : Icons.movie),
                                                    size: 10,
                                                    color: isLight ? const Color(0xFFC2410C) : Colors.white,
                                                  ),
                                                )
                                              : Icon(
                                                  isPip
                                                      ? Icons.picture_in_picture
                                                      : (isSplit ? Icons.vertical_split : Icons.movie),
                                                  size: 10,
                                                  color: isLight ? const Color(0xFFC2410C) : Colors.white,
                                                ))),
                                ),
                              ),
                              const SizedBox(width: 5),
                              Text(
                                chipLabel,
                                style: TextStyle(
                                  fontSize: 10.5,
                                  fontWeight: FontWeight.bold,
                                  color: isLight
                                      ? (isSplit
                                          ? const Color(0xFF15803D)
                                          : (isPip ? const Color(0xFF0891B2) : const Color(0xFFC2410C)))
                                      : chipBorderColor,
                                ),
                              ),
                              const SizedBox(width: 4),
                              InkWell(
                                onTap: () => onRemoveClip(clip.id),
                                child: Icon(Icons.close, size: 11, color: isLight ? const Color(0xFF9CA3AF) : AppTheme.mutedText),
                              ),
                            ],
                          ),
                        ),
                      );
                    },
                  ),
                  const SizedBox(width: 6),
                ],

                // Sound chip (if active)
                if (hasSound) ...[
                  InkWell(
                    onTap: onToggleSound,
                    borderRadius: BorderRadius.circular(6),
                    child: Container(
                      height: 28,
                      padding: const EdgeInsets.symmetric(horizontal: 8),
                      decoration: BoxDecoration(
                        color: isLight ? const Color(0xFFF3F4F6) : AppTheme.cardBg,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.volume_up_outlined, size: 13, color: isLight ? const Color(0xFF374151) : AppTheme.secondaryText),
                          const SizedBox(width: 4),
                          Text(
                            'Sound',
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w500,
                              color: isLight ? const Color(0xFF374151) : AppTheme.secondaryText,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(width: 6),
                ],

                // [+] Add Element Button
                Builder(
                  builder: (btnCtx) => InkWell(
                    onTap: () {
                      final box = btnCtx.findRenderObject() as RenderBox?;
                      final pos = box != null
                          ? box.localToGlobal(Offset.zero)
                          : const Offset(100, 100);
                      onAddElement(pos);
                    },
                    borderRadius: BorderRadius.circular(6),
                    child: Container(
                      width: 28,
                      height: 28,
                      decoration: BoxDecoration(
                        color: isLight ? const Color(0xFFF3F4F6) : AppTheme.cardBg,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
                      ),
                      alignment: Alignment.center,
                      child: Icon(Icons.add, size: 14, color: isLight ? const Color(0xFF4B5563) : AppTheme.secondaryText),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildHighlightedText(BuildContext context, Set<String> highlightKeywords, {required bool isLight}) {
    final wordList = scene.words.isNotEmpty
        ? scene.words
        : scene.text.split(' ').map((t) => WordSchema()..text = t).toList();
    final normalTextColor = isLight ? const Color(0xFF111827) : AppTheme.primaryText;
    final peachBg = isLight
        ? const Color(0xFFFFEDD5)
        : AppTheme.accentOrange.withValues(alpha: 0.25);
    final orangeText = isLight ? const Color(0xFFC2410C) : AppTheme.accentOrange;

    return Wrap(
      spacing: 4,
      runSpacing: 4,
      children: wordList.map((wordItem) {
        final rawText = (wordItem.text ?? '').trim();
        if (rawText.isEmpty) return const SizedBox.shrink();

        final clean = rawText.toLowerCase().replaceAll(RegExp(r'[^\p{L}\p{N}]', unicode: true), '');
        final isHigh = (wordItem.className != null && wordItem.className!.isNotEmpty) ||
            highlightKeywords.contains(clean);

        return Builder(
          builder: (wordCtx) => InkWell(
            onTap: () {
              if (clean.isEmpty) return;
              final box = wordCtx.findRenderObject() as RenderBox?;
              final pos = box != null
                  ? box.localToGlobal(Offset.zero)
                  : const Offset(100, 100);

              showMenu<String>(
                context: context,
                position: RelativeRect.fromLTRB(
                  pos.dx,
                  pos.dy + 24,
                  pos.dx + 160,
                  pos.dy + 80,
                ),
                color: isLight ? Colors.white : AppTheme.cardBgElevated,
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(10),
                  side: BorderSide(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
                ),
                items: [
                  PopupMenuItem<String>(
                    value: 'split',
                    height: 36,
                    child: Row(
                      children: [
                        Icon(Icons.content_cut, size: 14, color: AppTheme.accentOrange),
                        const SizedBox(width: 8),
                        Text(
                          'Split into new scene',
                          style: TextStyle(
                            fontSize: 11.5,
                            color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText,
                          ),
                        ),
                      ],
                    ),
                  ),
                  const PopupMenuDivider(height: 1),
                  PopupMenuItem<String>(
                    value: 'video',
                    height: 36,
                    child: Row(
                      children: [
                        Icon(Icons.movie_creation_outlined,
                            size: 14,
                            color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText),
                        const SizedBox(width: 8),
                        Text(
                          'Search B-roll',
                          style: TextStyle(
                            fontSize: 11.5,
                            color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText,
                          ),
                        ),
                      ],
                    ),
                  ),
                  PopupMenuItem<String>(
                    value: 'gif',
                    height: 36,
                    child: Row(
                      children: [
                        Icon(Icons.gif_box_outlined,
                            size: 14,
                            color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText),
                        const SizedBox(width: 8),
                        Text(
                          'Search GIF',
                          style: TextStyle(
                            fontSize: 11.5,
                            color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText,
                          ),
                        ),
                      ],
                    ),
                  ),
                  PopupMenuItem<String>(
                    value: 'image',
                    height: 36,
                    child: Row(
                      children: [
                        Icon(Icons.image_outlined,
                            size: 14,
                            color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText),
                        const SizedBox(width: 8),
                        Text(
                          'Search Image',
                          style: TextStyle(
                            fontSize: 11.5,
                            color: isLight ? const Color(0xFF1F2937) : AppTheme.primaryText,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ).then((val) {
                if (val == null) return;
                if (val == 'split') {
                  final wordId = wordItem.wordId;
                  if (wordId != null && wordId.isNotEmpty) {
                    onSplitScene?.call(wordId);
                  }
                } else {
                  onWordSearch(clean, val);
                }
              });
            },
            borderRadius: BorderRadius.circular(3),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 3, vertical: 1.5),
              decoration: BoxDecoration(
                color: isHigh ? peachBg : Colors.transparent,
                borderRadius: BorderRadius.circular(3),
              ),
              child: Text(
                rawText,
                style: TextStyle(
                  fontSize: 12.5,
                  fontWeight: isHigh ? FontWeight.w700 : FontWeight.w500,
                  color: isHigh ? orangeText : normalTextColor,
                ),
              ),
            ),
          ),
        );
      }).toList(),
    );
  }
}
