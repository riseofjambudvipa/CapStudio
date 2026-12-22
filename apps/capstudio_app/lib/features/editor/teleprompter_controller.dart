// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

class TeleprompterMatchUpdate {
  const TeleprompterMatchUpdate({required this.cursorWordIndex, required this.matched, required this.similarityScore, required this.progressRatio});
  final int cursorWordIndex;
  final bool matched;
  final double similarityScore, progressRatio;
}

/// Pure-Dart normalized Levenshtein similarity in `[0.0, 1.0]` matching `strsim` semantics.
double normalizedLevenshteinSimilarity(String a, String b) {
  if (a == b) return 1.0;
  if (a.isEmpty || b.isEmpty) return 0.0;
  final List<int> ra = a.runes.toList(growable: false), rb = b.runes.toList(growable: false);
  List<int> prev = List<int>.generate(rb.length + 1, (int i) => i), curr = List<int>.filled(rb.length + 1, 0);
  for (int i = 1; i <= ra.length; i++) {
    curr[0] = i;
    for (int j = 1; j <= rb.length; j++) {
      curr[j] = math.min(math.min(curr[j - 1] + 1, prev[j] + 1), prev[j - 1] + (ra[i - 1] == rb[j - 1] ? 0 : 1));
    }
    final List<int> tmp = prev;
    prev = curr;
    curr = tmp;
  }
  return (1.0 - (prev[rb.length] / math.max(ra.length, rb.length))).clamp(0.0, 1.0).toDouble();
}

/// Voice-synced teleprompter controller with monotonic fuzzy ASR word tracking.
class VoiceTeleprompterController extends ChangeNotifier {
  VoiceTeleprompterController({
    String initialScript = 'Welcome back creators today we build fast offline kinetic captions in CapStudio',
    this.lookaheadWords = 12, this.minSimilarity = 0.72,
    double scrollSpeed = 1.0, double fontSize = 26.0, this._mirrorHorizontal = false,
  })  : _scriptText = initialScript, _scriptWords = _tokenizeForMatch(initialScript),
        _scrollSpeed = _clampDouble(scrollSpeed, minScrollSpeed, maxScrollSpeed, 1.0),
        _fontSize = _clampDouble(fontSize, minFontSize, maxFontSize, 26.0);

  static const double minScrollSpeed = 0.5, maxScrollSpeed = 2.5, minFontSize = 14.0, maxFontSize = 64.0;
  final int lookaheadWords;
  final double minSimilarity;
  String _scriptText;
  List<String> _scriptWords;
  int _currentWordIndex = 0;
  double _scrollSpeed, _fontSize, _lastSimilarity = 0.0;
  bool _mirrorHorizontal;

  String get scriptText => _scriptText;
  List<String> get scriptWords => List<String>.unmodifiable(_scriptWords);
  int get currentWordIndex => _currentWordIndex;
  double get scrollSpeed => _scrollSpeed;
  double get fontSize => _fontSize;
  bool get mirrorHorizontal => _mirrorHorizontal;
  double get lastSimilarity => _lastSimilarity;
  double get progressRatio => _scriptWords.length <= 1 ? (_scriptWords.isEmpty ? 0.0 : 1.0) : (_currentWordIndex / (_scriptWords.length - 1)).clamp(0.0, 1.0).toDouble();

  void setScript(String script) { _scriptText = script; _scriptWords = _tokenizeForMatch(script); reset(); }
  void toggleMirrorHorizontal() => setMirrorHorizontal(!_mirrorHorizontal);
  void reset() { _currentWordIndex = 0; _lastSimilarity = 0.0; notifyListeners(); }

  void setScrollSpeed(double speed) {
    final double clamped = _clampDouble(speed, minScrollSpeed, maxScrollSpeed, 1.0);
    if ((clamped - _scrollSpeed).abs() < 1e-6) return;
    _scrollSpeed = clamped;
    notifyListeners();
  }

  void setFontSize(double size) {
    final double clamped = _clampDouble(size, minFontSize, maxFontSize, 26.0);
    if ((clamped - _fontSize).abs() < 1e-6) return;
    _fontSize = clamped;
    notifyListeners();
  }

  void setMirrorHorizontal(bool mirror) {
    if (_mirrorHorizontal == mirror) return;
    _mirrorHorizontal = mirror;
    notifyListeners();
  }

  /// Advances [currentWordIndex] monotonically using fuzzy sliding-window ASR matching.
  TeleprompterMatchUpdate advanceWithAsr(String spokenTranscript) {
    final List<String> spoken = _tokenizeForMatch(spokenTranscript);
    if (spoken.isEmpty || _scriptWords.isEmpty) {
      return TeleprompterMatchUpdate(cursorWordIndex: _currentWordIndex, matched: false, similarityScore: 0.0, progressRatio: progressRatio);
    }
    final int tailLen = math.min(spoken.length, 3);
    final String tailPhrase = spoken.sublist(spoken.length - tailLen).join(' ');
    final int winEnd = math.min(_currentWordIndex + math.max(1, lookaheadWords), _scriptWords.length - 1);
    int bestEndIdx = _currentWordIndex;
    double bestScore = 0.0;
    for (int startIdx = _currentWordIndex; startIdx <= winEnd; startIdx++) {
      final int span = math.min(tailLen, _scriptWords.length - startIdx);
      final double score = normalizedLevenshteinSimilarity(tailPhrase, _scriptWords.sublist(startIdx, startIdx + span).join(' '));
      if (score > bestScore) { bestScore = score; bestEndIdx = math.min(startIdx + span - 1, _scriptWords.length - 1); }
    }
    _lastSimilarity = bestScore;
    if (bestScore >= minSimilarity && bestEndIdx >= _currentWordIndex) {
      _currentWordIndex = bestEndIdx;
      notifyListeners();
      return TeleprompterMatchUpdate(cursorWordIndex: _currentWordIndex, matched: true, similarityScore: bestScore, progressRatio: progressRatio);
    }
    return TeleprompterMatchUpdate(cursorWordIndex: _currentWordIndex, matched: false, similarityScore: bestScore, progressRatio: progressRatio);
  }
}

double _clampDouble(double v, double lo, double hi, double fallback) => (v.isNaN || !v.isFinite) ? fallback : v.clamp(lo, hi).toDouble();

List<String> _tokenizeForMatch(String input) => input
    .split(RegExp(r'\s+'))
    .map((String w) => w.replaceAll(RegExp(r'^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$', unicode: true), '').toLowerCase())
    .where((String w) => w.isNotEmpty)
    .toList(growable: false);
