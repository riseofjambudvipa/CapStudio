// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import '../../../core/theme/studio_glass_theme.dart';
import '../editor_studio_controller.dart';


part 'filler_find_replace_dialog.dart';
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

