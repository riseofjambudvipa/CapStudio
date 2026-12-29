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
    final List<CaptionChunk> chunks = CaptionChunkEngine.buildChunks(
      _controller.words,
      speakerByWordId: _speakerByWordId,
      transitionByChunkIndex: _transitionByChunk,
      hiddenChunkIndices: _hiddenChunks,
    );
    final int activeChunk =
        CaptionChunkEngine.activeChunkIndex(chunks, _controller.playheadMs);
    final String? activeWordId = _controller.activeWord?.id;
    final Color amber = StudioTokens.accentAmber;

    return Card(
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            // v1.0 CAPTION LIST header + Hook Title / Translate / STT pills
            Wrap(
              spacing: 8,
              runSpacing: 6,
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text(
                      isMicro ? 'CAPTIONS' : 'CAPTION LIST',
                      style: const TextStyle(
                        color: StudioTokens.textPrimary,
                        fontSize: 12,
                        fontWeight: FontWeight.w900,
                        letterSpacing: 0.8,
                      ),
                    ),
                    Text(
                      '${chunks.length} lines · ${_controller.words.length} words',
                      style: const TextStyle(
                        color: StudioTokens.textMuted,
                        fontSize: 10.5,
                      ),
                    ),
                  ],
                ),
                if (!isMicro)
                  Wrap(
                    spacing: 6,
                    runSpacing: 6,
                    children: <Widget>[
                      _miniActionPill(
                        key: const ValueKey<String>('caption_list_hook_title_btn'),
                        icon: Icons.auto_awesome_rounded,
                        label: 'Hook Title',
                        accent: amber,
                        onTap: () => _updateState(() {
                          _controller.addWord(text: '🔥 HOOK');
                          _regenerateChapters();
                          _statusBanner = 'Added Hook Title intro caption.';
                        }),
                      ),
                      _miniActionPill(
                        key: const ValueKey<String>('caption_list_translate_btn'),
                        icon: Icons.translate_rounded,
                        label: 'Translate',
                        accent: StudioTokens.textPrimary,
                        onTap: () => _updateState(
                          () => _section = WordPanelSection.teleprompter,
                        ),
                      ),
                      _miniActionPill(
                        key: const ValueKey<String>('caption_list_stt_btn'),
                        icon: Icons.mic_none_rounded,
                        label: 'STT',
                        accent: StudioTokens.accentCyan,
                        onTap: () => _updateState(
                          () => _section = WordPanelSection.transcribe,
                        ),
                      ),
                    ],
                  ),
              ],
            ),
            const SizedBox(height: 10),

            // Magic Emojis + Auto-fill sounds from emojis + Add Intro strip
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                _miniActionPill(
                  key: const ValueKey<String>('caption_list_magic_emojis_btn'),
                  icon: Icons.auto_fix_high_rounded,
                  label: isMicro ? 'Magic' : 'Magic Emojis',
                  accent: amber,
                  onTap: _applyMagicEmojis,
                ),
                _miniActionPill(
                  key: const ValueKey<String>('caption_list_autofill_sfx_btn'),
                  icon: Icons.volume_up_outlined,
                  label: isMicro ? 'SFX' : 'Auto-fill sounds from emojis',
                  accent: StudioTokens.textPrimary,
                  onTap: _applyAutoSfx,
                ),
                _miniActionPill(
                  key: const ValueKey<String>('caption_list_add_intro_btn'),
                  icon: Icons.add_rounded,
                  label: isMicro ? '+ Intro' : '+ Add Intro',
                  accent: StudioTokens.textSecondary,
                  onTap: () => _updateState(() {
                    _controller.addWord(text: 'Intro');
                    _regenerateChapters();
                  }),
                ),
              ],
            ),
            const SizedBox(height: 10),

            // Chunk cards + Inter-chunk TransitionBadges
            for (int i = 0; i < chunks.length; i++) ...<Widget>[
              ChunkCaptionCard(
                chunk: chunks[i],
                isActive: i == activeChunk,
                activeWordId: activeWordId,
                isMicro: isMicro,
                onSelectWord: (CaptionWord w) =>
                    _controller.setPlayheadMs(w.startMs),
                onSpeakerChanged: (String speaker) {
                  _updateState(() {
                    for (final CaptionWord w in chunks[i].words) {
                      _speakerByWordId[w.id] = speaker;
                    }
                    _statusBanner = 'Assigned $speaker to Chunk ${i + 1}.';
                  });
                },
                onOpenEmojiPackPicker: _pickPackEmoji,
                onOpenAiCustomEmoji: _pickCustomEmoji,
                onToggleVisibility: () {
                  _updateState(() {
                    if (!_hiddenChunks.remove(i)) {
                      _hiddenChunks.add(i);
                    }
                  });
                },
                onSplitChunk: () {
                  _controller.splitWord(chunks[i].words.first.id);
                  _updateState(_regenerateChapters);
                },
                onAddWord: () {
                  _controller.addWord(text: 'Next');
                  _updateState(_regenerateChapters);
                },
                onDuplicateChunk: () {
                  for (final CaptionWord w in chunks[i].words) {
                    _controller.addWord(text: w.text);
                  }
                  _updateState(_regenerateChapters);
                },
                onApplyChunkSfx: _applyAutoSfx,
                onDeleteChunk: () {
                  for (final CaptionWord w in chunks[i].words) {
                    _controller.deleteWord(w.id);
                  }
                  _updateState(_regenerateChapters);
                },
              ),
              if (i < chunks.length - 1)
                TransitionBadge(
                  chunkIndex: i,
                  transitionId: chunks[i].transitionId,
                  onChanged: (ChunkTransitionOption opt) {
                    _updateState(() {
                      _transitionByChunk[i] = opt.id;
                      _statusBanner =
                          'Transition after Chunk ${i + 1} set to ${opt.label}.';
                    });
                  },
                ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _miniActionPill({
    required Key key,
    required IconData icon,
    required String label,
    required Color accent,
    required VoidCallback onTap,
  }) {
    return InkWell(
      key: key,
      onTap: onTap,
      borderRadius: BorderRadius.circular(7),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
        decoration: BoxDecoration(
          color: accent.withValues(alpha: 0.1),
          borderRadius: BorderRadius.circular(7),
          border: Border.all(color: accent.withValues(alpha: 0.35), width: 0.8),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Icon(icon, size: 12.5, color: accent),
            const SizedBox(width: 4),
            Flexible(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: accent,
                  fontSize: 10.5,
                  fontWeight: FontWeight.w700,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
