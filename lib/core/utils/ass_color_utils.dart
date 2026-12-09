/// Shared hex-to-ASS-color conversion used across both burned-in video export
/// and standalone subtitle export pipelines.
///
/// Provides robust validation, RGB-to-BGR channel reordering, and alpha
/// channel inversion according to Advanced SubStation Alpha specifications.
class AssColorUtils {
  const AssColorUtils._();

  /// Fallback color returned for malformed or unrecognized hex input:
  /// solid (fully opaque) white.
  static const String fallbackWhite = '&H00FFFFFF&';

  /// Dark frosted glass ASS color (`#B30F172A` -> alpha 0x4D, BGR 2A170F) used
  /// when a style specifies `background: 'pill'`.
  static const String defaultPillAssColor = '&H4D2A170F&';

  /// Dark opaque box ASS color (`#CC090D16` -> alpha 0x33, BGR 160D09) used
  /// when a style specifies `background: 'box'`.
  static const String defaultBoxAssColor = '&H33160D09&';

  /// Returns `true` when [background] is null, empty, or represents a
  /// transparent / disabled container (`'none'`, `'transparent'`, `'#00000000'`).
  static bool isTransparentOrNone(String? background) {
    if (background == null) return true;
    final clean = background.trim().toLowerCase();
    return clean.isEmpty ||
        clean == 'none' ||
        clean == 'transparent' ||
        clean == '#00000000' ||
        clean == '00000000';
  }

  /// Resolves a style `background` string (`'pill'`, `'box'`, or hex `#RRGGBB` / `#AARRGGBB`)
  /// into an ASS color string, avoiding white-on-white boxes when symbolic
  /// container tokens (`'pill'`, `'box'`) are used.
  static String resolveBackgroundAssColor(String background) {
    final clean = background.trim().toLowerCase();
    if (clean == 'pill') return defaultPillAssColor;
    if (clean == 'box') return defaultBoxAssColor;
    return hexToAssColor(background);
  }

  /// Converts a hex color string (`#RRGGBB` or `#AARRGGBB`, `#` optional) to
  /// ASS/SSA's `&HAABBGGRR&` color format.
  ///
  /// ASS alpha is "transparency", the opposite of a typical alpha channel's
  /// "opacity" — so an 8-character input's alpha byte is inverted before
  /// being written out.
  ///
  /// Returns [fallbackWhite] if [hex] (after stripping a leading `#`) is not
  /// a valid 6- or 8-character hex string, rather than throwing or producing
  /// a malformed ASS color code.
  static String hexToAssColor(String hex) {
    final cleanHex = hex.replaceAll('#', '').trim();

    if (!RegExp(r'^[0-9a-fA-F]+$').hasMatch(cleanHex)) {
      return fallbackWhite;
    }

    if (cleanHex.length == 6) {
      // RRGGBB -> AABBGGRR, default alpha 00 (fully opaque)
      final r = cleanHex.substring(0, 2);
      final g = cleanHex.substring(2, 4);
      final b = cleanHex.substring(4, 6);
      return '&H00$b$g$r&';
    } else if (cleanHex.length == 8) {
      // AARRGGBB -> (inverted A)BBGGRR
      final aVal = int.tryParse(cleanHex.substring(0, 2), radix: 16) ?? 255;
      final invertedA = (255 - aVal).toRadixString(16).padLeft(2, '0').toUpperCase();
      final r = cleanHex.substring(2, 4);
      final g = cleanHex.substring(4, 6);
      final b = cleanHex.substring(6, 8);
      return '&H$invertedA$b$g$r&';
    }

    return fallbackWhite;
  }
}
