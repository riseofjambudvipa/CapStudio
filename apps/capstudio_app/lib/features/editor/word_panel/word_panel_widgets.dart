// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Word Panel Modular UI Cards & Dialogs
// Module:      apps/capstudio_app/lib/features/editor/word_panel/word_panel_widgets.dart
// Purpose:     Zero-overflow cards for Transcription Quality, Auto-Fill Sounds
//              bar, AI Custom Emoji dialog, and YouTube Chapter Generator.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import 'word_panel_engine.dart';

/// Displays real-time transcription timing, pacing, and audio cue quality metrics.
class TranscriptionQualityCard extends StatelessWidget {
  /// Creates a transcription quality card.
  const TranscriptionQualityCard({
    super.key,
    required this.report,
    required this.isMicro,
  });

  final TranscriptionQualityReport report;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;
    return Card(
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              spacing: 8,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  isMicro ? 'Quality' : 'Transcription Quality',
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                Chip(
                  label: Text('${report.score}/100 · ${report.gradeLabel}'),
                  backgroundColor: colors.primaryContainer,
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                Chip(label: Text('${report.wordCount} words')),
                Chip(label: Text('${report.wordsPerMinute} WPM')),
                Chip(label: Text('Emoji ${report.emojiCoveragePercent}%')),
                Chip(label: Text('SFX ${report.sfxCoveragePercent}%')),
                if (report.overlapCount > 0)
                  Chip(label: Text('${report.overlapCount} overlaps')),
              ],
            ),
            const SizedBox(height: 8),
            for (final String hint in report.hints)
              Padding(
                padding: const EdgeInsets.only(bottom: 2),
                child: Text(
                  '• $hint',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// Interactive Auto-Fill Sounds bar with preset selection and density slider.
class AutoFillSoundsBar extends StatelessWidget {
  /// Creates an Auto-Fill Sounds control bar.
  const AutoFillSoundsBar({
    super.key,
    required this.selectedPreset,
    required this.density,
    required this.isMicro,
    required this.onPresetChanged,
    required this.onDensityChanged,
    required this.onApply,
    required this.onClear,
  });

  final AutoFillSfxPreset selectedPreset;
  final double density;
  final bool isMicro;
  final ValueChanged<AutoFillSfxPreset> onPresetChanged;
  final ValueChanged<double> onDensityChanged;
  final VoidCallback onApply;
  final VoidCallback onClear;

  @override
  Widget build(BuildContext context) {
    return Card(
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              isMicro ? 'Auto-SFX' : 'Auto-Fill Sounds Bar',
              style: Theme.of(context).textTheme.titleSmall,
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: AutoFillSfxPreset.values.map((AutoFillSfxPreset p) {
                return ChoiceChip(
                  label: Text(AutoFillSoundsPlanner.labelFor(p)),
                  selected: p == selectedPreset,
                  onSelected: (_) => onPresetChanged(p),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Text(
              'Density: ${(density * 100).round()}%',
              style: Theme.of(context).textTheme.bodySmall,
            ),
            Slider(
              value: density.clamp(0.25, 1.0),
              min: 0.25,
              max: 1.0,
              divisions: 3,
              semanticFormatterCallback: (double v) => '${(v * 100).round()} percent SFX density',
              onChanged: onDensityChanged,
            ),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                FilledButton(
                  onPressed: onApply,
                  child: const Text('Apply Auto-SFX'),
                ),
                OutlinedButton(
                  onPressed: onClear,
                  child: const Text('Clear SFX'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Interactive YouTube Chapter Generator card with timestamp preview.
class ChapterGeneratorCard extends StatelessWidget {
  /// Creates a Chapter Generator card.
  const ChapterGeneratorCard({
    super.key,
    required this.chapters,
    required this.minChapterSeconds,
    required this.isMicro,
    required this.onMinDurationChanged,
    required this.onRegenerate,
    required this.onRemoveChapter,
  });

  final List<ChapterMarker> chapters;
  final int minChapterSeconds;
  final bool isMicro;
  final ValueChanged<int> onMinDurationChanged;
  final VoidCallback onRegenerate;
  final ValueChanged<String> onRemoveChapter;

  @override
  Widget build(BuildContext context) {
    final String ytBlock = ChapterMarker.formatForYouTube(chapters);
    return Card(
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              spacing: 8,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  isMicro ? 'Chapters' : 'YouTube Chapter Generator',
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                Chip(label: Text('${chapters.length} chapters')),
                FilledButton.tonal(
                  onPressed: onRegenerate,
                  child: const Text('Generate'),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: <int>[10, 15, 30].map((int sec) {
                return ChoiceChip(
                  label: Text('Min ${sec}s'),
                  selected: minChapterSeconds == sec,
                  onSelected: (_) => onMinDurationChanged(sec),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 8),
            if (chapters.isEmpty)
              Text(
                'No chapters generated yet.',
                style: Theme.of(context).textTheme.bodySmall,
              )
            else ...<Widget>[
              for (final ChapterMarker ch in chapters)
                Padding(
                  padding: const EdgeInsets.only(bottom: 4),
                  child: Wrap(
                    spacing: 6,
                    runSpacing: 2,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: <Widget>[
                      Chip(label: Text(ch.timestamp)),
                      Text(
                        ch.title,
                        style: Theme.of(context).textTheme.bodyMedium,
                      ),
                      if (ch.startMs > 0)
                        TextButton(
                          onPressed: () => onRemoveChapter(ch.id),
                          child: const Text('Remove'),
                        ),
                    ],
                  ),
                ),
              const SizedBox(height: 6),
              Container(
                padding: const EdgeInsets.all(8),
                decoration: BoxDecoration(
                  color: Theme.of(context).colorScheme.surfaceContainerHighest,
                  borderRadius: BorderRadius.circular(8),
                ),
                child: SelectableText(
                  ytBlock,
                  style: Theme.of(context).textTheme.bodySmall,
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// Opens the AI Custom Emoji dialog and returns the chosen emoji symbol.
Future<String?> showAiCustomEmojiDialog(
  BuildContext context, {
  required String wordText,
  required String currentEmoji,
}) {
  return showDialog<String>(
    context: context,
    builder: (BuildContext ctx) {
      return _AiCustomEmojiDialog(
        wordText: wordText,
        currentEmoji: currentEmoji,
      );
    },
  );
}

class _AiCustomEmojiDialog extends StatefulWidget {
  const _AiCustomEmojiDialog({
    required this.wordText,
    required this.currentEmoji,
  });

  final String wordText;
  final String currentEmoji;

  @override
  State<_AiCustomEmojiDialog> createState() => _AiCustomEmojiDialogState();
}

class _AiCustomEmojiDialogState extends State<_AiCustomEmojiDialog> {
  final TextEditingController _promptController = TextEditingController();
  String _query = '';

  @override
  void dispose() {
    _promptController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final List<CustomEmojiOption> results = CustomEmojiCatalog.search(_query);
    return AlertDialog(
      title: Text('AI Custom Emoji · "${widget.wordText}"'),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            TextField(
              controller: _promptController,
              decoration: const InputDecoration(
                labelText: 'Search or AI prompt (English / Hindi)',
                hintText: 'e.g. rocket, aag, money, magic...',
              ),
              onChanged: (String v) => setState(() => _query = v),
            ),
            const SizedBox(height: 10),
            FilledButton.tonal(
              onPressed: () {
                final CustomEmojiOption generated =
                    CustomEmojiCatalog.synthesizeFromPrompt(
                  _promptController.text.isEmpty
                      ? widget.wordText
                      : _promptController.text,
                );
                Navigator.of(context).pop(generated.symbol);
              },
              child: const Text('Synthesize AI Custom Emoji'),
            ),
            const SizedBox(height: 10),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: results.map((CustomEmojiOption opt) {
                return ActionChip(
                  label: Text('${opt.symbol} ${opt.label}'),
                  onPressed: () => Navigator.of(context).pop(opt.symbol),
                );
              }).toList(growable: false),
            ),
          ],
        ),
      ),
      actions: <Widget>[
        if (widget.currentEmoji.isNotEmpty)
          TextButton(
            onPressed: () => Navigator.of(context).pop(''),
            child: const Text('Clear Emoji'),
          ),
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Close'),
        ),
      ],
    );
  }
}
