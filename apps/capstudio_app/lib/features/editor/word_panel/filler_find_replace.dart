// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../editor_studio_controller.dart';

class _UndoBatchStack {
  final List<int> _undo = <int>[];
  final List<int> _redo = <int>[];
  bool get canUndo => _undo.isNotEmpty;
  bool get canRedo => _redo.isNotEmpty;
  void record(int steps) {
    if (steps <= 0) return;
    _undo.add(steps);
    _redo.clear();
  }
  bool _apply(List<int> from, List<int> to, bool Function() stepFn) {
    if (from.isEmpty) return false;
    final int steps = from.removeLast();
    int done = 0;
    for (int i = 0; i < steps; i++) {
      if (stepFn()) done++;
    }
    if (done > 0) to.add(done);
    return done > 0;
  }
  bool undo(EditorStudioController c) => _apply(_undo, _redo, c.undo);
  bool redo(EditorStudioController c) => _apply(_redo, _undo, c.redo);
}

/// A detected filler word inside a caption transcript.
class FillerMatch {
  const FillerMatch({required this.wordIndex, required this.word, required this.normalizedToken});
  final int wordIndex;
  final CaptionWord word;
  final String normalizedToken;
  int get durationMs => word.durationMs;
}

/// Summary returned after applying a ripple-linked filler cut.
class RippleCutResult {
  const RippleCutResult({required this.removedWords, required this.savedMs, required this.shiftedWordCount, required this.undoSteps});
  final List<CaptionWord> removedWords;
  final int savedMs;
  final int shiftedWordCount;
  final int undoSteps;
  int get removedCount => removedWords.length;
}

/// Multilingual filler-word detector and atomic ripple-linked deletion engine.
class FillerWordEngine {
  FillerWordEngine({Iterable<String>? fillerWords})
      : _fillerSet = <String>{
          for (final String w in (fillerWords ?? defaultFillerWords))
            if (normalizeToken(w).isNotEmpty) normalizeToken(w),
        };
  static const List<String> defaultFillerWords = <String>[
    'um', 'uh', 'umm', 'uhh', 'like', 'actually', 'basically', 'matlab', 'haan', 'toh', 'arre',
  ];
  final Set<String> _fillerSet;
  final _UndoBatchStack _history = _UndoBatchStack();
  Set<String> get fillerWords => Set<String>.unmodifiable(_fillerSet);
  bool get canUndo => _history.canUndo;
  bool get canRedo => _history.canRedo;
  static String normalizeToken(String raw) => raw.trim().toLowerCase().replaceAll(RegExp(r'^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$', unicode: true), '');
  void addFillerWord(String word) {
    final String token = normalizeToken(word);
    if (token.isNotEmpty) _fillerSet.add(token);
  }
  void removeFillerWord(String word) => _fillerSet.remove(normalizeToken(word));
  List<FillerMatch> detect(List<CaptionWord> words) {
    final List<FillerMatch> matches = <FillerMatch>[];
    for (int i = 0; i < words.length; i++) {
      final String token = normalizeToken(words[i].text);
      if (token.isNotEmpty && _fillerSet.contains(token)) {
        matches.add(FillerMatch(wordIndex: i, word: words[i], normalizedToken: token));
      }
    }
    return List<FillerMatch>.unmodifiable(matches);
  }
  int computeTimeSavedMs(List<CaptionWord> words, {Set<String> excludedWordIds = const <String>{}}) => detect(words).where((FillerMatch m) => !excludedWordIds.contains(m.word.id)).fold<int>(0, (int sum, FillerMatch m) => sum + m.durationMs);
  List<CaptionWord> previewRippleCut(List<CaptionWord> words, {Set<String> excludedWordIds = const <String>{}}) {
    final Set<String> cutIds = <String>{
      for (final FillerMatch m in detect(words))
        if (!excludedWordIds.contains(m.word.id)) m.word.id,
    };
    if (cutIds.isEmpty) return List<CaptionWord>.of(words);
    final List<CaptionWord> compacted = <CaptionWord>[];
    int shiftMs = 0;
    for (final CaptionWord w in words) {
      if (cutIds.contains(w.id)) {
        shiftMs += w.durationMs;
        continue;
      }
      if (shiftMs == 0) { compacted.add(w); continue; }
      final int nextStart = (w.startMs - shiftMs).clamp(0, 3600000);
      compacted.add(w.copyWith(startMs: nextStart, endMs: (w.endMs - shiftMs).clamp(nextStart + 50, 3600000)));
    }
    return List<CaptionWord>.unmodifiable(compacted);
  }
  /// Cuts detected fillers and ripples downstream timestamps onto Undo/Redo stack.
  RippleCutResult rippleCutAll(EditorStudioController controller, {Set<String> excludedWordIds = const <String>{}}) {
    final List<CaptionWord> snapshot = controller.words;
    final List<FillerMatch> targets =
        detect(snapshot).where((FillerMatch m) => !excludedWordIds.contains(m.word.id)).toList(growable: false);
    if (targets.isEmpty) {
      return const RippleCutResult(removedWords: <CaptionWord>[], savedMs: 0, shiftedWordCount: 0, undoSteps: 0);
    }
    final Set<String> cutIds = <String>{for (final FillerMatch m in targets) m.word.id};
    final Map<String, CaptionWord> byId = <String, CaptionWord>{
      for (final CaptionWord w in previewRippleCut(snapshot, excludedWordIds: excludedWordIds)) w.id: w,
    };
    int steps = 0;
    int shifted = 0;
    for (final FillerMatch m in targets) {
      if (controller.deleteWord(m.word.id)) steps++;
    }
    for (final CaptionWord orig in snapshot) {
      if (cutIds.contains(orig.id)) continue;
      final CaptionWord? next = byId[orig.id];
      if (next != null && (next.startMs != orig.startMs || next.endMs != orig.endMs)) {
        if (controller.updateWord(orig.id, startMs: next.startMs, endMs: next.endMs)) {
          steps++;
          shifted++;
        }
      }
    }
    _history.record(steps);
    return RippleCutResult(
      removedWords: List<CaptionWord>.unmodifiable(targets.map((FillerMatch m) => m.word)),
      savedMs: targets.fold<int>(0, (int s, FillerMatch m) => s + m.durationMs),
      shiftedWordCount: shifted,
      undoSteps: steps,
    );
  }
  bool undoLastCut(EditorStudioController controller) => _history.undo(controller);
  bool redoLastCut(EditorStudioController controller) => _history.redo(controller);
}

/// Match location returned by [TranscriptFindReplaceEngine].
class TranscriptMatch {
  const TranscriptMatch({required this.wordIndex, required this.wordId, required this.originalText, required this.startOffset, required this.endOffset, required this.matchedText});
  final int wordIndex;
  final String wordId;
  final String originalText;
  final int startOffset;
  final int endOffset;
  final String matchedText;
}

/// Result of a find query with fail-safe regex validation state.
class TranscriptFindResult {
  const TranscriptFindResult({required this.matches, this.errorMessage});
  final List<TranscriptMatch> matches;
  final String? errorMessage;
  bool get isValid => errorMessage == null;
  int get count => matches.length;
  List<int> get matchIndices => List<int>.unmodifiable(matches.map((TranscriptMatch m) => m.wordIndex));
}

/// Result of a batch [TranscriptFindReplaceEngine.replaceAll] operation.
class ReplaceAllResult {
  const ReplaceAllResult({required this.replacedCount, required this.undoSteps, this.errorMessage});
  final int replacedCount;
  final int undoSteps;
  final String? errorMessage;
  bool get isValid => errorMessage == null;
}

/// Fail-safe literal and regex Find/Replace engine with atomic Undo/Redo.
class TranscriptFindReplaceEngine {
  final _UndoBatchStack _history = _UndoBatchStack();
  bool get canUndo => _history.canUndo;
  bool get canRedo => _history.canRedo;
  (RegExp?, String?) _compile(String query, {required bool useRegex, required bool caseSensitive}) {
    if (query.isEmpty) return (null, null);
    try {
      return (RegExp(useRegex ? query : RegExp.escape(query), caseSensitive: caseSensitive), null);
    } on FormatException catch (e) {
      return (null, 'Invalid regex: ${e.message}');
    }
  }
  TranscriptFindResult find(List<CaptionWord> words, {required String query, bool useRegex = false, bool caseSensitive = false}) {
    if (query.isEmpty) return const TranscriptFindResult(matches: <TranscriptMatch>[]);
    final (RegExp? regex, String? error) = _compile(query, useRegex: useRegex, caseSensitive: caseSensitive);
    if (error != null || regex == null) return TranscriptFindResult(matches: const <TranscriptMatch>[], errorMessage: error);
    final List<TranscriptMatch> found = <TranscriptMatch>[];
    for (int i = 0; i < words.length; i++) {
      final CaptionWord w = words[i];
      for (final RegExpMatch m in regex.allMatches(w.text)) {
        if (m.start == m.end) continue;
        found.add(TranscriptMatch(
          wordIndex: i, wordId: w.id, originalText: w.text,
          startOffset: m.start, endOffset: m.end, matchedText: w.text.substring(m.start, m.end),
        ));
      }
    }
    return TranscriptFindResult(matches: List<TranscriptMatch>.unmodifiable(found));
  }
  bool replaceOne(EditorStudioController controller, {required String query, required String replacement, int matchIndex = 0, bool useRegex = false, bool caseSensitive = false}) {
    final TranscriptFindResult res = find(controller.words, query: query, useRegex: useRegex, caseSensitive: caseSensitive);
    if (!res.isValid || res.matches.isEmpty) return false;
    final TranscriptMatch target = res.matches[matchIndex.clamp(0, res.matches.length - 1)];
    final String updated = target.originalText.replaceRange(target.startOffset, target.endOffset, replacement).trim();
    final bool ok = updated.isEmpty ? controller.deleteWord(target.wordId) : controller.updateWord(target.wordId, text: updated);
    if (ok) _history.record(1);
    return ok;
  }
  ReplaceAllResult replaceAll(EditorStudioController controller, {required String query, required String replacement, bool useRegex = false, bool caseSensitive = false}) {
    if (query.isEmpty) return const ReplaceAllResult(replacedCount: 0, undoSteps: 0);
    final (RegExp? regex, String? error) = _compile(query, useRegex: useRegex, caseSensitive: caseSensitive);
    if (error != null || regex == null) return ReplaceAllResult(replacedCount: 0, undoSteps: 0, errorMessage: error);
    int replaced = 0;
    int steps = 0;
    for (final CaptionWord w in controller.words) {
      final int count = regex.allMatches(w.text).where((RegExpMatch m) => m.start != m.end).length;
      if (count == 0) continue;
      final String nextText = w.text.replaceAll(regex, replacement).trim();
      final bool ok = nextText.isEmpty ? controller.deleteWord(w.id) : controller.updateWord(w.id, text: nextText);
      if (ok) {
        replaced += count;
        steps++;
      }
    }
    _history.record(steps);
    return ReplaceAllResult(replacedCount: replaced, undoSteps: steps);
  }
  bool undo(EditorStudioController controller) => _history.undo(controller);
  bool redo(EditorStudioController controller) => _history.redo(controller);
}

/// Responsive Liquid Glass dialog (120x240–4K zero-overflow) with Filler Cut & Find/Replace tabs.
class FillerFindReplaceDialog extends StatefulWidget {
  const FillerFindReplaceDialog({super.key, required this.controller, this.fillerEngine, this.findReplaceEngine, this.initialTab = 0});
  final EditorStudioController controller;
  final FillerWordEngine? fillerEngine;
  final TranscriptFindReplaceEngine? findReplaceEngine;
  final int initialTab;
  @override
  State<FillerFindReplaceDialog> createState() => _FillerFindReplaceDialogState();
}

class _FillerFindReplaceDialogState extends State<FillerFindReplaceDialog> {
  late final FillerWordEngine _fillerEngine = widget.fillerEngine ?? FillerWordEngine();
  late final TranscriptFindReplaceEngine _findEngine = widget.findReplaceEngine ?? TranscriptFindReplaceEngine();
  late int _tabIndex = widget.initialTab.clamp(0, 1);
  final Set<String> _excludedIds = <String>{};
  final TextEditingController _queryController = TextEditingController();
  final TextEditingController _replaceController = TextEditingController();
  bool _useRegex = false;
  bool _caseSensitive = false;
  String? _statusMessage;
  @override
  void dispose() { _queryController.dispose(); _replaceController.dispose(); super.dispose(); }
  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.controller,
      builder: (BuildContext context, Widget? _) => LayoutBuilder(
        builder: (BuildContext context, BoxConstraints c) {
          final bool isMicro = c.maxWidth < 240 || c.maxHeight < 300;
          final double maxW = c.maxWidth.isFinite ? (c.maxWidth - (isMicro ? 8 : 32)).clamp(100.0, 520.0) : 460.0;
          final double maxH = c.maxHeight.isFinite ? (c.maxHeight - (isMicro ? 8 : 32)).clamp(120.0, 560.0) : 480.0;
          return Dialog(
            backgroundColor: Colors.transparent,
            insetPadding: EdgeInsets.all(isMicro ? 4 : 16),
            child: ConstrainedBox(
              constraints: BoxConstraints(maxWidth: maxW, maxHeight: maxH),
              child: StudioGlassPanel(
                padding: EdgeInsets.all(isMicro ? 6 : 14),
                radius: isMicro ? 10 : 18,
                blurSigma: isMicro ? 0 : 18,
                glow: true,
                child: SingleChildScrollView(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      _buildHeader(isMicro),
                      SizedBox(height: isMicro ? 6 : 10),
                      Wrap(spacing: 6, runSpacing: 4, children: <Widget>[
                        _SafeGlassChip(icon: Icons.content_cut_rounded, label: isMicro ? 'Fillers' : 'Filler Cut', active: _tabIndex == 0, onTap: () => setState(() => _tabIndex = 0)),
                        _SafeGlassChip(icon: Icons.find_replace_rounded, label: isMicro ? 'Find' : 'Find & Replace', active: _tabIndex == 1, onTap: () => setState(() => _tabIndex = 1)),
                      ]),
                      SizedBox(height: isMicro ? 6 : 10),
                      if (_tabIndex == 0) _buildFillerTab(isMicro) else _buildFindTab(isMicro),
                      if (_statusMessage != null) Padding(
                        padding: const EdgeInsets.only(top: 6),
                        child: Text(_statusMessage!, style: const TextStyle(color: StudioTokens.accentMint, fontSize: 11)),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          );
        },
      ),
    );
  }
  Widget _buildHeader(bool isMicro) {
    final bool canUndo = _tabIndex == 0 ? _fillerEngine.canUndo : _findEngine.canUndo;
    final bool canRedo = _tabIndex == 0 ? _fillerEngine.canRedo : _findEngine.canRedo;
    return Wrap(
      spacing: 6, runSpacing: 4, alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Text(
          isMicro ? 'Tools' : 'Ripple Filler Cut & Find/Replace',
          style: TextStyle(color: StudioTokens.textPrimary, fontSize: isMicro ? 11 : 14, fontWeight: FontWeight.w700),
        ),
        Wrap(spacing: 4, children: <Widget>[
          _SafeGlassChip(icon: Icons.undo_rounded, enabled: canUndo, onTap: () => setState(() {
            if (_tabIndex == 0 ? _fillerEngine.undoLastCut(widget.controller) : _findEngine.undo(widget.controller)) {
              _statusMessage = 'Undid last batch.';
            }
          })),
          _SafeGlassChip(icon: Icons.redo_rounded, enabled: canRedo, onTap: () => setState(() {
            if (_tabIndex == 0 ? _fillerEngine.redoLastCut(widget.controller) : _findEngine.redo(widget.controller)) {
              _statusMessage = 'Redid last batch.';
            }
          })),
        ]),
      ],
    );
  }
  Widget _buildFillerTab(bool isMicro) {
    final List<FillerMatch> matches = _fillerEngine.detect(widget.controller.words);
    final int savedMs = _fillerEngine.computeTimeSavedMs(widget.controller.words, excludedWordIds: _excludedIds);
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(spacing: 6, runSpacing: 4, children: <Widget>[
          StudioBadgePill(label: '${matches.length} fillers', accent: StudioTokens.accentAmber),
          StudioBadgePill(label: '$savedMs ms saved', accent: StudioTokens.accentCyan),
        ]),
        SizedBox(height: isMicro ? 6 : 10),
        if (matches.isEmpty)
          const Text('No filler words detected.', style: TextStyle(color: StudioTokens.textSecondary, fontSize: 12))
        else
          Wrap(
            spacing: 4, runSpacing: 4,
            children: matches.map((FillerMatch m) {
              final bool selected = !_excludedIds.contains(m.word.id);
              return _SafeGlassChip(
                icon: selected ? Icons.check_circle_outline_rounded : Icons.remove_circle_outline,
                label: '${m.word.text} (${m.durationMs}ms)',
                active: selected, accent: StudioTokens.accentAmber,
                onTap: () => setState(() => selected ? _excludedIds.add(m.word.id) : _excludedIds.remove(m.word.id)),
              );
            }).toList(growable: false),
          ),
        SizedBox(height: isMicro ? 8 : 12),
        StudioGradientButton(
          label: isMicro ? 'Cut All' : 'Ripple Cut All',
          icon: Icons.content_cut_rounded,
          compact: isMicro,
          onPressed: () {
            final RippleCutResult r = _fillerEngine.rippleCutAll(widget.controller, excludedWordIds: _excludedIds);
            setState(() {
              _excludedIds.clear();
              _statusMessage = r.removedCount > 0 ? 'Cut ${r.removedCount} filler(s), saved ${r.savedMs} ms.' : 'No selected fillers to cut.';
            });
          },
        ),
      ],
    );
  }
  Widget _buildFindTab(bool isMicro) {
    final TranscriptFindResult res = _findEngine.find(
      widget.controller.words, query: _queryController.text, useRegex: _useRegex, caseSensitive: _caseSensitive,
    );
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        TextField(
          controller: _queryController, onChanged: (_) => setState(() => _statusMessage = null),
          style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12),
          decoration: const InputDecoration(labelText: 'Find', isDense: true, border: OutlineInputBorder()),
        ),
        const SizedBox(height: 6),
        TextField(
          controller: _replaceController,
          style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12),
          decoration: const InputDecoration(labelText: 'Replace with', isDense: true, border: OutlineInputBorder()),
        ),
        const SizedBox(height: 6),
        Wrap(spacing: 6, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
          _SafeGlassChip(icon: Icons.code_rounded, label: 'Regex', active: _useRegex, onTap: () => setState(() => _useRegex = !_useRegex)),
          _SafeGlassChip(icon: Icons.text_fields_rounded, label: 'Aa', active: _caseSensitive, onTap: () => setState(() => _caseSensitive = !_caseSensitive)),
          StudioBadgePill(label: res.isValid ? '${res.count} matches' : 'Invalid regex', accent: res.isValid ? StudioTokens.accentCyan : StudioTokens.accentRose),
        ]),
        if (!res.isValid) Padding(
          padding: const EdgeInsets.only(top: 4),
          child: Text(res.errorMessage!, style: const TextStyle(color: StudioTokens.accentRose, fontSize: 11)),
        ),
        const SizedBox(height: 8),
        Wrap(spacing: 6, runSpacing: 6, children: <Widget>[
          _SafeGlassChip(
            icon: Icons.find_replace_rounded, label: 'Replace', enabled: res.isValid && res.count > 0,
            onTap: () {
              final bool ok = _findEngine.replaceOne(
                widget.controller, query: _queryController.text, replacement: _replaceController.text,
                useRegex: _useRegex, caseSensitive: _caseSensitive,
              );
              if (ok) setState(() => _statusMessage = 'Replaced 1 match.');
            },
          ),
          StudioGradientButton(
            label: 'Replace All', icon: Icons.done_all_rounded, compact: isMicro,
            onPressed: () {
              final ReplaceAllResult r = _findEngine.replaceAll(
                widget.controller, query: _queryController.text, replacement: _replaceController.text,
                useRegex: _useRegex, caseSensitive: _caseSensitive,
              );
              setState(() => _statusMessage = r.isValid ? 'Replaced ${r.replacedCount} match(es).' : r.errorMessage);
            },
          ),
        ]),
      ],
    );
  }
}

class _SafeGlassChip extends StatelessWidget {
  const _SafeGlassChip({required this.icon, this.label, required this.onTap, this.active = false, this.enabled = true, this.accent = StudioTokens.accentCyan});
  final IconData icon;
  final String? label;
  final VoidCallback onTap;
  final bool active;
  final bool enabled;
  final Color accent;
  @override
  Widget build(BuildContext context) {
    final Color fg = !enabled ? StudioTokens.textMuted.withValues(alpha: 0.45) : (active ? accent : StudioTokens.textPrimary);
    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: enabled ? onTap : null,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: label == null ? 6 : 8, vertical: 4),
          decoration: BoxDecoration(
            color: active ? accent.withValues(alpha: 0.16) : Colors.white.withValues(alpha: enabled ? 0.06 : 0.025),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: active ? accent.withValues(alpha: 0.55) : StudioTokens.borderGlass, width: 0.85),
          ),
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
            Icon(icon, size: 12.5, color: fg),
            if (label != null) ...<Widget>[
              const SizedBox(width: 4),
              Flexible(child: Text(label!, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: fg, fontSize: 10.5, fontWeight: FontWeight.w600))),
            ],
          ]),
        ),
      ),
    );
  }
}
