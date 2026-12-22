// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'word_panel_screen.dart';

extension _WordPanelWordCrudX on _WordPanelScreenState {
  Widget _buildCompactBody(
    BuildContext context,
    TranscriptionQualityReport quality, {
    required bool isMicro,
  }) {
    switch (_section) {
      case WordPanelSection.words:
        return _buildWordCrudCard(context, isMicro: isMicro);
      case WordPanelSection.quality:
        return TranscriptionQualityCard(report: quality, isMicro: isMicro);
      case WordPanelSection.autoSfx:
        return AutoFillSoundsBar(
          selectedPreset: _sfxPreset,
          density: _sfxDensity,
          isMicro: isMicro,
          onPresetChanged: (AutoFillSfxPreset p) =>
              _updateState(() => _sfxPreset = p),
          onDensityChanged: (double d) => _updateState(() => _sfxDensity = d),
          onApply: _applyAutoSfx,
          onClear: _clearAllSfx,
        );
      case WordPanelSection.chapters:
        return ChapterGeneratorCard(
          chapters: _chapters,
          minChapterSeconds: _minChapterSeconds,
          isMicro: isMicro,
          onMinDurationChanged: (int s) {
            _updateState(() {
              _minChapterSeconds = s;
              _regenerateChapters();
            });
          },
          onRegenerate: () => _updateState(_regenerateChapters),
          onRemoveChapter: (String id) {
            _updateState(() {
              _chapters = _chapters
                  .where((ChapterMarker c) => c.id != id)
                  .toList(growable: false);
            });
          },
        );
      case WordPanelSection.teleprompter:
        return _buildDualTeleprompterBox(isMicro: isMicro);
      case WordPanelSection.transcribe:
        return TranscriptionPanel(
          engineService: widget.engineService,
          onRetranscribe: (TranscriptionPlanSummary s) =>
              _updateState(() => _statusBanner = s.statusMessage),
        );
      case WordPanelSection.aiVoiceEmoji:
        return AiEmojiTtsPanel(
          controller: _controller,
          engineService: widget.engineService,
          isMicro: isMicro,
        );
    }
  }

  Widget _buildWordCrudCard(BuildContext context, {required bool isMicro}) {
    return Card(
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              'Caption Words (${_controller.words.length})',
              style: Theme.of(context).textTheme.titleSmall,
            ),
            const SizedBox(height: 8),
            for (final CaptionWord w in _controller.words)
              Padding(
                padding: const EdgeInsets.only(bottom: 6),
                child: DecoratedBox(
                  decoration: BoxDecoration(
                    border: Border.all(
                      color: Theme.of(context).colorScheme.outlineVariant,
                    ),
                    borderRadius: BorderRadius.circular(8),
                  ),
                  child: Padding(
                    padding: EdgeInsets.all(isMicro ? 6 : 10),
                    child: Wrap(
                      spacing: 6,
                      runSpacing: 4,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: <Widget>[
                        Text(
                          w.emoji.isEmpty ? w.text : '${w.emoji} ${w.text}',
                          style: Theme.of(context).textTheme.titleSmall,
                        ),
                        Text(
                          '${w.startMs}-${w.endMs}ms',
                          style: Theme.of(context).textTheme.bodySmall,
                        ),
                        if (w.sfx.isNotEmpty) Chip(label: Text(w.sfx)),
                        TextButton(
                          onPressed: () => _pickCustomEmoji(w),
                          child: const Text('Emoji'),
                        ),
                        TextButton(
                          onPressed: () => _controller.splitWord(w.id),
                          child: const Text('Split'),
                        ),
                        TextButton(
                          onPressed: () {
                            _controller.deleteWord(w.id);
                            _updateState(_regenerateChapters);
                          },
                          child: const Text('Del'),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}
