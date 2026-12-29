// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import '../editor_studio_controller.dart';

/// Grouped caption phrase chunk for v1.0-parity Caption List editing.
class CaptionChunk {
  const CaptionChunk({
    required this.chunkIndex,
    required this.words,
    required this.startMs,
    required this.endMs,
    this.speaker = 'Speaker 1',
    this.transitionId = 'paper_slide',
    this.isHidden = false,
  });

  final int chunkIndex;
  final List<CaptionWord> words;
  final int startMs;
  final int endMs;
  final String speaker;
  final String transitionId;
  final bool isHidden;

  String get joinedText => words.map((CaptionWord w) => w.text).join(' ');

  String get firstEmoji {
    for (final CaptionWord w in words) {
      if (w.emoji.trim().isNotEmpty) return w.emoji.trim();
    }
    return '';
  }

  String get firstSfx {
    for (final CaptionWord w in words) {
      if (w.sfx.trim().isNotEmpty) return w.sfx.trim();
    }
    return '';
  }
}

/// Pure-Dart chunk grouping engine with pause-gap, punctuation, speaker, and
/// monotonic non-overlap clamping.
class CaptionChunkEngine {
  const CaptionChunkEngine._();

  static final RegExp _punctuationOnly = RegExp(r'^[,.;:!?]+$');
  static final RegExp _sentenceEnd = RegExp(r'[.!?]$');

  /// Groups [words] into displayable [CaptionChunk]s.
  static List<CaptionChunk> buildChunks(
    List<CaptionWord> words, {
    int maxWordsPerChunk = 4,
    int maxLineChars = 28,
    int pauseGapMs = 400,
    Set<String> forcedBreakIds = const <String>{},
    Map<String, String> speakerByWordId = const <String, String>{},
    Map<int, String> transitionByChunkIndex = const <int, String>{},
    Set<int> hiddenChunkIndices = const <int>{},
  }) {
    if (words.isEmpty) return const <CaptionChunk>[];

    final List<List<CaptionWord>> rawGroups = <List<CaptionWord>>[];
    List<CaptionWord> current = <CaptionWord>[];
    int currentChars = 0;

    void flush() {
      if (current.isEmpty) return;
      rawGroups.add(List<CaptionWord>.unmodifiable(current));
      current = <CaptionWord>[];
      currentChars = 0;
    }

    for (int i = 0; i < words.length; i++) {
      final CaptionWord word = words[i];
      if (current.isNotEmpty) {
        final CaptionWord prev = current.last;
        final String prevSpeaker = speakerByWordId[prev.id] ?? 'Speaker 1';
        final String nextSpeaker = speakerByWordId[word.id] ?? 'Speaker 1';
        final bool isPunct = _punctuationOnly.hasMatch(word.text.trim());
        final bool gapFlush = (word.startMs - prev.endMs) >= pauseGapMs;
        final bool speakerFlush = prevSpeaker != nextSpeaker;
        final bool forcedFlush = forcedBreakIds.contains(word.id);
        final bool countFlush = current.length >= maxWordsPerChunk;
        final bool charFlush = (currentChars + 1 + word.text.length) > maxLineChars;

        if (!isPunct && (forcedFlush || speakerFlush || gapFlush || countFlush || charFlush)) {
          flush();
        }
      }

      current.add(word);
      currentChars += (current.length == 1 ? 0 : 1) + word.text.length;

      if (_sentenceEnd.hasMatch(word.text.trim())) {
        flush();
      }
    }
    flush();

    // Monotonic non-overlap clamping across chunks.
    final List<CaptionChunk> result = <CaptionChunk>[];
    int prevEnd = 0;
    for (int i = 0; i < rawGroups.length; i++) {
      final List<CaptionWord> grp = rawGroups[i];
      int start = grp.first.startMs;
      int end = grp.last.endMs;
      if (i > 0 && start < prevEnd) {
        start = prevEnd;
      }
      if (end < start) {
        end = start;
      }
      prevEnd = end;
      final String speaker = speakerByWordId[grp.first.id] ?? 'Speaker 1';
      final String transitionId = transitionByChunkIndex[i] ?? 'paper_slide';
      result.add(
        CaptionChunk(
          chunkIndex: i,
          words: grp,
          startMs: start,
          endMs: end,
          speaker: speaker,
          transitionId: transitionId,
          isHidden: hiddenChunkIndices.contains(i),
        ),
      );
    }
    return List<CaptionChunk>.unmodifiable(result);
  }

  /// Binary search returning the index of the chunk active at [playheadMs].
  static int activeChunkIndex(List<CaptionChunk> chunks, int playheadMs) {
    if (chunks.isEmpty) return -1;
    int lo = 0;
    int hi = chunks.length - 1;
    while (lo <= hi) {
      final int mid = (lo + hi) >> 1;
      final CaptionChunk c = chunks[mid];
      if (playheadMs < c.startMs) {
        hi = mid - 1;
      } else if (playheadMs >= c.endMs) {
        lo = mid + 1;
      } else {
        return mid;
      }
    }
    if (playheadMs >= chunks.last.endMs) return chunks.length - 1;
    return lo.clamp(0, chunks.length - 1);
  }

  /// Formats a millisecond range like `0.58s → 1.35s`.
  static String formatRange(int startMs, int endMs) {
    final String s = (startMs / 1000.0).toStringAsFixed(2);
    final String e = (endMs / 1000.0).toStringAsFixed(2);
    return '${s}s → ${e}s';
  }
}
