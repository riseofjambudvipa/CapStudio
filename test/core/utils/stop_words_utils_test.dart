// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/utils/stop_words_utils.dart';

void main() {
  group('StopWordsUtils Tests', () {
    test('filters English auxiliary verbs and pronouns correctly', () {
      expect(StopWordsUtils.isStopWord('was'), isTrue);
      expect(StopWordsUtils.isStopWord('were'), isTrue);
      expect(StopWordsUtils.isStopWord('been'), isTrue);
      expect(StopWordsUtils.isStopWord('when'), isTrue);
      expect(StopWordsUtils.isStopWord('younger'), isTrue);
      expect(StopWordsUtils.isStopWord('with'), isTrue);
      expect(StopWordsUtils.isStopWord('from'), isTrue);
      expect(StopWordsUtils.isStopWord('that'), isTrue);
      expect(StopWordsUtils.isStopWord('this'), isTrue);
      expect(StopWordsUtils.isStopWord('and'), isTrue);
      expect(StopWordsUtils.isStopWord('the'), isTrue);
      expect(StopWordsUtils.isStopWord('a'), isTrue);
      expect(StopWordsUtils.isStopWord('i'), isTrue);
    });

    test('preserves high-salience content keywords across English', () {
      expect(StopWordsUtils.isStopWord('puzzle'), isFalse);
      expect(StopWordsUtils.isStopWord('puzzles'), isFalse);
      expect(StopWordsUtils.isStopWord('building'), isFalse);
      expect(StopWordsUtils.isStopWord('scratch'), isFalse);
      expect(StopWordsUtils.isStopWord('curiosity'), isFalse);
      expect(StopWordsUtils.isStopWord('ideas'), isFalse);
      expect(StopWordsUtils.isStopWord('passion'), isFalse);
      expect(StopWordsUtils.isStopWord('creating'), isFalse);
      expect(StopWordsUtils.isStopWord('money'), isFalse);
      expect(StopWordsUtils.isStopWord('fire'), isFalse);
      expect(StopWordsUtils.isStopWord('rocket'), isFalse);
      expect(StopWordsUtils.isStopWord('win'), isFalse);
    });

    test('filters multilingual stop words in Spanish, French, German, and Hindi', () {
      // Spanish
      expect(StopWordsUtils.isStopWord('para'), isTrue);
      expect(StopWordsUtils.isStopWord('como'), isTrue);
      expect(StopWordsUtils.isStopWord('donde'), isTrue);
      expect(StopWordsUtils.isStopWord('estaba'), isTrue);

      // French
      expect(StopWordsUtils.isStopWord('dans'), isTrue);
      expect(StopWordsUtils.isStopWord('pour'), isTrue);
      expect(StopWordsUtils.isStopWord('avec'), isTrue);
      expect(StopWordsUtils.isStopWord('quand'), isTrue);

      // German
      expect(StopWordsUtils.isStopWord('oder'), isTrue);
      expect(StopWordsUtils.isStopWord('durch'), isTrue);
      expect(StopWordsUtils.isStopWord('waren'), isTrue);

      // Hindi
      expect(StopWordsUtils.isStopWord('lekin'), isTrue);
      expect(StopWordsUtils.isStopWord('kyunki'), isTrue);
      expect(StopWordsUtils.isStopWord('hamaara'), isTrue);
    });

    test('handles punctuation, empty, and null strings safely', () {
      expect(StopWordsUtils.isStopWord(null), isTrue);
      expect(StopWordsUtils.isStopWord(''), isTrue);
      expect(StopWordsUtils.isStopWord('   '), isTrue);
      expect(StopWordsUtils.isStopWord('...'), isTrue);
      expect(StopWordsUtils.isStopWord('younger,'), isTrue);
      expect(StopWordsUtils.isStopWord('was!'), isTrue);
    });
  });
}
