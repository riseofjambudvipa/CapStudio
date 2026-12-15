// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Word Panel Quality & Chapter Engine
// Module:      apps/capstudio_app/lib/features/editor/word_panel/word_panel_engine.dart
// Purpose:     Pure deterministic engines for Transcription Quality Cards and
//              YouTube-compliant multilingual Chapter Generator.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  Zero hardcoded OS paths; zero network dependencies; deterministic.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import '../editor_studio_controller.dart';

export 'word_panel_enrichment.dart';

/// Grade tier derived from a [TranscriptionQualityReport] score.
enum TranscriptionQualityGrade { studio, good, needsReview }

/// Diagnostic quality breakdown for a word-level caption transcript.
class TranscriptionQualityReport {
  /// Creates a transcription quality report.
  const TranscriptionQualityReport({
    required this.score,
    required this.grade,
    required this.wordCount,
    required this.wordsPerMinute,
    required this.overlapCount,
    required this.longGapCount,
    required this.microWordCount,
    required this.emojiCoveragePercent,
    required this.sfxCoveragePercent,
    required this.hints,
  });

  final int score;
  final TranscriptionQualityGrade grade;
  final int wordCount;
  final int wordsPerMinute;
  final int overlapCount;
  final int longGapCount;
  final int microWordCount;
  final int emojiCoveragePercent;
  final int sfxCoveragePercent;
  final List<String> hints;

  /// Human-readable label for [grade].
  String get gradeLabel {
    switch (grade) {
      case TranscriptionQualityGrade.studio:
        return 'Studio Ready';
      case TranscriptionQualityGrade.good:
        return 'Good';
      case TranscriptionQualityGrade.needsReview:
        return 'Needs Review';
    }
  }
}

/// Evaluates word-level caption timing, pacing, and enrichment quality.
class TranscriptionQualityAnalyzer {
  const TranscriptionQualityAnalyzer._();

  /// Analyzes [words] and returns a deterministic [TranscriptionQualityReport].
  static TranscriptionQualityReport analyze(List<CaptionWord> words) {
    if (words.isEmpty) {
      return const TranscriptionQualityReport(
        score: 0,
        grade: TranscriptionQualityGrade.needsReview,
        wordCount: 0,
        wordsPerMinute: 0,
        overlapCount: 0,
        longGapCount: 0,
        microWordCount: 0,
        emojiCoveragePercent: 0,
        sfxCoveragePercent: 0,
        hints: <String>['Add or import words to analyze caption quality.'],
      );
    }

    int overlapCount = 0;
    int longGapCount = 0;
    int microWordCount = 0;
    int emojiCount = 0;
    int sfxCount = 0;
    int maxEndMs = 0;

    for (int i = 0; i < words.length; i++) {
      final CaptionWord w = words[i];
      if (w.endMs > maxEndMs) {
        maxEndMs = w.endMs;
      }
      if (w.durationMs < 80) {
        microWordCount++;
      }
      if (w.emoji.trim().isNotEmpty) {
        emojiCount++;
      }
      if (w.sfx.trim().isNotEmpty) {
        sfxCount++;
      }
      if (i > 0) {
        final int delta = w.startMs - words[i - 1].endMs;
        if (delta < 0) {
          overlapCount++;
        } else if (delta > 1200) {
          longGapCount++;
        }
      }
    }

    final double minutes = maxEndMs > 0 ? maxEndMs / 60000.0 : 0.0;
    final int wpm = minutes > 0 ? (words.length / minutes).round() : 0;
    final int emojiPct = ((emojiCount * 100) / words.length).round();
    final int sfxPct = ((sfxCount * 100) / words.length).round();

    int score = 100;
    score -= overlapCount * 18;
    score -= microWordCount * 8;
    score -= longGapCount * 5;
    if (wpm > 240 || (wpm > 0 && wpm < 70)) {
      score -= 10;
    }
    if (sfxPct == 0) {
      score -= 6;
    }
    score = score.clamp(0, 100);

    final List<String> hints = <String>[];
    if (overlapCount > 0) {
      hints.add('Fix $overlapCount overlapping word timing(s).');
    }
    if (microWordCount > 0) {
      hints.add('Review $microWordCount ultra-short word(s) under 80ms.');
    }
    if (longGapCount > 0) {
      hints.add('Trim $longGapCount silence gap(s) over 1.2s for tighter pacing.');
    }
    if (sfxPct == 0) {
      hints.add('Run Auto-Fill Sounds to add kinetic caption audio cues.');
    }
    if (hints.isEmpty) {
      hints.add('Timing, pacing, and audio cues are broadcast-ready.');
    }

    final TranscriptionQualityGrade grade = score >= 85
        ? TranscriptionQualityGrade.studio
        : (score >= 65
            ? TranscriptionQualityGrade.good
            : TranscriptionQualityGrade.needsReview);

    return TranscriptionQualityReport(
      score: score,
      grade: grade,
      wordCount: words.length,
      wordsPerMinute: wpm,
      overlapCount: overlapCount,
      longGapCount: longGapCount,
      microWordCount: microWordCount,
      emojiCoveragePercent: emojiPct,
      sfxCoveragePercent: sfxPct,
      hints: List<String>.unmodifiable(hints),
    );
  }
}

/// YouTube-compatible video chapter marker.
class ChapterMarker {
  /// Creates a chapter marker.
  const ChapterMarker({
    required this.id,
    required this.title,
    required this.startMs,
    required this.endMs,
    this.summary = '',
  });

  final String id;
  final String title;
  final int startMs;
  final int endMs;
  final String summary;

  /// Formats [startMs] into YouTube `MM:SS` or `H:MM:SS` notation.
  String get timestamp => formatMs(startMs);

  /// Formats milliseconds into YouTube timestamp text.
  static String formatMs(int ms) {
    final int safeSec = (ms < 0 ? 0 : ms) ~/ 1000;
    final int h = safeSec ~/ 3600;
    final int m = (safeSec % 3600) ~/ 60;
    final int s = safeSec % 60;
    if (h > 0) {
      return '$h:${m.toString().padLeft(2, '0')}:${s.toString().padLeft(2, '0')}';
    }
    return '${m.toString().padLeft(2, '0')}:${s.toString().padLeft(2, '0')}';
  }

  /// Renders [chapters] into copy-ready YouTube description chapter lines.
  static String formatForYouTube(List<ChapterMarker> chapters) {
    if (chapters.isEmpty) {
      return '';
    }
    final StringBuffer out = StringBuffer();
    for (final ChapterMarker ch in chapters) {
      out.writeln('${ch.timestamp} ${ch.title}');
    }
    return out.toString().trim();
  }
}

/// Multilingual topic-shift & pause-based YouTube Chapter Generator.
class ChapterGenerator {
  const ChapterGenerator._();

  static const List<String> _transitionTriggers = <String>[
    'first',
    'second',
    'third',
    'next',
    'finally',
    'step',
    'tip',
    'secret',
    'solution',
    'problem',
    'summary',
    'conclusion',
    'pehla',
    'dusra',
    'tisra',
    'aakhri',
    'trick',
    'paso',
    'finalmente',
  ];

  /// Generates deterministic chapters starting at `00:00`.
  ///
  /// Returns an empty list if [words] is empty or [minChapterMs] is invalid.
  static List<ChapterMarker> generate(
    List<CaptionWord> words, {
    int minChapterMs = 10000,
  }) {
    if (words.isEmpty || minChapterMs < 1000) {
      return const <ChapterMarker>[];
    }

    final int totalEndMs = words
        .map((CaptionWord w) => w.endMs)
        .fold<int>(0, (int a, int b) => a > b ? a : b);
    if (totalEndMs <= 0) {
      return const <ChapterMarker>[];
    }

    final List<int> splitIndices = <int>[0];
    int lastStartMs = 0;

    for (int i = 1; i < words.length; i++) {
      final CaptionWord current = words[i];
      final CaptionWord prev = words[i - 1];
      if (current.startMs - lastStartMs < minChapterMs) {
        continue;
      }

      final String lower = current.text.toLowerCase().replaceAll(
            RegExp(r'[^a-z0-9]'),
            '',
          );
      final bool hasKeyword = _transitionTriggers.contains(lower);
      final bool hasLongPause = (current.startMs - prev.endMs) >= 1500;
      if (hasKeyword || hasLongPause) {
        splitIndices.add(i);
        lastStartMs = current.startMs;
      }
    }

    final List<ChapterMarker> chapters = <ChapterMarker>[];
    for (int c = 0; c < splitIndices.length; c++) {
      final int startIdx = splitIndices[c];
      final int endIdx =
          c + 1 < splitIndices.length ? splitIndices[c + 1] : words.length;
      final List<CaptionWord> slice = words.sublist(startIdx, endIdx);
      final int startMs = c == 0 ? 0 : slice.first.startMs;
      final int endMs = slice.last.endMs;
      final String title = c == 0 ? 'Intro' : _deriveTitle(slice, c + 1);
      final String summary =
          slice.take(8).map((CaptionWord w) => w.text).join(' ');

      chapters.add(
        ChapterMarker(
          id: 'ch_${c + 1}',
          title: title,
          startMs: startMs,
          endMs: endMs,
          summary: summary,
        ),
      );
    }

    return List<ChapterMarker>.unmodifiable(chapters);
  }

  static String _deriveTitle(List<CaptionWord> slice, int number) {
    final List<String> tokens = slice
        .take(3)
        .map((CaptionWord w) => w.text.trim())
        .where((String t) => t.isNotEmpty)
        .toList();
    if (tokens.isEmpty) {
      return 'Chapter $number';
    }
    final String joined = tokens.join(' ');
    return '${joined[0].toUpperCase()}${joined.substring(1)}';
  }
}
