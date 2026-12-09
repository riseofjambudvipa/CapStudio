import 'dart:async' show unawaited;
import 'dart:convert';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path/path.dart' as p;
import 'package:shared_preferences/shared_preferences.dart';
import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../core/database/schemas/project.dart';
import '../../../../../core/database/schemas/word.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/audio/audio_service.dart';
import '../../../../../core/settings/settings_service.dart';
import '../../../../../core/subtitle/srt_importer.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/utils/web_download_helper.dart';
import '../../../domain/caption_engine.dart';
import '../../../../exporter/data/subtitle_exporter.dart';
import '../../../../exporter/presentation/widgets/export_dialog_helper.dart';
import '../../controllers/editor_controller.dart';
import '../../controllers/editor_state.dart';
import 'style_panel/brand_kit_dialog.dart';

import 'word_panel/chunk_header.dart';
import 'word_panel/add_word_dialog.dart';
import 'word_panel/emoji_picker_sheet.dart';
import 'word_panel/sfx_picker_dialog.dart';
import 'word_panel/add_caption_card.dart';
import 'word_panel/find_replace_dialog.dart';
import 'word_panel/speaker_diarization_dialog.dart';
import 'word_panel/review_comments_dialog.dart';
import 'word_panel/filler_words_dialog.dart';
import 'word_panel/chapter_generator_dialog.dart';
import 'word_panel/word_context_menu.dart';
import 'word_panel/caption_line_settings_dialog.dart';
import 'word_panel/ai_custom_emoji_dialog.dart';
import 'word_panel/translate_video_dialog.dart';
import 'word_panel/empty_captions_view.dart';
import 'word_panel/transition_badge.dart';
import 'word_panel/auto_fill_sounds_bar.dart';
import 'transcription_panel.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../l10n/app_localizations.dart';

/// Builds chunks only when structural data changes (words, config, trim, segments).
/// Keyed on `revision` so it does NOT rebuild on every currentTime tick during playback.
final builtChunksProvider = Provider<List<Chunk>>((ref) {
  // Watch only the revision + structural fields — NOT currentTime.
  final project = ref.watch(editorProvider.select((s) => s.project));
  ref.watch(editorProvider.select((s) => s.revision)); // invalidates on structural change only
  if (project == null) return const [];
  return CaptionEngine.buildChunks(
    project.words,
    project.segments,
    project.trimStart,
    project.trimEnd,
    project.config.subs.chunkSize,
    project.config.subs.chunkLineMaxLength,
  );
});

final builtChunksWithHiddenProvider = Provider<List<Chunk>>((ref) {
  final project = ref.watch(editorProvider.select((s) => s.project));
  ref.watch(editorProvider.select((s) => s.revision));
  if (project == null) return const [];
  return CaptionEngine.buildChunks(
    project.words,
    project.segments,
    project.trimStart,
    project.trimEnd,
    project.config.subs.chunkSize,
    project.config.subs.chunkLineMaxLength,
    includeHidden: true,
  );
});

final activeWordIdProvider = Provider<String?>((ref) {
  // Read pre-built chunks (no per-frame rebuild). Watch only currentTime for lookup.
  final chunks = ref.watch(builtChunksProvider);
  final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
  if (chunks.isEmpty) return null;

  final activeChunk = CaptionEngine.getActiveChunk(chunks, currentTime);
  if (activeChunk == null) return null;

  // Scan only the small set of words in the active chunk (typically 2–6 words)
  for (final w in activeChunk.words) {
    if (w.hidden != true &&
        w.start != null &&
        w.end != null &&
        currentTime >= w.start! &&
        currentTime <= w.end!) {
      return w.wordId;
    }
  }
  return null;
});

final activeChunkIndexProvider = Provider<int?>((ref) {
  // Use hidden-inclusive chunks, also rebuilt only on revision change.
  final chunks = ref.watch(builtChunksWithHiddenProvider);
  final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
  if (chunks.isEmpty) return null;
  final activeChunk = CaptionEngine.getActiveChunk(chunks, currentTime);
  return activeChunk?.index;
});

class WordPanel extends ConsumerStatefulWidget {
  final Future<void> Function({
    required bool useMock,
    String? language,
    String? whisperCliPath,
    String? whisperModelPath,
    String? ffmpegCliPath,
    bool? useVad,
    double? vadThreshold,
    bool? translate,
  })? onRetranscribe;

  const WordPanel({
    super.key,
    this.onRetranscribe,
  });

  @override
  ConsumerState<WordPanel> createState() => _WordPanelState();
}

class _WordPanelState extends ConsumerState<WordPanel> {
  int _lastFindReplaceCounter = 0;
  // Guard against stacking duplicate Find & Replace modals from repeated shortcut triggers.
  bool _isFindDialogOpen = false;

  @override
  Widget build(BuildContext context) {
    ref.watch(themeProvider);
    final project = ref.watch(editorProvider.select((s) => s.project));
    if (project == null) return const SizedBox.shrink();

    // Listen for Ctrl+F keyboard trigger: open Find & Replace dialog when counter increments.
    final findReplaceCounter = ref.watch(editorProvider.select((s) => s.findReplaceCounter));
    if (findReplaceCounter != _lastFindReplaceCounter) {
      _lastFindReplaceCounter = findReplaceCounter;
      // Use post-frame so the widget is fully built before showing the dialog
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _showFindReplaceDialog();
      });
    }

    final l10n = AppLocalizations.of(context);
    final config = project.config;
    final chunks = ref.watch(builtChunksWithHiddenProvider);

    return Column(
      children: [
        // Sub-header toolbar: Emoji Style Pack Selector
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          decoration: AppTheme.glassDecoration(
            color: AppTheme.transparent,
            borderRadius: 0,
            borderOpacity: 0.0,
          ).copyWith(
            border: Border(
              bottom: BorderSide(color: AppTheme.borderGlass),
            ),
          ),
          child: LayoutBuilder(
            builder: (context, constraints) {
              final isVeryNarrow = constraints.maxWidth < 360;
              final isCompactHeader = constraints.maxWidth < 580;

              final hookTitleBtn = InkWell(
                onTap: () => ref.read(editorProvider.notifier).setActiveTab(EditorTab.hookTitle),
                borderRadius: BorderRadius.circular(14),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                  margin: const EdgeInsets.only(right: 6),
                  decoration: BoxDecoration(
                    color: AppTheme.accentOrange.withValues(alpha: 0.12),
                    borderRadius: BorderRadius.circular(14),
                    border: Border.all(color: AppTheme.accentOrange.withValues(alpha: 0.4)),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(Icons.auto_awesome, size: 12, color: AppTheme.accentOrange),
                      if (!isVeryNarrow) ...[
                        const SizedBox(width: 4),
                        Text(
                          'Hook Title',
                          style: TextStyle(
                            fontSize: 10,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.accentOrange,
                          ),
                        ),
                      ],
                    ],
                  ),
                ),
              );

              final translateBtn = InkWell(
                onTap: () => TranslateVideoDialog.show(context, project: project),
                borderRadius: BorderRadius.circular(14),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                  margin: EdgeInsets.only(right: isCompactHeader ? 0 : 6),
                  decoration: BoxDecoration(
                    color: AppTheme.surfaceDim,
                    borderRadius: BorderRadius.circular(14),
                    border: Border.all(color: AppTheme.borderGlass),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(Icons.translate_rounded, size: 12, color: AppTheme.secondaryText),
                      if (!isVeryNarrow) ...[
                        const SizedBox(width: 4),
                        Text(
                          'Translate',
                          style: TextStyle(
                            fontSize: 10,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.primaryText,
                          ),
                        ),
                      ],
                    ],
                  ),
                ),
              );

              final titleInfo = Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    l10n?.captionList ?? 'CAPTION LIST',
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.secondaryText,
                      letterSpacing: 1.0,
                    ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  if (!isVeryNarrow) ...[
                    const SizedBox(height: 2),
                    Text(
                      '${chunks.length} lines · ${project.words.where((w) => w.hidden != true).length} words',
                      style: TextStyle(fontSize: 8, color: AppTheme.mutedText, fontWeight: FontWeight.w500),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ],
                  if (!isCompactHeader && constraints.maxWidth >= 440) ...[
                    const SizedBox(height: 4),
                    Row(
                      children: [
                        Flexible(
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Container(
                                width: 5,
                                height: 5,
                                decoration: BoxDecoration(
                                  color: AppTheme.accentRed,
                                  shape: BoxShape.circle,
                                ),
                              ),
                              const SizedBox(width: 3),
                              Flexible(
                                child: Text(
                                  l10n?.uncertainLabel ?? 'Uncertain (<40%)',
                                  style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                            ],
                          ),
                        ),
                        const SizedBox(width: 6),
                        Flexible(
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Container(
                                width: 5,
                                height: 5,
                                decoration: BoxDecoration(
                                  color: AppTheme.accentOrange,
                                  shape: BoxShape.circle,
                                ),
                              ),
                              const SizedBox(width: 3),
                              Flexible(
                                child: Text(
                                  l10n?.mediumConfidenceLabel ?? 'Medium (40-60%)',
                                  style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ],
                ],
              );

              final actionButtonsRow = Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  IconButton(
                    icon: Icon(Icons.error_outline, size: 16, color: AppTheme.accentOrange),
                    tooltip: l10n?.jumpToUncertain ?? 'Jump to next uncertain word',
                    padding: const EdgeInsets.all(8),
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    splashRadius: 18,
                    onPressed: () {
                      final state = ref.read(editorProvider);
                      final project = state.project;
                      if (project == null || project.words.isEmpty) return;
                      try {
                        // Verify uncertain words exist before attempting navigation.
                        final anyUncertain = project.words
                            .where((w) => (w.confidence ?? 1.0) < 0.6)
                            .toList();
                        if (anyUncertain.isEmpty) {
                          ScaffoldMessenger.of(context).showSnackBar(
                            SnackBar(content: Text(l10n?.noUncertainWords ?? 'No uncertain words found.')),
                          );
                          return;
                        }
                        final afterCurrent = anyUncertain
                            .where((w) => (w.start ?? 0.0) > state.currentTime)
                            .toList();
                        final nextUncertain = afterCurrent.isNotEmpty
                            ? afterCurrent.first
                            : anyUncertain.first;
                        final start = nextUncertain.start;
                        if (start != null) {
                          ref.read(editorProvider.notifier).setCurrentTime(start);
                          LoggerService.instance.log(LogLevel.action, 'WordPanel', 'Jumped to uncertain word at ${start.toStringAsFixed(2)}s');
                        }
                      } catch (e) {
                        LoggerService.instance.log(LogLevel.warning, 'WordPanel', 'Failed to jump to uncertain word: $e');
                      }
                    },
                  ),
                  const SizedBox(width: 4),
                  Tooltip(
                    message: 'Speech-to-Text (STT) & Retranscribe',
                    child: InkWell(
                      onTap: () => _showSttStudioDialog(context, project),
                      borderRadius: BorderRadius.circular(8),
                      child: Container(
                        height: 30,
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                        decoration: BoxDecoration(
                          color: AppTheme.accentCyan.withValues(alpha: 0.12),
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(
                            color: AppTheme.accentCyan.withValues(alpha: 0.35),
                          ),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(Icons.mic_rounded, size: 14, color: AppTheme.accentCyan),
                            const SizedBox(width: 4),
                            Text(
                              'STT',
                              style: TextStyle(
                                fontSize: 10,
                                fontWeight: FontWeight.w800,
                                color: AppTheme.accentCyan,
                                letterSpacing: 0.4,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 4),
                  IconButton(
                    icon: Icon(Icons.find_replace_rounded, size: 16, color: AppTheme.secondaryText),
                    tooltip: l10n?.findAndReplace ?? 'Find & Replace',
                    padding: const EdgeInsets.all(8),
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    splashRadius: 18,
                    onPressed: _showFindReplaceDialog,
                  ),
                  const SizedBox(width: 4),
                  IconButton(
                    icon: Icon(Icons.post_add_rounded, size: 16, color: AppTheme.accentOrange),
                    tooltip: 'Add Caption at Selected Time',
                    padding: const EdgeInsets.all(8),
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    splashRadius: 18,
                    onPressed: () => _showAddCaptionDialog(context, project),
                  ),
                  const SizedBox(width: 4),
                  PopupMenuButton<String>(
                    icon: Icon(Icons.auto_awesome_rounded, size: 16, color: AppTheme.accentCyan),
                    tooltip: 'AI Auto-Enhancements (Magic Emojis, SFX, Fillers)',
                    padding: const EdgeInsets.all(8),
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    splashRadius: 18,
                    color: AppTheme.cardBgElevated,
                    onSelected: (val) => _handleAutoEnhance(val, project),
                    itemBuilder: (context) => [
                      PopupMenuItem(
                        value: 'magic_emojis',
                        child: Row(
                          children: [
                            Icon(Icons.auto_awesome_rounded, size: 16, color: AppTheme.accentCyan),
                            const SizedBox(width: 8),
                            Text('Magic Emojis (Keywords)', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'magic_sfx',
                        child: Row(
                          children: [
                            Icon(Icons.volume_up_rounded, size: 16, color: AppTheme.accentGreen),
                            const SizedBox(width: 8),
                            Text('Magic SFX (Transitions)', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'remove_fillers',
                        child: Row(
                          children: [
                            Icon(Icons.content_cut_rounded, size: 15, color: AppTheme.accentRed),
                            const SizedBox(width: 8),
                            Text('Remove Filler Words (um, uh)', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'speaker_diarization',
                        child: Row(
                          children: [
                            Icon(Icons.record_voice_over_rounded, size: 15, color: AppTheme.accentOrange),
                            const SizedBox(width: 8),
                            Text('Detect Multi-Speakers (Diarization)', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'youtube_chapters',
                        child: Row(
                          children: [
                            Icon(Icons.bookmarks_outlined, size: 15, color: AppTheme.accentOrange),
                            const SizedBox(width: 8),
                            Text('YouTube Chapters Generator', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      const PopupMenuDivider(),
                      PopupMenuItem(
                        value: 'clear_emojis',
                        child: Row(
                          children: [
                            Icon(Icons.clear_rounded, size: 15, color: AppTheme.mutedText),
                            const SizedBox(width: 8),
                            Text('Clear All Emojis', style: TextStyle(fontSize: 12, color: AppTheme.mutedText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'clear_sfx',
                        child: Row(
                          children: [
                            Icon(Icons.volume_off_outlined, size: 15, color: AppTheme.mutedText),
                            const SizedBox(width: 8),
                            Text('Clear All SFX', style: TextStyle(fontSize: 12, color: AppTheme.mutedText)),
                          ],
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(width: 4),
                  IconButton(
                    icon: Icon(Icons.rate_review_outlined, size: 16, color: AppTheme.accentCyan),
                    tooltip: 'Team Review Notes & Approvals',
                    padding: const EdgeInsets.all(8),
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    splashRadius: 18,
                    onPressed: () => ReviewCommentsDialog.show(context),
                  ),
                  const SizedBox(width: 4),
                  PopupMenuButton<String>(
                    icon: Icon(Icons.more_horiz_rounded, size: 18, color: AppTheme.secondaryText),
                    tooltip: 'More Caption & Subtitle Options',
                    padding: const EdgeInsets.all(8),
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    splashRadius: 18,
                    color: AppTheme.cardBgElevated,
                    shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(10),
                      side: BorderSide(color: AppTheme.borderGlass),
                    ),
                    onSelected: (val) => _handleMoreCaptionOption(val, project),
                    itemBuilder: (ctx) => [
                      PopupMenuItem(
                        value: 'download_srt',
                        child: Row(
                          children: [
                            Icon(Icons.description_outlined, size: 16, color: AppTheme.primaryText),
                            const SizedBox(width: 8),
                            Text('Download SRT file', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'copy_subtitles',
                        child: Row(
                          children: [
                            Icon(Icons.content_copy_rounded, size: 16, color: AppTheme.primaryText),
                            const SizedBox(width: 8),
                            Text('Copy all subtitles', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      const PopupMenuDivider(),
                      PopupMenuItem(
                        value: 'export_subtitles_green',
                        child: Row(
                          children: [
                            Icon(Icons.subtitles_outlined, size: 16, color: AppTheme.accentGreen),
                            const SizedBox(width: 8),
                            Text('Export only subtitles (green)', style: TextStyle(fontSize: 12, color: AppTheme.accentGreen)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'export_subtitles_blue',
                        child: Row(
                          children: [
                            Icon(Icons.subtitles_outlined, size: 16, color: AppTheme.accentCyan),
                            const SizedBox(width: 8),
                            Text('Export only subtitles (blue)', style: TextStyle(fontSize: 12, color: AppTheme.accentCyan)),
                          ],
                        ),
                      ),
                      const PopupMenuDivider(),
                      PopupMenuItem(
                        value: 'brand_kit',
                        child: Row(
                          children: [
                            Icon(Icons.folder_shared_outlined, size: 16, color: AppTheme.accentPink),
                            const SizedBox(width: 8),
                            Text('Brand Kit', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'apply_preset',
                        child: Row(
                          children: [
                            Icon(Icons.auto_awesome_mosaic_outlined, size: 16, color: AppTheme.accentCyan),
                            const SizedBox(width: 8),
                            Text('Style Presets', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                      PopupMenuItem(
                        value: 'add_keyword_dict',
                        child: Row(
                          children: [
                            Icon(Icons.bookmark_add_outlined, size: 16, color: AppTheme.accentOrange),
                            const SizedBox(width: 8),
                            Text('Add keyword to dictionary', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                          ],
                        ),
                      ),
                    ],
                  ),
                ],
              );

              if (isCompactHeader) {
                return Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Row(
                      children: [
                        Expanded(child: titleInfo),
                        hookTitleBtn,
                        translateBtn,
                      ],
                    ),
                    const SizedBox(height: 6),
                    Row(
                      children: [
                        if (constraints.maxWidth >= 340) ...[
                          Container(
                            width: 5,
                            height: 5,
                            decoration: BoxDecoration(color: AppTheme.accentRed, shape: BoxShape.circle),
                          ),
                          const SizedBox(width: 3),
                          Text(
                            '<40%',
                            style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
                          ),
                          const SizedBox(width: 6),
                          Container(
                            width: 5,
                            height: 5,
                            decoration: BoxDecoration(color: AppTheme.accentOrange, shape: BoxShape.circle),
                          ),
                          const SizedBox(width: 3),
                          Text(
                            '40-60%',
                            style: TextStyle(fontSize: 8, color: AppTheme.mutedText),
                          ),
                        ],
                        const SizedBox(width: 6),
                        Expanded(
                          child: Align(
                            alignment: Alignment.centerRight,
                            child: SingleChildScrollView(
                              scrollDirection: Axis.horizontal,
                              child: actionButtonsRow,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ],
                );
              }

              return Row(
                children: [
                  hookTitleBtn,
                  translateBtn,
                  Flexible(child: titleInfo),
                  Expanded(
                    child: Align(
                      alignment: Alignment.centerRight,
                      child: SingleChildScrollView(
                        scrollDirection: Axis.horizontal,
                        child: actionButtonsRow,
                      ),
                    ),
                  ),
                ],
              );
            },
          ),
        ),
        Expanded(
          child: chunks.isEmpty
              ? EmptyCaptionsView(
                  project: project,
                  onImportSubtitleFile: () => _importSubtitleFile(project),
                  onOpenStt: () => _showSttStudioDialog(context, project),
                )
              : ListView.builder(
                  padding: const EdgeInsets.all(16),
                  itemCount: chunks.length + 1,
                  itemBuilder: (context, index) {
                    if (index == 0) {
                      return Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          AutoFillSoundsBar(project: project),
                          _buildAddIntroButton(context, project),
                        ],
                      );
                    }
                    final chunkIndex = index - 1;
                    final chunk = chunks[chunkIndex];

                    return Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        ChunkRow(
                          key: ValueKey(chunk.words.isEmpty ? 'empty_$chunkIndex' : chunk.words.first.wordId),
                          project: project,
                          chunk: chunk,
                          index: chunkIndex,
                          config: config,
                          onWordContextMenuTap: (word, isFirstWord) => _showWordContextMenu(project, word, isFirstWord: isFirstWord),
                          onWordSettingsTap: (word, isFirstWord) => _showWordSettingsDialog(project, word, isFirstWord: isFirstWord),
                          onLineSettingsTap: (c, idx) => CaptionLineSettingsDialog.show(context, project: project, chunk: c, chunkIndex: idx),
                          onTimeEditTap: () => _showTimeEditDialog(context, project, chunk),
                          onEmojiSettingsTap: (chunk, emojiWord) => _showEmojiSettingsDialog(context, project, chunk, emojiWord),
                          onEmojiPickerTap: () => _showEmojiPicker(context, project, chunk),
                          onSoundPickerTap: () => _showSoundPickerDialog(context, project, chunk),
                        ),
                        if (chunkIndex < chunks.length - 1)
                          TransitionBadge(
                            chunkIndex: chunkIndex,
                            currentChunk: chunk,
                            nextChunk: chunks[chunkIndex + 1],
                          ),
                      ],
                    );
                  },
                ),
        ),
      ],
    );
  }

  Widget _buildAddIntroButton(BuildContext context, Project project) {
    final isLight = AppTheme.isLight;
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: InkWell(
        onTap: () {
          AudioService.instance.playSfx('ding', 0.4);
          ref.read(editorProvider.notifier).addCaptionAtPlayhead(
            text: 'Welcome',
            atTime: 0.0,
            duration: 2.0,
          );
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: const Text('Added Intro hook caption at 0.0s'),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 1),
            ),
          );
        },
        borderRadius: BorderRadius.circular(8),
        child: Container(
          width: double.infinity,
          height: 36,
          decoration: BoxDecoration(
            color: isLight ? const Color(0xFFF3F4F6) : AppTheme.cardBgElevated,
            borderRadius: BorderRadius.circular(8),
            border: Border.all(color: isLight ? const Color(0xFFE5E7EB) : AppTheme.borderGlass),
          ),
          alignment: Alignment.center,
          child: Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(
                Icons.add_rounded,
                size: 16,
                color: isLight ? const Color(0xFF6B7280) : AppTheme.secondaryText,
              ),
              const SizedBox(width: 6),
              Text(
                'Add Intro',
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.w600,
                  color: isLight ? const Color(0xFF374151) : AppTheme.secondaryText,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Future<void> _importSubtitleFile(Project project) async {
    try {
      final result = await FilePicker.pickFiles(
        type: FileType.custom,
        allowedExtensions: ['srt', 'vtt', 'txt'],
      );
      if (result == null || result.files.isEmpty) return;

      final pickedFile = result.files.firstOrNull;
      if (pickedFile == null) return;

      final bytes = await pickedFile.readAsBytes();
      final content = utf8.decode(bytes);

      final words = SrtImporter.parseSrtString(content);
      if (words.isEmpty) {
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: const Text('No captions found in file. Check format (SRT/VTT).'),
              backgroundColor: AppTheme.accentRed,
            ),
          );
        }
        return;
      }

      ref.read(editorProvider.notifier).importSubtitles(words);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Imported ${words.length} words from subtitle file!'),
            backgroundColor: AppTheme.accentGreen,
          ),
        );
      }
      LoggerService.instance.action('WordPanel', 'Imported ${words.length} words from ${pickedFile.name}');
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'WordPanel', 'SRT import failed: $e');
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Failed to import subtitle file: $e'),
            backgroundColor: AppTheme.accentRed,
          ),
        );
      }
    }
  }

  void _saveChunkTiming(Chunk chunk, double newStart, double newEnd) {
    if (chunk.words.isEmpty) return;
    final oldStart = chunk.startTime;
    final oldEnd = chunk.endTime;
    final oldDuration = oldEnd - oldStart;
    final newDuration = newEnd - newStart;
    if (oldDuration <= 0) return;
    final scale = newDuration / oldDuration;

    // Batch timing scale calculations to perform a single atomic project update.
    final timings = <({String wordId, double start, double end})>[];
    for (final word in chunk.words) {
      final wordId = word.wordId;
      if (wordId == null) continue;
      final wordStart = word.start ?? oldStart;
      final wordEnd = word.end ?? oldEnd;
      final relStart = (wordStart - oldStart) * scale + newStart;
      final relEnd = (wordEnd - oldStart) * scale + newStart;
      timings.add((wordId: wordId, start: relStart, end: relEnd));
    }
    if (timings.isNotEmpty) {
      ref.read(editorProvider.notifier).updateWordTimingsQuietlyBatch(timings);
    }
    ref.read(editorProvider.notifier).commitHistoryAndSave();
    LoggerService.instance.log(LogLevel.action, 'WordPanel', 'Updated chunk timing (proportionally) to: ${newStart.toStringAsFixed(2)}s - ${newEnd.toStringAsFixed(2)}s');
  }

  void _showTimeEditDialog(BuildContext context, Project project, Chunk chunk) {
    if (chunk.words.isEmpty) return;
    ref.read(editorProvider.notifier).setIsPlaying(false);
    final firstWord = chunk.words.first;
    final lastWord = chunk.words.last;

    final double startTime = firstWord.start ?? 0.0;
    final double endTime = lastWord.end ?? 0.0;

    // Calculate surrounding boundary constraints for frame-accurate timing
    final allWords = project.words.where((w) => w.hidden != true).toList();
    final firstIndex = allWords.indexWhere((w) => w.wordId == firstWord.wordId);
    final lastIndex = allWords.indexWhere((w) => w.wordId == lastWord.wordId);

    final double minStart = (firstIndex > 0 && allWords[firstIndex - 1].end != null)
        ? allWords[firstIndex - 1].end!
        : 0.0;
    final double maxEnd = (lastIndex >= 0 && lastIndex < allWords.length - 1 && allWords[lastIndex + 1].start != null)
        ? allWords[lastIndex + 1].start!
        : (project.duration > 0 ? project.duration : 3600.0);

    showDialog<void>(
      context: context,
      builder: (context) {
        return TimeEditDialog(
          initialStart: startTime,
          initialEnd: endTime,
          videoDuration: project.duration,
          minStart: minStart,
          maxEnd: maxEnd > startTime ? maxEnd : project.duration,
          onSave: (newStart, newEnd) {
            _saveChunkTiming(chunk, newStart, newEnd);
          },
        );
      },
    );
  }

  void _showSoundPickerDialog(BuildContext context, Project project, Chunk chunk) {
    if (chunk.words.isEmpty) return;
    ref.read(editorProvider.notifier).setIsPlaying(false);
    final firstWord = chunk.words.first;
    final firstWordId = firstWord.wordId;
    if (firstWordId == null) return;
    
    final sfxData = SfxData.parse(firstWord.soundEffect, fallbackVolume: firstWord.soundVolume ?? 100);
    final hasChunkSfx = sfxData.chunk != null;
    final initialSfx = hasChunkSfx ? sfxData.chunk!.name : '';
    final initialVolume = (hasChunkSfx ? sfxData.chunk!.volume : 100).toDouble();

    _showSoundLibraryDialog(
      context: context,
      initialSfx: initialSfx,
      initialVolume: initialVolume,
      onSelect: (sfx, vol) {
        final newSfxData = SfxData(
          chunk: sfx.isEmpty ? null : SfxItem(sfx, vol.toInt()),
          word: sfxData.word,
        );
        ref.read(editorProvider.notifier).updateWord(
          firstWordId,
          soundEffect: newSfxData.toRaw(),
          soundVolume: vol.toInt(),
        );
        LoggerService.instance.log(LogLevel.action, 'WordPanel', 'Updated chunk sound to: chunk:$sfx');
      },
      onRemove: !hasChunkSfx ? null : () {
        final newSfxData = SfxData(
          chunk: null,
          word: sfxData.word,
        );
        ref.read(editorProvider.notifier).updateWord(
          firstWordId,
          soundEffect: newSfxData.toRaw(),
          soundVolume: 100,
        );
        LoggerService.instance.log(LogLevel.action, 'WordPanel', 'Removed sound from chunk');
      },
    );
  }

  void _showSoundLibraryDialog({
    required BuildContext context,
    required String initialSfx,
    required double initialVolume,
    required void Function(String sfxId, double volume) onSelect,
    VoidCallback? onRemove,
  }) {
    ref.read(editorProvider.notifier).setIsPlaying(false);
    showDialog<void>(
      context: context,
      builder: (context) {
        return SfxPickerDialog(
          initialSfx: initialSfx,
          initialVolume: initialVolume,
          onSelect: onSelect,
          onRemove: onRemove,
        );
      },
    );
  }

  void _showEmojiPicker(BuildContext context, Project project, Chunk chunk) {
    ref.read(editorProvider.notifier).setIsPlaying(false);
    AiCustomEmojiDialog.show(
      context,
      project: project,
      chunk: chunk,
    );
  }

  void _showEmojiSettingsDialog(BuildContext context, Project project, Chunk chunk, WordSchema word) {
    ref.read(editorProvider.notifier).setIsPlaying(false);
    showDialog<void>(
      context: context,
      builder: (context) {
        return EmojiSettingsDialog(
          word: word,
          project: project,
          chunk: chunk,
        );
      },
    );
  }

  void _showWordContextMenu(Project project, WordSchema word, {bool isFirstWord = false}) {
    ref.read(editorProvider.notifier).setIsPlaying(false);
    WordContextMenu.show(
      context,
      project: project,
      word: word,
      isFirstWord: isFirstWord,
    );
  }

  void _showWordSettingsDialog(Project project, WordSchema word, {bool isFirstWord = false}) {
    ref.read(editorProvider.notifier).setIsPlaying(false);
    showDialog<void>(
      context: context,
      builder: (context) {
        return WordSettingsDialog(
          project: project,
          word: word,
          isFirstWord: isFirstWord,
          onSoundLibraryTap: (ctx, initialSfx, initialVolume, onSelect, onRemove) {
            _showSoundLibraryDialog(
              context: ctx,
              initialSfx: initialSfx,
              initialVolume: initialVolume,
              onSelect: onSelect,
              onRemove: onRemove,
            );
          },
        );
      },
    );
  }

  void _showAddCaptionDialog(BuildContext context, Project project) {
    ref.read(editorProvider.notifier).setIsPlaying(false);
    final currentTime = ref.read(editorProvider).currentTime;
    final maxDuration = project.duration > 0 ? project.duration : 3600.0;
    showDialog<void>(
      context: context,
      builder: (ctx) {
        return PremiumBlurDialog(
          maxWidth: 380,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(
                    'ADD CAPTION',
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: FontWeight.w900,
                      color: AppTheme.primaryText,
                      letterSpacing: 1.5,
                    ),
                  ),
                  IconButton(
                    icon: Icon(Icons.close, size: 20, color: AppTheme.secondaryText),
                    onPressed: () => Navigator.pop(ctx),
                  ),
                ],
              ),
              Divider(color: AppTheme.dividerColor, height: 16),
              AddCaptionAtTimeCard(
                currentTime: currentTime,
                maxDuration: maxDuration,
                onAdd: (start, end, text) {
                  ref.read(editorProvider.notifier).addCaptionAtPlayhead(
                    text: text,
                    atTime: start,
                    duration: end - start,
                  );
                  Navigator.pop(ctx);
                },
              ),
            ],
          ),
        );
      },
    );
  }

  void _showSttStudioDialog(BuildContext context, Project project) {
    ref.read(editorProvider.notifier).setIsPlaying(false);
    final screenH = MediaQuery.sizeOf(context).height;
    final dialogH = (screenH * 0.82).clamp(320.0, 680.0);
    showDialog<void>(
      context: context,
      builder: (ctx) {
        return PremiumBlurDialog(
          maxWidth: 540,
          useScrollView: false,
          child: SizedBox(
            height: dialogH,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Row(
                        children: [
                          Container(
                            padding: const EdgeInsets.all(6),
                            decoration: BoxDecoration(
                              color: AppTheme.accentCyan.withValues(alpha: 0.14),
                              borderRadius: BorderRadius.circular(8),
                            ),
                            child: Icon(Icons.mic_rounded, size: 18, color: AppTheme.accentCyan),
                          ),
                          const SizedBox(width: 10),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  'SPEECH-TO-TEXT (STT) STUDIO',
                                  style: TextStyle(
                                    fontSize: 12,
                                    fontWeight: FontWeight.w900,
                                    color: AppTheme.primaryText,
                                    letterSpacing: 1.2,
                                  ),
                                  overflow: TextOverflow.ellipsis,
                                ),
                                Text(
                                  'Local AI Whisper transcription, VAD & subtitle import',
                                  style: TextStyle(
                                    fontSize: 10,
                                    color: AppTheme.secondaryText,
                                  ),
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ],
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(width: 8),
                    OutlinedButton.icon(
                      icon: Icon(Icons.upload_file_rounded, size: 14, color: AppTheme.accentCyan),
                      label: Text(
                        'Import SRT/VTT',
                        style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.bold, color: AppTheme.accentCyan),
                      ),
                      style: OutlinedButton.styleFrom(
                        side: BorderSide(color: AppTheme.accentCyan.withValues(alpha: 0.4)),
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                        minimumSize: const Size(0, 32),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      ),
                      onPressed: () {
                        Navigator.pop(ctx);
                        _importSubtitleFile(project);
                      },
                    ),
                    const SizedBox(width: 4),
                    IconButton(
                      icon: Icon(Icons.close, size: 20, color: AppTheme.secondaryText),
                      tooltip: 'Close',
                      onPressed: () => Navigator.pop(ctx),
                    ),
                  ],
                ),
                Divider(color: AppTheme.dividerColor, height: 16),
                Expanded(
                  child: TranscriptionPanel(
                    onRetranscribe: ({
                      required bool useMock,
                      String? language,
                      String? whisperCliPath,
                      String? whisperModelPath,
                      String? ffmpegCliPath,
                      bool? useVad,
                      double? vadThreshold,
                      bool? translate,
                    }) async {
                      if (Navigator.canPop(ctx)) {
                        Navigator.pop(ctx);
                      }
                      if (widget.onRetranscribe != null) {
                        await widget.onRetranscribe!(
                          useMock: useMock,
                          language: language,
                          whisperCliPath: whisperCliPath,
                          whisperModelPath: whisperModelPath,
                          ffmpegCliPath: ffmpegCliPath,
                          useVad: useVad,
                          vadThreshold: vadThreshold,
                          translate: translate,
                        );
                      }
                    },
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }

  void _showFindReplaceDialog() {
    // Guard against stacking duplicate dialogs from rapid shortcut presses.
    if (_isFindDialogOpen) return;
    _isFindDialogOpen = true;
    ref.read(editorProvider.notifier).setIsPlaying(false);
    showDialog<void>(
      context: context,
      builder: (context) {
        return const FindReplaceDialog();
      },
    ).whenComplete(() {
      _isFindDialogOpen = false;
    });
  }

  void _handleAutoEnhance(String action, Project project) {
    final notifier = ref.read(editorProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);

    switch (action) {
      case 'magic_emojis':
        notifier.autoApplyAiMagicEmojis().then((count) {
          if (!mounted) return;
          messenger.showSnackBar(
            SnackBar(
              content: Text(count > 0 ? '✨ Added $count Magic Emojis to keywords!' : 'No new keyword matches found for emojis.'),
              backgroundColor: count > 0 ? AppTheme.accentGreen : AppTheme.cardBgElevated,
            ),
          );
        });
        break;
      case 'magic_sfx':
        final count = notifier.autoApplyMagicSfx();
        messenger.showSnackBar(
          SnackBar(
            content: Text(count > 0 ? '🔊 Added $count Magic SFX across transitions!' : 'No new transition keywords found for SFX.'),
            backgroundColor: count > 0 ? AppTheme.accentGreen : AppTheme.cardBgElevated,
          ),
        );
        break;
      case 'remove_fillers':
        FillerWordsDialog.show(context, project);
        break;
      case 'speaker_diarization':
        showSpeakerDiarizationDialog(context, ref);
        break;
      case 'youtube_chapters':
        ChapterGeneratorDialog.show(context, project);
        break;
      case 'clear_emojis':
        final count = notifier.clearAllEmojis();
        messenger.showSnackBar(
          SnackBar(
            content: Text('Cleared $count emojis.'),
            backgroundColor: AppTheme.cardBgElevated,
          ),
        );
        break;
      case 'clear_sfx':
        final count = notifier.clearAllSfx();
        messenger.showSnackBar(
          SnackBar(
            content: Text('Cleared $count sound effects.'),
            backgroundColor: AppTheme.cardBgElevated,
          ),
        );
        break;
    }
  }

  void _handleMoreCaptionOption(String val, Project project) async {
    final messenger = ScaffoldMessenger.of(context);

    switch (val) {
      case 'download_srt':
        try {
          final punc = ref.read(editorProvider).punctuationEnabled;
          final srtContent = SubtitleExporter.toSrt(project, punctuationEnabled: punc);
          final safeName = project.name.replaceAll(RegExp(r'[^\w\-]'), '_');
          final validName = safeName.isNotEmpty ? safeName : 'subtitles';
          if (kIsWeb) {
            downloadFileWeb(srtContent, '$validName.srt');
            await Clipboard.setData(ClipboardData(text: srtContent));
            messenger.showSnackBar(
              SnackBar(
                content: Text('Downloaded $validName.srt!'),
                backgroundColor: AppTheme.accentGreen,
              ),
            );
          } else {
            final configuredFolder = SettingsService.instance.outputFolder;
            final outFolder = (configuredFolder != null && configuredFolder.trim().isNotEmpty)
                ? configuredFolder.trim()
                : AppDirs.support;
            final filePath = p.join(outFolder, '$validName.srt');
            await SubtitleExporter.saveToFile(srtContent, filePath);
            unawaited(AudioService.instance.playSfx('correct', 0.4));
            messenger.showSnackBar(
              SnackBar(
                content: Text('Downloaded SRT: $filePath'),
                backgroundColor: AppTheme.accentGreen,
              ),
            );
          }
        } catch (e) {
          messenger.showSnackBar(
            SnackBar(
              content: Text('Failed to download SRT: $e'),
              backgroundColor: AppTheme.accentRed,
            ),
          );
        }
        break;

      case 'copy_subtitles':
        final visibleWords = project.words.where((w) => w.hidden != true).toList();
        final text = visibleWords.map((w) => w.text ?? '').join(' ');
        await Clipboard.setData(ClipboardData(text: text));
        unawaited(AudioService.instance.playSfx('pop', 0.3));
        messenger.showSnackBar(
          SnackBar(
            content: const Text('All subtitles copied to clipboard!'),
            backgroundColor: AppTheme.accentGreen,
          ),
        );
        break;

      case 'export_subtitles_green':
        unawaited(AudioService.instance.playSfx('click', 0.3));
        ref.read(editorProvider.notifier).updateStyleProp('background', '#00FF00');
        messenger.showSnackBar(
          SnackBar(
            content: const Text('Applied Chroma Green (#00FF00) subtitle backdrop & opening Export Studio...'),
            backgroundColor: AppTheme.accentGreen,
            duration: const Duration(seconds: 2),
          ),
        );
        showExportProjectDialog(context);
        break;

      case 'export_subtitles_blue':
        unawaited(AudioService.instance.playSfx('click', 0.3));
        ref.read(editorProvider.notifier).updateStyleProp('background', '#0000FF');
        messenger.showSnackBar(
          SnackBar(
            content: const Text('Applied Chroma Blue (#0000FF) subtitle backdrop & opening Export Studio...'),
            backgroundColor: AppTheme.accentCyan,
            duration: const Duration(seconds: 2),
          ),
        );
        showExportProjectDialog(context);
        break;

      case 'brand_kit':
        unawaited(AudioService.instance.playSfx('click', 0.3));
        unawaited(BrandKitDialog.show(context));
        break;

      case 'apply_preset':
        unawaited(AudioService.instance.playSfx('click', 0.3));
        ref.read(editorProvider.notifier).setActiveTab(EditorTab.style);
        messenger.showSnackBar(
          SnackBar(
            content: const Text('Switched to Style & Presets panel'),
            backgroundColor: AppTheme.accentCyan,
            duration: const Duration(seconds: 1),
          ),
        );
        break;

      case 'add_keyword_dict':
        unawaited(AudioService.instance.playSfx('click', 0.3));
        unawaited(_showAddKeywordDialog(context));
        break;
    }
  }

  Future<void> _showAddKeywordDialog(BuildContext context) async {
    final textController = TextEditingController();
    final prefs = await SharedPreferences.getInstance();
    final existingKeywords = prefs.getStringList('custom_stt_dictionary') ?? [];

    if (!context.mounted) return;
    unawaited(showDialog<void>(
      context: context,
      builder: (ctx) => PremiumBlurDialog(
        maxWidth: 420,
        glowColor: AppTheme.accentOrange,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(Icons.bookmark_add_outlined, size: 20, color: AppTheme.accentOrange),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'Add Term to Custom Dictionary',
                    style: TextStyle(
                      fontSize: 15,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.primaryText,
                    ),
                  ),
                ),
                IconButton(
                  icon: Icon(Icons.close, size: 18, color: AppTheme.secondaryText),
                  onPressed: () => Navigator.pop(ctx),
                ),
              ],
            ),
            const SizedBox(height: 12),
            Text(
              'Add custom brand names, acronyms, or industry terminology so STT transcription recognizes them with 100% accuracy.',
              style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
            ),
            const SizedBox(height: 14),
            TextField(
              controller: textController,
              autofocus: true,
              style: TextStyle(fontSize: 13, color: AppTheme.primaryText),
              decoration: InputDecoration(
                hintText: 'e.g., Kubernetes, CapStudio, AI...',
                hintStyle: TextStyle(fontSize: 12, color: AppTheme.mutedText),
                contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                border: AppTheme.defaultBorder(),
                focusedBorder: AppTheme.focusedBorder(),
                filled: true,
                fillColor: AppTheme.cardBg,
              ),
            ),
            const SizedBox(height: 16),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text('Cancel', style: TextStyle(color: AppTheme.secondaryText)),
                ),
                const SizedBox(width: 8),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.accentOrange,
                    foregroundColor: AppTheme.onAccentText,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  ),
                  onPressed: () async {
                    final kw = textController.text.trim();
                    if (kw.isNotEmpty) {
                      final updated = {...existingKeywords, kw}.toList();
                      await prefs.setStringList('custom_stt_dictionary', updated);
                      if (ctx.mounted) Navigator.pop(ctx);
                      if (context.mounted) {
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(
                            content: Text('Added "$kw" to custom dictionary (${updated.length} terms saved)!'),
                            backgroundColor: AppTheme.accentGreen,
                          ),
                        );
                      }
                    }
                  },
                  child: const Text('Add Keyword'),
                ),
              ],
            ),
          ],
        ),
      ),
    ));
  }
}
