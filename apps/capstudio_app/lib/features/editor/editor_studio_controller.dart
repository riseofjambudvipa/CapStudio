// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

import 'caption_style_registry.dart';

/// Immutable word-level caption token with timing, emoji badge, and SFX cue.
class CaptionWord {
  /// Creates a word-level caption token.
  const CaptionWord({
    required this.id,
    required this.text,
    required this.startMs,
    required this.endMs,
    this.emoji = '',
    this.sfx = '',
  });

  final String id;
  final String text;
  final int startMs;
  final int endMs;
  final String emoji;
  final String sfx;

  /// Duration of this word in milliseconds.
  int get durationMs => (endMs - startMs).clamp(0, 600000);

  /// Returns a copy with updated fields.
  CaptionWord copyWith({
    String? id,
    String? text,
    int? startMs,
    int? endMs,
    String? emoji,
    String? sfx,
  }) {
    return CaptionWord(
      id: id ?? this.id,
      text: text ?? this.text,
      startMs: startMs ?? this.startMs,
      endMs: endMs ?? this.endMs,
      emoji: emoji ?? this.emoji,
      sfx: sfx ?? this.sfx,
    );
  }
}

class _EditorSnapshot {
  const _EditorSnapshot({
    required this.words,
    required this.selectedStyleId,
    required this.fontScale,
    required this.strokeWidth,
    required this.uppercase,
    required this.autoFillSfx,
  });

  final List<CaptionWord> words;
  final String selectedStyleId;
  final double fontScale;
  final double strokeWidth;
  final bool uppercase;
  final bool autoFillSfx;
}

/// Default demo words pre-loaded in the Editor Studio.
const List<CaptionWord> kDefaultEditorWords = <CaptionWord>[
  CaptionWord(id: 'w1', text: 'Build', startMs: 0, endMs: 450, emoji: '🚀', sfx: 'Impact Boom'),
  CaptionWord(id: 'w2', text: 'viral', startMs: 450, endMs: 900, emoji: '🔥', sfx: 'Soft Pop'),
  CaptionWord(id: 'w3', text: 'kinetic', startMs: 900, endMs: 1400, emoji: '⚡', sfx: 'Whoosh Soft'),
  CaptionWord(id: 'w4', text: 'captions', startMs: 1400, endMs: 1950, emoji: '🎬', sfx: 'Soft Pop'),
  CaptionWord(id: 'w5', text: 'in', startMs: 1950, endMs: 2250),
  CaptionWord(id: 'w6', text: 'CapStudio', startMs: 2250, endMs: 2950, emoji: '✨', sfx: 'Spark Chime'),
];

/// State controller for CapStudio's Editor Studio, Caption Styles, and Word Editor.
class EditorStudioController extends ChangeNotifier {
  /// Creates an editor controller with optional initial words and style ID.
  EditorStudioController({List<CaptionWord>? initialWords, String? initialStyleId})
      : _words = List<CaptionWord>.of(initialWords ?? kDefaultEditorWords),
        _selectedStyle = initialStyleId != null
            ? CaptionStyleRegistry.byId(initialStyleId)
            : CaptionStyleRegistry.defaultStyle {
    _strokeWidth = _selectedStyle.strokeWidth;
    _uppercase = _selectedStyle.uppercaseDefault;
  }

  static const int _maxHistory = 50;

  List<CaptionWord> _words;
  KineticCaptionStyle _selectedStyle;
  int _playheadMs = 500;
  double _fontScale = 1.0;
  late double _strokeWidth;
  late bool _uppercase;
  bool _autoFillSfx = false;
  String _styleSearchQuery = '';
  CaptionStyleCategory? _selectedCategory;
  int _idCounter = 100;

  final List<_EditorSnapshot> _undoStack = <_EditorSnapshot>[];
  final List<_EditorSnapshot> _redoStack = <_EditorSnapshot>[];

  List<CaptionWord> get words => List<CaptionWord>.unmodifiable(_words);
  KineticCaptionStyle get selectedStyle => _selectedStyle;
  int get playheadMs => _playheadMs;
  double get fontScale => _fontScale;
  double get strokeWidth => _strokeWidth;
  bool get uppercase => _uppercase;
  bool get autoFillSfx => _autoFillSfx;
  String get styleSearchQuery => _styleSearchQuery;
  CaptionStyleCategory? get selectedCategory => _selectedCategory;
  bool get canUndo => _undoStack.isNotEmpty;
  bool get canRedo => _redoStack.isNotEmpty;

  /// Total caption timeline duration in milliseconds.
  int get totalDurationMs {
    int maxEnd = 1000;
    for (final CaptionWord w in _words) {
      if (w.endMs > maxEnd) maxEnd = w.endMs;
    }
    return maxEnd;
  }

  /// Filtered kinetic caption styles matching current search & category.
  List<KineticCaptionStyle> get filteredStyles => CaptionStyleRegistry.filter(
        query: _styleSearchQuery,
        category: _selectedCategory,
      );

  /// Index of the word active at [playheadMs], or `-1` if [words] is empty.
  int get activeWordIndex {
    if (_words.isEmpty) return -1;
    for (int i = 0; i < _words.length; i++) {
      final CaptionWord w = _words[i];
      if (_playheadMs >= w.startMs && _playheadMs < w.endMs) return i;
    }
    return _playheadMs >= _words.last.endMs ? _words.length - 1 : 0;
  }

  /// Currently active [CaptionWord], or `null` if [words] is empty.
  CaptionWord? get activeWord {
    final int idx = activeWordIndex;
    return idx >= 0 && idx < _words.length ? _words[idx] : null;
  }

  /// Up to 4 words forming the active phrase window around [activeWordIndex].
  List<CaptionWord> get visiblePhraseWords {
    if (_words.isEmpty) return const <CaptionWord>[];
    final int idx = activeWordIndex.clamp(0, _words.length - 1);
    final int chunkStart = (idx ~/ 4) * 4;
    final int chunkEnd = (chunkStart + 4).clamp(0, _words.length);
    return _words.sublist(chunkStart, chunkEnd);
  }

  /// Count of words that currently have a non-empty SFX cue.
  int get sfxAssignedCount =>
      _words.where((CaptionWord w) => w.sfx.trim().isNotEmpty).length;

  /// Moves the playhead to [ms], clamped to `0..=totalDurationMs`.
  void setPlayheadMs(int ms) {
    final int clamped = ms.clamp(0, totalDurationMs);
    if (clamped == _playheadMs) return;
    _playheadMs = clamped;
    notifyListeners();
  }

  /// Updates the gallery search query.
  void setStyleSearchQuery(String query) {
    if (_styleSearchQuery == query) return;
    _styleSearchQuery = query;
    notifyListeners();
  }

  /// Updates the gallery category filter (`null` shows all 120 styles).
  void setSelectedCategory(CaptionStyleCategory? category) {
    if (_selectedCategory == category) return;
    _selectedCategory = category;
    notifyListeners();
  }

  /// Selects a style by [styleId] from [CaptionStyleRegistry].
  void selectStyle(String styleId) {
    final KineticCaptionStyle next = CaptionStyleRegistry.byId(styleId);
    if (next.id == _selectedStyle.id) return;
    _pushUndo();
    _selectedStyle = next;
    _strokeWidth = next.strokeWidth;
    _uppercase = next.uppercaseDefault;
    if (_autoFillSfx) _applyAutoSfxInPlace();
    notifyListeners();
  }

  /// Sets customizer font scale (`0.6..=2.0`).
  void setFontScale(double value) {
    final double clamped = value.clamp(0.6, 2.0);
    if ((clamped - _fontScale).abs() < 0.001) return;
    _pushUndo();
    _fontScale = clamped;
    notifyListeners();
  }

  /// Sets customizer stroke width (`0.0..=8.0`).
  void setStrokeWidth(double value) {
    final double clamped = value.clamp(0.0, 8.0);
    if ((clamped - _strokeWidth).abs() < 0.001) return;
    _pushUndo();
    _strokeWidth = clamped;
    notifyListeners();
  }

  /// Sets customizer uppercase override.
  void setUppercase(bool value) {
    if (_uppercase == value) return;
    _pushUndo();
    _uppercase = value;
    notifyListeners();
  }

  /// Resets customizer overrides back to the active style defaults.
  void resetCustomizer() {
    _pushUndo();
    _fontScale = 1.0;
    _strokeWidth = _selectedStyle.strokeWidth;
    _uppercase = _selectedStyle.uppercaseDefault;
    notifyListeners();
  }

  /// Toggles Auto-Fill SFX and immediately populates missing SFX when enabled.
  void toggleAutoFillSfx([bool? enabled]) {
    final bool next = enabled ?? !_autoFillSfx;
    if (next == _autoFillSfx) return;
    _pushUndo();
    _autoFillSfx = next;
    if (_autoFillSfx) _applyAutoSfxInPlace();
    notifyListeners();
  }

  /// Explicitly runs context-aware Auto-SFX assignment across all words.
  void applyAutoFillSfx() {
    if (_words.isEmpty) return;
    _pushUndo();
    _applyAutoSfxInPlace(overwriteExisting: true);
    notifyListeners();
  }

  /// Appends a new caption word at the end of the timeline.
  CaptionWord? addWord({
    required String text,
    int durationMs = 500,
    String emoji = '',
    String sfx = '',
  }) {
    final String cleaned = text.trim();
    if (cleaned.isEmpty) return null;
    _pushUndo();
    final int start = _words.isEmpty ? 0 : _words.last.endMs;
    final int safeDur = durationMs.clamp(100, 10000);
    final String resolvedSfx = sfx.trim().isNotEmpty
        ? sfx.trim()
        : (_autoFillSfx ? _inferSfx(cleaned, emoji.trim()) : '');
    final CaptionWord created = CaptionWord(
      id: 'w_${++_idCounter}',
      text: cleaned,
      startMs: start,
      endMs: start + safeDur,
      emoji: emoji.trim(),
      sfx: resolvedSfx,
    );
    _words = <CaptionWord>[..._words, created];
    notifyListeners();
    return created;
  }

  /// Updates an existing word's text, emoji, SFX, or timing bounds.
  bool updateWord(
    String id, {
    String? text,
    String? emoji,
    String? sfx,
    int? startMs,
    int? endMs,
  }) {
    final int idx = _words.indexWhere((CaptionWord w) => w.id == id);
    if (idx < 0) return false;
    final CaptionWord current = _words[idx];
    final String nextText = text != null ? text.trim() : current.text;
    if (nextText.isEmpty) return false;
    final int nextStart = (startMs ?? current.startMs).clamp(0, 3600000);
    final int nextEnd = (endMs ?? current.endMs).clamp(nextStart + 50, 3600000);

    _pushUndo();
    final List<CaptionWord> updated = List<CaptionWord>.of(_words);
    updated[idx] = current.copyWith(
      text: nextText,
      startMs: nextStart,
      endMs: nextEnd,
      emoji: emoji != null ? emoji.trim() : current.emoji,
      sfx: sfx != null ? sfx.trim() : current.sfx,
    );
    _words = updated;
    notifyListeners();
    return true;
  }

  /// Splits a word into two consecutive timed words.
  bool splitWord(String id) {
    final int idx = _words.indexWhere((CaptionWord w) => w.id == id);
    if (idx < 0 || _words[idx].durationMs < 100) return false;
    _pushUndo();
    final CaptionWord target = _words[idx];
    final int midMs = target.startMs + (target.durationMs ~/ 2);
    final List<String> parts = target.text.split(RegExp(r'\s+'));
    final String firstText;
    final String secondText;
    if (parts.length > 1) {
      final int splitAt = parts.length ~/ 2;
      firstText = parts.sublist(0, splitAt).join(' ');
      secondText = parts.sublist(splitAt).join(' ');
    } else if (target.text.length >= 2) {
      final int half = target.text.length ~/ 2;
      firstText = target.text.substring(0, half);
      secondText = target.text.substring(half);
    } else {
      firstText = target.text;
      secondText = '${target.text}+';
    }
    final CaptionWord first = target.copyWith(text: firstText, endMs: midMs);
    final CaptionWord second = CaptionWord(
      id: 'w_${++_idCounter}',
      text: secondText,
      startMs: midMs,
      endMs: target.endMs,
      sfx: _autoFillSfx ? _inferSfx(secondText, '') : '',
    );
    final List<CaptionWord> next = List<CaptionWord>.of(_words)
      ..replaceRange(idx, idx + 1, <CaptionWord>[first, second]);
    _words = next;
    notifyListeners();
    return true;
  }

  /// Deletes a word by [id].
  bool deleteWord(String id) {
    final int idx = _words.indexWhere((CaptionWord w) => w.id == id);
    if (idx < 0) return false;
    _pushUndo();
    _words = List<CaptionWord>.of(_words)..removeAt(idx);
    if (_playheadMs > totalDurationMs) _playheadMs = totalDurationMs;
    notifyListeners();
    return true;
  }

  /// Restores the previous snapshot from the undo stack.
  bool undo() {
    if (_undoStack.isEmpty) return false;
    _redoStack.add(_captureSnapshot());
    _restoreSnapshot(_undoStack.removeLast());
    notifyListeners();
    return true;
  }

  /// Re-applies the most recently undone snapshot.
  bool redo() {
    if (_redoStack.isEmpty) return false;
    _undoStack.add(_captureSnapshot());
    _restoreSnapshot(_redoStack.removeLast());
    notifyListeners();
    return true;
  }

  /// Generates a valid SubRip (`.srt`) caption export string grouped into cues.
  String exportSrt({int wordsPerCue = 4}) {
    if (_words.isEmpty) return '';
    final int groupSize = wordsPerCue.clamp(1, 12);
    final StringBuffer buffer = StringBuffer();
    int cueIndex = 1;
    for (int i = 0; i < _words.length; i += groupSize) {
      final List<CaptionWord> chunk =
          _words.sublist(i, (i + groupSize).clamp(0, _words.length));
      final String line = chunk.map((CaptionWord w) {
        final String token = _uppercase ? w.text.toUpperCase() : w.text;
        return w.emoji.isNotEmpty ? '$token ${w.emoji}' : token;
      }).join(' ');
      if (cueIndex > 1) buffer.writeln();
      buffer.writeln(cueIndex);
      buffer.writeln('${_formatSrtTime(chunk.first.startMs)} --> ${_formatSrtTime(chunk.last.endMs)}');
      buffer.writeln(line);
      cueIndex++;
    }
    return buffer.toString().trimRight();
  }

  void _applyAutoSfxInPlace({bool overwriteExisting = false}) {
    _words = _words.map((CaptionWord w) {
      if (!overwriteExisting && w.sfx.trim().isNotEmpty) return w;
      return w.copyWith(sfx: _inferSfx(w.text, w.emoji));
    }).toList(growable: false);
  }

  String _inferSfx(String text, String emoji) {
    final String lower = text.toLowerCase();
    if (lower.endsWith('!') ||
        lower.contains('boom') ||
        lower.contains('viral') ||
        lower.contains('build')) {
      return 'Impact Boom';
    }
    if (emoji.isNotEmpty) return 'Pop Crisp';
    if (lower.length >= 7) return 'Whoosh Soft';
    return _selectedStyle.defaultSfx;
  }

  _EditorSnapshot _captureSnapshot() => _EditorSnapshot(
        words: List<CaptionWord>.of(_words),
        selectedStyleId: _selectedStyle.id,
        fontScale: _fontScale,
        strokeWidth: _strokeWidth,
        uppercase: _uppercase,
        autoFillSfx: _autoFillSfx,
      );

  void _restoreSnapshot(_EditorSnapshot snapshot) {
    _words = List<CaptionWord>.of(snapshot.words);
    _selectedStyle = CaptionStyleRegistry.byId(snapshot.selectedStyleId);
    _fontScale = snapshot.fontScale;
    _strokeWidth = snapshot.strokeWidth;
    _uppercase = snapshot.uppercase;
    _autoFillSfx = snapshot.autoFillSfx;
    if (_playheadMs > totalDurationMs) _playheadMs = totalDurationMs;
  }

  void _pushUndo() {
    _undoStack.add(_captureSnapshot());
    if (_undoStack.length > _maxHistory) _undoStack.removeAt(0);
    _redoStack.clear();
  }

  static String _formatSrtTime(int totalMs) {
    final int safeMs = totalMs < 0 ? 0 : totalMs;
    final int h = safeMs ~/ 3600000;
    final int m = (safeMs % 3600000) ~/ 60000;
    final int s = (safeMs % 60000) ~/ 1000;
    final int ms = safeMs % 1000;
    return '${h.toString().padLeft(2, '0')}:${m.toString().padLeft(2, '0')}:'
        '${s.toString().padLeft(2, '0')},${ms.toString().padLeft(3, '0')}';
  }
}
