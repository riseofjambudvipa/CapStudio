import '../database/schemas/word.dart';
import 'text_layout_utils.dart';

class AssPosition {
  final double x;
  final double y;
  
  const AssPosition(this.x, this.y);
}

class AssPositionUtils {
  /// Shared coordinate layout computation used by both standalone and burned-in ASS generators.
  static AssPosition calculatePosition({
    required double projectWidth,
    required double projectHeight,
    required double styleTop,
    double styleLeft = 50.0,
    required String fontFamily,
    required double fontSize,
    required String fontWeight,
    required double? letterSpacing,
    required List<WordSchema> words,
    String textTransform = 'none',
    bool punctuationEnabled = true,
    String emojiPosition = 'top',
  }) {
    final safeWidth = projectWidth > 0 ? projectWidth : 1080.0;
    final safeHeight = projectHeight > 0 ? projectHeight : 1920.0;
    final double exportScale = (safeHeight / 640.0).clamp(0.1, 10.0);
    final double assFontSize = (fontSize > 0 ? fontSize : 24.0) * exportScale;
    final double captionMaxW = safeWidth * 0.80;

    // 1. Check if chunk has emoji
    WordSchema? emojiWord;
    final normPos = emojiPosition.trim().toLowerCase().replaceAll(' ', '_');
    if (normPos != 'none') {
      for (final w in words) {
        if (w.emoji != null && w.emoji!.isNotEmpty && w.emoji != 'none') {
          emojiWord = w;
          break;
        }
      }
    }

    // 2. Wrap words into lines
    final lines = TextLayoutUtils.splitWordsIntoLines(
      words: words,
      fontFamily: fontFamily,
      fontSize: fontSize * exportScale,
      fontWeight: fontWeight,
      letterSpacing: (letterSpacing ?? 0.0) * exportScale,
      maxPixelWidth: captionMaxW,
      textTransform: textTransform,
      punctuationEnabled: punctuationEnabled,
    );

    // 3. Compute vertical center for text
    final double T = lines.length * (assFontSize + 4.0 * exportScale);
    final double topFraction = (styleTop / 100.0).clamp(0.05, 0.95);

    double yTextCenter;
    if (emojiWord != null && (normPos == 'top' || normPos == 'auto' || normPos.isEmpty)) {
      final double E = 80.0 * exportScale;
      final double G = 12.0 * exportScale;
      final double H = E + G + T;
      final double yTop = (projectHeight - H) * topFraction;
      yTextCenter = yTop + E + G + T / 2.0;
    } else if (emojiWord != null && normPos == 'bottom') {
      final double E = 80.0 * exportScale;
      final double G = 12.0 * exportScale;
      final double H = T + G + E;
      final double yTop = (projectHeight - H) * topFraction;
      yTextCenter = yTop + T / 2.0;
    } else {
      final double H = T;
      final double yTop = (projectHeight - H) * topFraction;
      yTextCenter = yTop + T / 2.0;
    }

    // 4. Compute horizontal center for text using style.left
    final double leftFraction = (styleLeft / 100.0).clamp(0.05, 0.95);
    final double xTextCenter = safeWidth * leftFraction;

    return AssPosition(xTextCenter, yTextCenter);
  }
}
