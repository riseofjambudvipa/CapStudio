// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Word Panel Workspace Screen
// Module:      apps/capstudio_app/lib/features/editor/word_panel/word_panel_screen.dart
// Purpose:     Complete Word-Level Caption CRUD editor composing Transcription
//              Quality cards, Auto-Fill Sounds bar, AI Custom Emoji dialog,
//              YouTube Chapter Generator, Dual-Language Teleprompter, and
//              Ripple Filler Cut / Find & Replace dialog.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../../core/ffi/capstudio_engine_service.dart';
import '../dual_lang_teleprompter.dart';
import '../editor_studio_controller.dart';
import '../transcription_panel.dart';
import 'ai_emoji_tts_panel.dart';
import 'filler_find_replace.dart';
import 'word_panel_engine.dart';
import 'word_panel_widgets.dart';

/// Sub-view filter for compact / micro-screen navigation in [WordPanelScreen].
enum WordPanelSection { words, quality, autoSfx, chapters, teleprompter, transcribe, aiVoiceEmoji }

/// Complete Word Panel workspace for word-level caption editing and enrichment.
class WordPanelScreen extends StatefulWidget {
  /// Creates a [WordPanelScreen], optionally sharing an [EditorStudioController].
  const WordPanelScreen({super.key, this.controller, this.engineService});

  final EditorStudioController? controller;
  final CapStudioEngineService? engineService;

  @override
  State<WordPanelScreen> createState() => _WordPanelScreenState();
}

class _WordPanelScreenState extends State<WordPanelScreen> {
  late final EditorStudioController _controller;
  late final bool _ownsController;
  late final DualLanguageCaptionController _dualCaptionController;
  late final VoiceTeleprompterController _teleprompterController;

  WordPanelSection _section = WordPanelSection.words;
  AutoFillSfxPreset _sfxPreset = AutoFillSfxPreset.viralPop;
  double _sfxDensity = 1.0;
  int _minChapterSeconds = 10;
  List<ChapterMarker> _chapters = const <ChapterMarker>[];
  String _statusBanner = '';

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? EditorStudioController();
    _dualCaptionController = DualLanguageCaptionController();
    _teleprompterController = VoiceTeleprompterController();
    _regenerateChapters();
  }

  @override
  void dispose() {
    _dualCaptionController.dispose();
    _teleprompterController.dispose();
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  void _regenerateChapters() {
    _chapters = ChapterGenerator.generate(
      _controller.words,
      minChapterMs: _minChapterSeconds * 1000,
    );
  }

  void _applyAutoSfx() {
    final Map<String, String> plan = AutoFillSoundsPlanner.planForWords(
      _controller.words,
      preset: _sfxPreset,
      density: _sfxDensity,
    );
    int assigned = 0;
    for (final CaptionWord w in _controller.words) {
      final String cue = plan[w.id] ?? '';
      if (cue.isNotEmpty) {
        assigned++;
      }
      _controller.updateWord(w.id, sfx: cue);
    }
    setState(() {
      _statusBanner =
          'Applied ${AutoFillSoundsPlanner.labelFor(_sfxPreset)} to $assigned words.';
    });
  }

  void _clearAllSfx() {
    for (final CaptionWord w in _controller.words) {
      _controller.updateWord(w.id, sfx: '');
    }
    setState(() => _statusBanner = 'Cleared all caption SFX cues.');
  }

  Future<void> _pickCustomEmoji(CaptionWord word) async {
    final String? chosen = await showAiCustomEmojiDialog(
      context,
      wordText: word.text,
      currentEmoji: word.emoji,
    );
    if (chosen != null && mounted) {
      _controller.updateWord(word.id, emoji: chosen);
      setState(() {
        _statusBanner = chosen.isEmpty
            ? 'Removed emoji from "${word.text}".'
            : 'Attached $chosen to "${word.text}".';
      });
    }
  }

  Future<void> _openFillerFindReplace() async {
    await showDialog<void>(
      context: context,
      builder: (BuildContext _) => FillerFindReplaceDialog(
        controller: _controller,
      ),
    );
    if (mounted) {
      setState(_regenerateChapters);
    }
  }

  Widget _buildDualTeleprompterBox({required bool isMicro}) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(12),
      child: SizedBox(
        height: isMicro ? 180 : 340,
        child: DualLangTeleprompterPanel(
          key: const ValueKey<String>('word_panel_dual_teleprompter'),
          captionController: _dualCaptionController,
          teleprompterController: _teleprompterController,
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: _controller,
      builder: (BuildContext context, _) {
        final TranscriptionQualityReport quality =
            TranscriptionQualityAnalyzer.analyze(_controller.words);
        return LayoutBuilder(
          builder: (BuildContext context, BoxConstraints constraints) {
            final bool isMicro = constraints.maxWidth < 260;
            final bool isWide = constraints.maxWidth >= 900;
            return SingleChildScrollView(
              padding: EdgeInsets.all(isMicro ? 6 : 16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildHeader(context, isMicro: isMicro),
                  if (_statusBanner.isNotEmpty) ...<Widget>[
                    const SizedBox(height: 6),
                    Text(
                      _statusBanner,
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                  ],
                  const SizedBox(height: 10),
                  if (isWide)
                    Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Expanded(
                          flex: 3,
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: <Widget>[
                              _buildWordCrudCard(context, isMicro: false),
                              const SizedBox(height: 10),
                              _buildDualTeleprompterBox(isMicro: false),
                            ],
                          ),
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          flex: 2,
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: <Widget>[
                              TranscriptionQualityCard(
                                report: quality,
                                isMicro: false,
                              ),
                              const SizedBox(height: 10),
                              AutoFillSoundsBar(
                                selectedPreset: _sfxPreset,
                                density: _sfxDensity,
                                isMicro: false,
                                onPresetChanged: (AutoFillSfxPreset p) =>
                                    setState(() => _sfxPreset = p),
                                onDensityChanged: (double d) =>
                                    setState(() => _sfxDensity = d),
                                onApply: _applyAutoSfx,
                                onClear: _clearAllSfx,
                              ),
                              const SizedBox(height: 10),
                              AiEmojiTtsPanel(
                                controller: _controller,
                                engineService: widget.engineService,
                              ),
                              const SizedBox(height: 10),
                              ChapterGeneratorCard(
                                chapters: _chapters,
                                minChapterSeconds: _minChapterSeconds,
                                isMicro: false,
                                onMinDurationChanged: (int s) {
                                  setState(() {
                                    _minChapterSeconds = s;
                                    _regenerateChapters();
                                  });
                                },
                                onRegenerate: () =>
                                    setState(_regenerateChapters),
                                onRemoveChapter: (String id) {
                                  setState(() {
                                    _chapters = _chapters
                                        .where((ChapterMarker c) => c.id != id)
                                        .toList(growable: false);
                                  });
                                },
                              ),
                            ],
                          ),
                        ),
                      ],
                    )
                  else ...<Widget>[
                    _buildSectionSwitcher(isMicro: isMicro),
                    const SizedBox(height: 8),
                    _buildCompactBody(context, quality, isMicro: isMicro),
                  ],
                ],
              ),
            );
          },
        );
      },
    );
  }

  Widget _buildHeader(BuildContext context, {required bool isMicro}) {
    return Wrap(
      spacing: 8,
      runSpacing: 4,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Text(
          isMicro ? 'Words' : 'Word Panel & Chapter Studio',
          style: isMicro
              ? Theme.of(context).textTheme.titleSmall
              : Theme.of(context).textTheme.headlineSmall,
        ),
        FilledButton.tonal(
          onPressed: () {
            _controller.addWord(text: 'Next');
            setState(_regenerateChapters);
          },
          child: const Text('+ Word'),
        ),
        OutlinedButton(
          key: const ValueKey<String>('word_panel_filler_find_replace_btn'),
          onPressed: _openFillerFindReplace,
          child: Text(isMicro ? 'Find' : 'Filler & Replace'),
        ),
        OutlinedButton(
          onPressed: _controller.canUndo ? _controller.undo : null,
          child: const Text('Undo'),
        ),
        OutlinedButton(
          onPressed: _controller.canRedo ? _controller.redo : null,
          child: const Text('Redo'),
        ),
      ],
    );
  }

  Widget _buildSectionSwitcher({required bool isMicro}) {
    final List<Widget> chips = <Widget>[
      ChoiceChip(
        label: Text(isMicro ? 'Words' : 'Word CRUD'),
        selected: _section == WordPanelSection.words,
        onSelected: (_) => setState(() => _section = WordPanelSection.words),
      ),
      ChoiceChip(
        label: const Text('Quality'),
        selected: _section == WordPanelSection.quality,
        onSelected: (_) => setState(() => _section = WordPanelSection.quality),
      ),
      ChoiceChip(
        label: const Text('Auto-SFX'),
        selected: _section == WordPanelSection.autoSfx,
        onSelected: (_) => setState(() => _section = WordPanelSection.autoSfx),
      ),
      ChoiceChip(
        label: const Text('Chapters'),
        selected: _section == WordPanelSection.chapters,
        onSelected: (_) => setState(() => _section = WordPanelSection.chapters),
      ),
      ChoiceChip(
        key: const ValueKey<String>('word_panel_section_teleprompter'),
        label: Text(isMicro ? 'Dual' : 'Dual & Prompter'),
        selected: _section == WordPanelSection.teleprompter,
        onSelected: (_) =>
            setState(() => _section = WordPanelSection.teleprompter),
      ),
      ChoiceChip(
        key: const ValueKey<String>('word_panel_section_transcribe'),
        label: Text(isMicro ? 'STT' : 'Transcribe'),
        selected: _section == WordPanelSection.transcribe,
        onSelected: (_) =>
            setState(() => _section = WordPanelSection.transcribe),
      ),
      ChoiceChip(
        key: const ValueKey<String>('word_panel_section_ai_emoji_tts'),
        label: Text(isMicro ? 'AI' : 'Emoji & TTS'),
        selected: _section == WordPanelSection.aiVoiceEmoji,
        onSelected: (_) =>
            setState(() => _section = WordPanelSection.aiVoiceEmoji),
      ),
    ];
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: <Widget>[
          for (int i = 0; i < chips.length; i++) ...<Widget>[
            if (i > 0) const SizedBox(width: 6),
            chips[i],
          ],
        ],
      ),
    );
  }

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
              setState(() => _sfxPreset = p),
          onDensityChanged: (double d) => setState(() => _sfxDensity = d),
          onApply: _applyAutoSfx,
          onClear: _clearAllSfx,
        );
      case WordPanelSection.chapters:
        return ChapterGeneratorCard(
          chapters: _chapters,
          minChapterSeconds: _minChapterSeconds,
          isMicro: isMicro,
          onMinDurationChanged: (int s) {
            setState(() {
              _minChapterSeconds = s;
              _regenerateChapters();
            });
          },
          onRegenerate: () => setState(_regenerateChapters),
          onRemoveChapter: (String id) {
            setState(() {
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
              setState(() => _statusBanner = s.statusMessage),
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
                            setState(_regenerateChapters);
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
