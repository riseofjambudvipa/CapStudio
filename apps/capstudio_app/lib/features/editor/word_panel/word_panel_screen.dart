// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Word Panel Workspace Screen
// Module:      apps/capstudio_app/lib/features/editor/word_panel/word_panel_screen.dart
// Purpose:     Complete Chunk & Word-Level Caption CRUD editor composing
//              v1.0-parity ChunkCaptionCards, TransitionBadges, 5-Pack Emoji
//              Picker, Transcription Quality cards, Auto-Fill Sounds bar,
//              AI Custom Emoji dialog, YouTube Chapter Generator, Dual-Language
//              Teleprompter, and Ripple Filler Cut / Find & Replace dialog.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../../core/ffi/capstudio_engine_service.dart';
import '../../../core/theme/studio_glass.dart';
import '../dual_lang_teleprompter.dart';
import '../editor_studio_controller.dart';
import '../transcription_panel.dart';
import 'ai_emoji_tts_panel.dart';
import 'caption_chunk_engine.dart';
import 'chunk_caption_card.dart';
import 'emoji_pack_picker_dialog.dart';
import 'filler_find_replace.dart';
import 'transition_badge.dart';
import 'word_panel_engine.dart';
import 'word_panel_search_bar.dart';
import 'word_panel_widgets.dart';

part 'word_panel_word_crud_card.dart';

/// Sub-view filter for compact / micro-screen navigation in [WordPanelScreen].
enum WordPanelSection { words, quality, autoSfx, chapters, teleprompter, transcribe, aiVoiceEmoji }

/// Complete Word Panel workspace for chunk & word-level caption editing.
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

  final Map<String, String> _speakerByWordId = <String, String>{};
  final Map<int, String> _transitionByChunk = <int, String>{};
  final Set<int> _hiddenChunks = <int>{};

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

  void _applyMagicEmojis() {
    int updated = 0;
    for (final CaptionWord w in _controller.words) {
      if (w.emoji.trim().isEmpty) {
        final CustomEmojiOption pick = CustomEmojiCatalog.synthesizeFromPrompt(w.text);
        _controller.updateWord(w.id, emoji: pick.symbol);
        updated++;
      }
    }
    setState(() {
      _statusBanner = updated > 0
          ? 'Magic Emojis added to $updated words.'
          : 'All caption words already have emojis.';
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

  Future<void> _pickPackEmoji(CaptionWord word) async {
    final String? chosen = await showEmojiPackPickerDialog(context);
    if (chosen != null && mounted) {
      _controller.updateWord(word.id, emoji: chosen);
      setState(() {
        _statusBanner = 'Attached $chosen to "${word.text}" (5-Pack Picker).';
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
                              WordPanelSearchBar(
                                key: const ValueKey<String>('word_panel_search_bar'),
                                controller: _controller,
                                isMicro: false,
                                onMutated: (String msg) => setState(() {
                                  _statusBanner = msg;
                                  _regenerateChapters();
                                }),
                              ),
                              const SizedBox(height: 8),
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
                    WordPanelSearchBar(
                      key: const ValueKey<String>('word_panel_search_bar'),
                      controller: _controller,
                      isMicro: isMicro,
                      onMutated: (String msg) => setState(() {
                        _statusBanner = msg;
                        _regenerateChapters();
                      }),
                    ),
                    const SizedBox(height: 8),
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
    return Wrap(
      spacing: 6,
      runSpacing: 6,
      children: chips,
    );
  }

  void _updateState(VoidCallback fn) => setState(fn);
}
