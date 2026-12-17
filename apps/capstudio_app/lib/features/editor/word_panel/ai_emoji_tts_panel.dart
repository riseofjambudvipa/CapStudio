// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — AI Semantic Emoji & Offline TTS Viseme Lip-Sync Panel
// Module:      apps/capstudio_app/lib/features/editor/word_panel/ai_emoji_tts_panel.dart
// Purpose:     Interactive zero-overflow UI panel connecting WordPanelScreen
//              to live Rust `capstudio_semantic_emoji_json` (Hinglish + Tier-2
//              semantic cosine emoji matching + 1-tap Auto-Attach) and
//              `capstudio_tts_viseme_json` (Permissive G2P + 60fps Preston-Blair
//              viseme lip-sync under <150 MiB Zero-GPL RAM cap).
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../../core/ffi/capstudio_engine_service.dart';
import '../editor_studio_controller.dart';
import 'ai_emoji_tts_ffi_bridge.dart';

/// Compact, responsive panel for live Rust Semantic Emoji & 60fps TTS Visemes.
class AiEmojiTtsPanel extends StatefulWidget {
  /// Creates an [AiEmojiTtsPanel] bound to [controller] and optional [engineService].
  const AiEmojiTtsPanel({
    super.key,
    required this.controller,
    this.engineService,
    this.isMicro = false,
  });

  final EditorStudioController controller;
  final CapStudioEngineService? engineService;
  final bool isMicro;

  @override
  State<AiEmojiTtsPanel> createState() => _AiEmojiTtsPanelState();
}

class _AiEmojiTtsPanelState extends State<AiEmojiTtsPanel> {
  late SemanticEmojiFfiResult _emojiResult;
  late TtsVisemeFfiResult _ttsResult;
  String _ttsLanguage = 'hinglish';
  int _ttsDurationMs = 1500;
  String _attachStatus = '';

  String get _captionText {
    final String joined = widget.controller.words
        .map((CaptionWord w) => w.text)
        .join(' ')
        .trim();
    return joined.isEmpty ? 'Bhai paisa vasool studio video' : joined;
  }

  @override
  void initState() {
    super.initState();
    _emojiResult = AiEmojiTtsFfiBridge.matchCaptionEmoji(
      widget.engineService,
      caption: _captionText,
    );
    _ttsResult = AiEmojiTtsFfiBridge.generateTtsVisemes(
      widget.engineService,
      text: _captionText,
      language: _ttsLanguage,
      totalDurationMs: _ttsDurationMs,
    );
  }

  void _runSemanticEmoji() {
    setState(() {
      _emojiResult = AiEmojiTtsFfiBridge.matchCaptionEmoji(
        widget.engineService,
        caption: _captionText,
      );
      _attachStatus = '';
    });
  }

  void _autoAttachEmojis() {
    final SemanticEmojiFfiResult result = AiEmojiTtsFfiBridge.matchCaptionEmoji(
      widget.engineService,
      caption: _captionText,
      limit: 4,
    );
    int attached = 0;
    final List<CaptionWord> words = widget.controller.words;
    if (result.hits.isNotEmpty && words.isNotEmpty) {
      for (int i = 0; i < words.length && i < result.hits.length; i++) {
        widget.controller.updateWord(words[i].id, emoji: result.hits[i].emoji);
        attached++;
      }
    }
    setState(() {
      _emojiResult = result;
      _attachStatus = attached > 0
          ? 'Auto-attached $attached Rust-matched emojis.'
          : 'No emojis attached.';
    });
  }

  void _runTtsVisemes() {
    setState(() {
      _ttsResult = AiEmojiTtsFfiBridge.generateTtsVisemes(
        widget.engineService,
        text: _captionText,
        language: _ttsLanguage,
        totalDurationMs: _ttsDurationMs,
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    final ThemeData theme = Theme.of(context);
    final bool liveFfi = _emojiResult.usedLiveFfi || _ttsResult.usedLiveFfi;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _buildEmojiCard(theme, liveFfi: liveFfi),
        SizedBox(height: widget.isMicro ? 6 : 10),
        _buildTtsVisemeCard(theme),
      ],
    );
  }

  Widget _buildEmojiCard(ThemeData theme, {required bool liveFfi}) {
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(widget.isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Wrap(
              spacing: 6,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  widget.isMicro ? 'AI Emoji' : 'Semantic Emoji Matcher',
                  style: widget.isMicro
                      ? theme.textTheme.labelMedium
                      : theme.textTheme.titleSmall,
                ),
                Container(
                  key: const ValueKey<String>('ai_emoji_ffi_badge'),
                  padding: const EdgeInsets.symmetric(
                    horizontal: 6,
                    vertical: 2,
                  ),
                  decoration: BoxDecoration(
                    color: liveFfi
                        ? theme.colorScheme.primaryContainer
                        : theme.colorScheme.surfaceContainerHighest,
                    borderRadius: BorderRadius.circular(10),
                  ),
                  child: Text(
                    liveFfi ? 'Rust FFI' : 'Offline',
                    style: theme.textTheme.labelSmall,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 4),
            Text(
              _emojiResult.statusLabel,
              key: const ValueKey<String>('ai_emoji_ffi_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
            if (_emojiResult.hits.isNotEmpty) ...<Widget>[
              const SizedBox(height: 6),
              Wrap(
                spacing: 4,
                runSpacing: 4,
                children: _emojiResult.hits
                    .map(
                      (SemanticEmojiHit h) => Chip(
                        visualDensity: VisualDensity.compact,
                        materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                        label: Text(
                          widget.isMicro
                              ? h.emoji
                              : '${h.emoji} ${h.shortcode}',
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                    )
                    .toList(growable: false),
              ),
            ],
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                OutlinedButton(
                  key: const ValueKey<String>('ai_emoji_match_btn'),
                  onPressed: _runSemanticEmoji,
                  child: Text(widget.isMicro ? 'Match' : 'Match Caption'),
                ),
                FilledButton.tonal(
                  key: const ValueKey<String>('ai_emoji_auto_attach_btn'),
                  onPressed: _autoAttachEmojis,
                  child: Text(widget.isMicro ? 'Attach' : 'Auto-Attach Emojis'),
                ),
              ],
            ),
            if (_attachStatus.isNotEmpty) ...<Widget>[
              const SizedBox(height: 4),
              Text(
                _attachStatus,
                key: const ValueKey<String>('ai_emoji_attach_status'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _buildTtsVisemeCard(ThemeData theme) {
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(widget.isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(
              widget.isMicro ? 'TTS Lip-Sync' : 'Offline G2P & 60fps Visemes',
              style: widget.isMicro
                  ? theme.textTheme.labelMedium
                  : theme.textTheme.titleSmall,
            ),
            const SizedBox(height: 4),
            Text(
              _ttsResult.statusLabel,
              key: const ValueKey<String>('tts_viseme_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final String lang in const <String>[
                  'hinglish',
                  'en',
                  'auto',
                ])
                  ChoiceChip(
                    key: ValueKey<String>('tts_lang_$lang'),
                    visualDensity: VisualDensity.compact,
                    label: Text(lang.toUpperCase()),
                    selected: _ttsLanguage == lang,
                    onSelected: (_) {
                      _ttsLanguage = lang;
                      _runTtsVisemes();
                    },
                  ),
                ChoiceChip(
                  key: const ValueKey<String>('tts_dur_3000'),
                  visualDensity: VisualDensity.compact,
                  label: Text(_ttsDurationMs == 1500 ? '1.5s' : '3.0s'),
                  selected: _ttsDurationMs == 3000,
                  onSelected: (_) {
                    _ttsDurationMs = _ttsDurationMs == 1500 ? 3000 : 1500;
                    _runTtsVisemes();
                  },
                ),
              ],
            ),
            const SizedBox(height: 6),
            FilledButton.tonal(
              key: const ValueKey<String>('tts_viseme_run_btn'),
              onPressed: _runTtsVisemes,
              child: Text(widget.isMicro ? 'Visemes' : 'Generate 60fps Visemes'),
            ),
            if (_ttsResult.visemes.isNotEmpty) ...<Widget>[
              const SizedBox(height: 6),
              Wrap(
                spacing: 4,
                runSpacing: 4,
                children: _ttsResult.visemes
                    .take(widget.isMicro ? 4 : 8)
                    .map(
                      (VisemeFrameSample v) => Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 6,
                          vertical: 2,
                        ),
                        decoration: BoxDecoration(
                          color: theme.colorScheme.secondaryContainer,
                          borderRadius: BorderRadius.circular(8),
                        ),
                        child: Text(
                          '${v.viseme} ${v.timestampMs}ms',
                          style: theme.textTheme.labelSmall,
                        ),
                      ),
                    )
                    .toList(growable: false),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
