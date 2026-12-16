// SPDX-License-Identifier: Apache-2.0

import 'dart:convert';

import 'package:material_ui/material_ui.dart';

import 'caption_style_registry.dart';

/// Extended creator genre tags for the 21 parity caption styles.
enum ExtendedCaptionGenre {
  documentary('Documentary'),
  podcast('Podcast'),
  hindiDesiCreator('Hindi/Desi Creator'),
  gamingHud('Gaming HUD'),
  cinemaTitle('Cinema Title'),
  minimalistEditorial('Minimalist Editorial');

  const ExtendedCaptionGenre(this.label);

  /// Human-readable genre label.
  final String label;
}

/// 21 additional distinct creator caption styles completing 120 + 21 = 141 parity.
///
/// Covers Documentary (4), Podcast (4), Hindi/Desi Creator (4), Gaming HUD (3),
/// Cinema Title (3), and Minimalist Editorial (3) with zero ID collisions
/// against [CaptionStyleRegistry.allStyles].
const List<KineticCaptionStyle> kExtended21CaptionPresets = <KineticCaptionStyle>[
  // Documentary (4)
  KineticCaptionStyle(id: 'doc_field_notes', name: 'Doc Field Notes', category: CaptionStyleCategory.cinemaSub, animationPreset: CaptionAnimationPreset.fadeGlow, fillColor: Color(0xFFF5F5F4), highlightColor: Color(0xFF38BDF8), strokeColor: Color(0xFF0C0A09), backgroundColor: Color(0x880C0A09), fontWeight: FontWeight.w600, defaultSfx: 'Camera Shutter', letterSpacing: 0.7, strokeWidth: 1.6),
  KineticCaptionStyle(id: 'doc_archive_sepia', name: 'Doc Archive Sepia', category: CaptionStyleCategory.editorialSerif, animationPreset: CaptionAnimationPreset.typewriterReveal, fillColor: Color(0xFFFEF3C7), highlightColor: Color(0xFFD97706), strokeColor: Color(0xFF292524), backgroundColor: Color(0x991C1917), fontWeight: FontWeight.w600, defaultSfx: 'Reel Click', letterSpacing: 0.6, strokeWidth: 1.4),
  KineticCaptionStyle(id: 'doc_investigative_red', name: 'Doc Investigative Red', category: CaptionStyleCategory.newsroom, animationPreset: CaptionAnimationPreset.slideUp, fillColor: Color(0xFFF8FAFC), highlightColor: Color(0xFFEF4444), strokeColor: Color(0xFF09090B), backgroundColor: Color(0xAA09090B), fontWeight: FontWeight.w700, defaultSfx: 'Dossier Snap', uppercaseDefault: true, letterSpacing: 0.9, strokeWidth: 1.8),
  KineticCaptionStyle(id: 'doc_wildlife_slate', name: 'Doc Wildlife Slate', category: CaptionStyleCategory.cinemaSub, animationPreset: CaptionAnimationPreset.fadeGlow, fillColor: Color(0xFFECFDF5), highlightColor: Color(0xFF34D399), strokeColor: Color(0xFF022C22), backgroundColor: Color(0x77052E16), fontWeight: FontWeight.w500, defaultSfx: 'Nature Wind', letterSpacing: 0.8, strokeWidth: 1.5),
  // Podcast (4)
  KineticCaptionStyle(id: 'pod_studio_mic', name: 'Podcast Studio Mic', category: CaptionStyleCategory.viralShorts, animationPreset: CaptionAnimationPreset.karaokeSweep, fillColor: Color(0xFFFFFFFF), highlightColor: Color(0xFF22C55E), strokeColor: Color(0xFF09090B), backgroundColor: Color(0x9918181B), fontWeight: FontWeight.w800, defaultSfx: 'Mic Pop', letterSpacing: 0.5, strokeWidth: 2.6),
  KineticCaptionStyle(id: 'pod_late_night', name: 'Podcast Late Night', category: CaptionStyleCategory.minimalGlass, animationPreset: CaptionAnimationPreset.fadeGlow, fillColor: Color(0xFFE2E8F0), highlightColor: Color(0xFFF59E0B), strokeColor: Color(0xFF0F172A), backgroundColor: Color(0x990F172A), fontWeight: FontWeight.w700, defaultSfx: 'Warm Thump', letterSpacing: 0.5, strokeWidth: 1.8),
  KineticCaptionStyle(id: 'pod_clip_punch', name: 'Podcast Clip Punch', category: CaptionStyleCategory.viralShorts, animationPreset: CaptionAnimationPreset.popBounce, fillColor: Color(0xFFFFFFFF), highlightColor: Color(0xFFFACC15), strokeColor: Color(0xFF111827), backgroundColor: Color(0x77111827), fontWeight: FontWeight.w900, defaultSfx: 'Soft Pop', uppercaseDefault: true, letterSpacing: 0.5, strokeWidth: 3.2),
  KineticCaptionStyle(id: 'pod_roundtable_mint', name: 'Podcast Roundtable Mint', category: CaptionStyleCategory.newsroom, animationPreset: CaptionAnimationPreset.slideUp, fillColor: Color(0xFFF0FDFA), highlightColor: Color(0xFF2DD4BF), strokeColor: Color(0xFF134E4A), backgroundColor: Color(0x99042F2E), fontWeight: FontWeight.w700, defaultSfx: 'Studio Click', letterSpacing: 0.4, strokeWidth: 2.0),
  // Hindi/Desi Creator (4)
  KineticCaptionStyle(id: 'desi_chai_tapri', name: 'Desi Chai Tapri', category: CaptionStyleCategory.devanagariPro, animationPreset: CaptionAnimationPreset.popBounce, fillColor: Color(0xFFFFFBEB), highlightColor: Color(0xFFEA580C), strokeColor: Color(0xFF291405), backgroundColor: Color(0x77291405), fontWeight: FontWeight.w800, defaultSfx: 'Kulhad Tap', letterSpacing: 0.4, strokeWidth: 2.8),
  KineticCaptionStyle(id: 'desi_dhaba_neon', name: 'Desi Dhaba Neon', category: CaptionStyleCategory.devanagariPro, animationPreset: CaptionAnimationPreset.neonPulse, fillColor: Color(0xFFFFF1F2), highlightColor: Color(0xFFFB7185), strokeColor: Color(0xFF3B0764), backgroundColor: Color(0x881E0533), fontWeight: FontWeight.w900, defaultSfx: 'Dholak Snap', letterSpacing: 0.5, strokeWidth: 3.0),
  KineticCaptionStyle(id: 'desi_festive_marigold', name: 'Desi Festive Marigold', category: CaptionStyleCategory.devanagariPro, animationPreset: CaptionAnimationPreset.elasticScale, fillColor: Color(0xFFFFF7ED), highlightColor: Color(0xFFFFB703), strokeColor: Color(0xFF451A03), backgroundColor: Color(0x66451A03), fontWeight: FontWeight.w800, defaultSfx: 'Ghungroo Chime', letterSpacing: 0.4, strokeWidth: 2.6),
  KineticCaptionStyle(id: 'desi_street_hinglish', name: 'Desi Street Hinglish', category: CaptionStyleCategory.devanagariPro, animationPreset: CaptionAnimationPreset.wordSlam, fillColor: Color(0xFFFFFFFF), highlightColor: Color(0xFF00E5FF), strokeColor: Color(0xFF020617), backgroundColor: Color(0x88020617), fontWeight: FontWeight.w900, defaultSfx: 'Bass Drop', uppercaseDefault: true, letterSpacing: 0.6, strokeWidth: 3.4),
  // Gaming HUD (3)
  KineticCaptionStyle(id: 'hud_esports_crimson', name: 'HUD Esports Crimson', category: CaptionStyleCategory.neonCyber, animationPreset: CaptionAnimationPreset.wordSlam, fillColor: Color(0xFFFFFFFF), highlightColor: Color(0xFFFF1E56), strokeColor: Color(0xFF18040B), backgroundColor: Color(0xAA0B0409), fontWeight: FontWeight.w900, defaultSfx: 'Hitmarker', uppercaseDefault: true, letterSpacing: 1.0, strokeWidth: 3.2),
  KineticCaptionStyle(id: 'hud_tactical_radar', name: 'HUD Tactical Radar', category: CaptionStyleCategory.neonCyber, animationPreset: CaptionAnimationPreset.typewriterReveal, fillColor: Color(0xFFECFCCB), highlightColor: Color(0xFF84CC16), strokeColor: Color(0xFF1A2E05), backgroundColor: Color(0xAA0A1204), fontWeight: FontWeight.w800, defaultSfx: 'Radar Ping', uppercaseDefault: true, letterSpacing: 1.1, strokeWidth: 2.4),
  KineticCaptionStyle(id: 'hud_streamer_violet', name: 'HUD Streamer Violet', category: CaptionStyleCategory.comicBold, animationPreset: CaptionAnimationPreset.elasticScale, fillColor: Color(0xFFF5F3FF), highlightColor: Color(0xFFA855F7), strokeColor: Color(0xFF1E1B4B), backgroundColor: Color(0x991E1B4B), fontWeight: FontWeight.w900, defaultSfx: 'Level Up', uppercaseDefault: true, letterSpacing: 0.8, strokeWidth: 3.4),
  // Cinema Title (3)
  KineticCaptionStyle(id: 'cinema_epic_brass', name: 'Cinema Epic Brass', category: CaptionStyleCategory.cinemaSub, animationPreset: CaptionAnimationPreset.fadeGlow, fillColor: Color(0xFFFEF3C7), highlightColor: Color(0xFFD4AF37), strokeColor: Color(0xFF1C1917), backgroundColor: Color(0x00000000), fontWeight: FontWeight.w700, defaultSfx: 'Brass Swell', uppercaseDefault: true, letterSpacing: 2.0, strokeWidth: 1.6),
  KineticCaptionStyle(id: 'cinema_opening_noir', name: 'Cinema Opening Noir', category: CaptionStyleCategory.cinemaSub, animationPreset: CaptionAnimationPreset.fadeGlow, fillColor: Color(0xFFF8FAFC), highlightColor: Color(0xFF94A3B8), strokeColor: Color(0xFF020617), backgroundColor: Color(0x55020617), fontWeight: FontWeight.w600, defaultSfx: 'Sub Rumble', uppercaseDefault: true, letterSpacing: 2.4, strokeWidth: 1.4),
  KineticCaptionStyle(id: 'cinema_credits_ivory', name: 'Cinema Credits Ivory', category: CaptionStyleCategory.cinemaSub, animationPreset: CaptionAnimationPreset.slideUp, fillColor: Color(0xFFFAF7F2), highlightColor: Color(0xFFFDE68A), strokeColor: Color(0xFF0C0A09), backgroundColor: Color(0x44000000), fontWeight: FontWeight.w500, defaultSfx: 'Soft Chime', letterSpacing: 1.6, strokeWidth: 1.2),
  // Minimalist Editorial (3)
  KineticCaptionStyle(id: 'minimal_swiss_grid', name: 'Minimal Swiss Grid', category: CaptionStyleCategory.minimalGlass, animationPreset: CaptionAnimationPreset.slideUp, fillColor: Color(0xFF0F172A), highlightColor: Color(0xFFDC2626), strokeColor: Color(0x00000000), backgroundColor: Color(0xE6FFFFFF), fontWeight: FontWeight.w700, defaultSfx: 'Grid Tick', letterSpacing: 0.6, strokeWidth: 0.0),
  KineticCaptionStyle(id: 'minimal_mono_paper', name: 'Minimal Mono Paper', category: CaptionStyleCategory.editorialSerif, animationPreset: CaptionAnimationPreset.typewriterReveal, fillColor: Color(0xFF1C1917), highlightColor: Color(0xFF2563EB), strokeColor: Color(0x00000000), backgroundColor: Color(0xE6FAF7F2), fontWeight: FontWeight.w600, defaultSfx: 'Paper Tap', letterSpacing: 0.5, strokeWidth: 0.0),
  KineticCaptionStyle(id: 'minimal_atelier_sand', name: 'Minimal Atelier Sand', category: CaptionStyleCategory.editorialSerif, animationPreset: CaptionAnimationPreset.fadeGlow, fillColor: Color(0xFFFAF5F0), highlightColor: Color(0xFFE7C697), strokeColor: Color(0xFF292524), backgroundColor: Color(0x661C1917), fontWeight: FontWeight.w500, defaultSfx: 'Silk Air', letterSpacing: 1.0, strokeWidth: 1.0),
];

/// Maps each extended preset ID to its creator genre tag.
const Map<String, ExtendedCaptionGenre> kExtendedPresetGenres =
    <String, ExtendedCaptionGenre>{
  'doc_field_notes': ExtendedCaptionGenre.documentary,
  'doc_archive_sepia': ExtendedCaptionGenre.documentary,
  'doc_investigative_red': ExtendedCaptionGenre.documentary,
  'doc_wildlife_slate': ExtendedCaptionGenre.documentary,
  'pod_studio_mic': ExtendedCaptionGenre.podcast,
  'pod_late_night': ExtendedCaptionGenre.podcast,
  'pod_clip_punch': ExtendedCaptionGenre.podcast,
  'pod_roundtable_mint': ExtendedCaptionGenre.podcast,
  'desi_chai_tapri': ExtendedCaptionGenre.hindiDesiCreator,
  'desi_dhaba_neon': ExtendedCaptionGenre.hindiDesiCreator,
  'desi_festive_marigold': ExtendedCaptionGenre.hindiDesiCreator,
  'desi_street_hinglish': ExtendedCaptionGenre.hindiDesiCreator,
  'hud_esports_crimson': ExtendedCaptionGenre.gamingHud,
  'hud_tactical_radar': ExtendedCaptionGenre.gamingHud,
  'hud_streamer_violet': ExtendedCaptionGenre.gamingHud,
  'cinema_epic_brass': ExtendedCaptionGenre.cinemaTitle,
  'cinema_opening_noir': ExtendedCaptionGenre.cinemaTitle,
  'cinema_credits_ivory': ExtendedCaptionGenre.cinemaTitle,
  'minimal_swiss_grid': ExtendedCaptionGenre.minimalistEditorial,
  'minimal_mono_paper': ExtendedCaptionGenre.minimalistEditorial,
  'minimal_atelier_sand': ExtendedCaptionGenre.minimalistEditorial,
};

/// Unified 141-preset caption parity catalog with strict JSON import/export.
class CaptionStyleParityCatalog {
  CaptionStyleParityCatalog._();

  /// Schema version emitted by [exportPresetJson] and required on import.
  static const int currentSchemaVersion = 1;

  /// Hard upper bound on JSON preset payload length (16 KiB) to prevent abuse.
  static const int maxImportBytes = 16384;

  static const double minLetterSpacing = -4.0;
  static const double maxLetterSpacing = 16.0;
  static const double minStrokeWidth = 0.0;
  static const double maxStrokeWidth = 16.0;
  static const double minScale = 0.5;
  static const double maxScale = 3.0;

  static final RegExp _idPattern = RegExp(r'^[a-z0-9][a-z0-9_-]{0,63}$');
  static final RegExp _hexColorPattern =
      RegExp(r'^#([0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$');

  static final List<KineticCaptionStyle> _allPresets =
      List<KineticCaptionStyle>.unmodifiable(<KineticCaptionStyle>[
    ...CaptionStyleRegistry.allStyles,
    ...kExtended21CaptionPresets,
  ]);

  /// Complete unmodifiable catalog of all 141 unique caption presets (120 + 21).
  static List<KineticCaptionStyle> get allPresets => _allPresets;

  /// Alias matching registry naming conventions.
  static List<KineticCaptionStyle> get styles => _allPresets;

  /// Exact total count of registered parity presets (141).
  static int get totalCount => _allPresets.length;

  /// Returns the preset with exact [id], or `null` if not found.
  static KineticCaptionStyle? findById(String id) {
    for (final KineticCaptionStyle style in _allPresets) {
      if (style.id == id) {
        return style;
      }
    }
    return null;
  }

  /// Looks up a preset by exact [id], falling back to default style if absent.
  static KineticCaptionStyle byId(String id) {
    return findById(id) ?? CaptionStyleRegistry.defaultStyle;
  }

  /// Deterministically serializes [style] to a canonical JSON string.
  static String exportPresetJson(KineticCaptionStyle style) {
    final Map<String, Object?> payload = <String, Object?>{
      'schemaVersion': currentSchemaVersion,
      'id': style.id,
      'name': style.name,
      'category': style.category.slug,
      'animationPreset': style.animationPreset.name,
      'fillColor': _formatHexColor(style.fillColor),
      'highlightColor': _formatHexColor(style.highlightColor),
      'strokeColor': _formatHexColor(style.strokeColor),
      'backgroundColor': _formatHexColor(style.backgroundColor),
      'fontWeight': style.fontWeight.value,
      'defaultSfx': style.defaultSfx,
      'uppercaseDefault': style.uppercaseDefault,
      'letterSpacing': style.letterSpacing,
      'strokeWidth': style.strokeWidth,
    };
    return jsonEncode(payload);
  }

  /// Strictly parses and validates a JSON caption preset (fail-closed).
  ///
  /// Throws [FormatException] if the payload is oversized, malformed JSON,
  /// missing required fields, uses invalid hex colors, or violates scale bounds.
  static KineticCaptionStyle importPresetJson(String rawJson) {
    if (rawJson.trim().isEmpty) {
      throw const FormatException('Preset JSON payload is empty.');
    }
    if (utf8.encode(rawJson).length > maxImportBytes) {
      throw const FormatException(
        'Preset JSON payload exceeds maximum allowed size of 16384 bytes.',
      );
    }

    final Object? decoded;
    try {
      decoded = jsonDecode(rawJson);
    } on FormatException catch (e) {
      throw FormatException('Malformed preset JSON: ${e.message}');
    }

    if (decoded is! Map<String, dynamic>) {
      throw const FormatException('Preset JSON root must be a JSON object.');
    }

    final Object? schemaVersion = decoded['schemaVersion'];
    if (schemaVersion is! int || schemaVersion != currentSchemaVersion) {
      throw const FormatException(
        'Unsupported or missing schemaVersion (expected 1).',
      );
    }

    if (decoded.containsKey('scale')) {
      _requireBoundedDouble(decoded, 'scale', minScale, maxScale);
    }

    final String id = _requireString(decoded, 'id', maxLength: 64);
    if (!_idPattern.hasMatch(id)) {
      throw const FormatException(
        'Preset id must match ^[a-z0-9][a-z0-9_-]{0,63}\$.',
      );
    }

    final String name = _requireString(decoded, 'name', maxLength: 80);
    final String defaultSfx =
        _requireString(decoded, 'defaultSfx', maxLength: 64);
    final CaptionStyleCategory category = _parseCategory(
      _requireString(decoded, 'category', maxLength: 40),
    );
    final CaptionAnimationPreset animationPreset = _parseAnimationPreset(
      _requireString(decoded, 'animationPreset', maxLength: 40),
    );

    final Color fillColor = _parseHexColor(decoded, 'fillColor');
    final Color highlightColor = _parseHexColor(decoded, 'highlightColor');
    final Color strokeColor = _parseHexColor(decoded, 'strokeColor');
    final Color backgroundColor = _parseHexColor(decoded, 'backgroundColor');
    final FontWeight fontWeight = _parseFontWeight(decoded['fontWeight']);

    final Object? upperRaw = decoded['uppercaseDefault'];
    if (upperRaw is! bool) {
      throw const FormatException('uppercaseDefault must be a boolean.');
    }

    final double letterSpacing = _requireBoundedDouble(
      decoded,
      'letterSpacing',
      minLetterSpacing,
      maxLetterSpacing,
    );
    final double strokeWidth = _requireBoundedDouble(
      decoded,
      'strokeWidth',
      minStrokeWidth,
      maxStrokeWidth,
    );

    return KineticCaptionStyle(
      id: id,
      name: name,
      category: category,
      animationPreset: animationPreset,
      fillColor: fillColor,
      highlightColor: highlightColor,
      strokeColor: strokeColor,
      backgroundColor: backgroundColor,
      fontWeight: fontWeight,
      defaultSfx: defaultSfx,
      uppercaseDefault: upperRaw,
      letterSpacing: letterSpacing,
      strokeWidth: strokeWidth,
    );
  }

  static String _formatHexColor(Color color) {
    final int argb = color.toARGB32();
    return '#${argb.toRadixString(16).toUpperCase().padLeft(8, '0')}';
  }

  static String _requireString(
    Map<String, dynamic> map,
    String key, {
    required int maxLength,
  }) {
    final Object? value = map[key];
    if (value is! String) {
      throw FormatException('Required string field "$key" is missing.');
    }
    final String trimmed = value.trim();
    if (trimmed.isEmpty || trimmed.length > maxLength) {
      throw FormatException(
        'Field "$key" must be non-empty and at most $maxLength characters.',
      );
    }
    return trimmed;
  }

  static double _requireBoundedDouble(
    Map<String, dynamic> map,
    String key,
    double min,
    double max,
  ) {
    final Object? value = map[key];
    if (value is! num || !value.isFinite) {
      throw FormatException('Field "$key" must be a finite number.');
    }
    final double d = value.toDouble();
    if (d < min || d > max) {
      throw FormatException('Field "$key" ($d) out of bounds [$min, $max].');
    }
    return d;
  }

  static Color _parseHexColor(Map<String, dynamic> map, String key) {
    final Object? raw = map[key];
    if (raw is! String || !_hexColorPattern.hasMatch(raw)) {
      throw FormatException(
        'Field "$key" must be a valid #RRGGBB or #AARRGGBB hex color.',
      );
    }
    final String digits = raw.substring(1);
    final String argbHex = digits.length == 6 ? 'FF$digits' : digits;
    return Color(int.parse(argbHex, radix: 16));
  }

  static CaptionStyleCategory _parseCategory(String slug) {
    for (final CaptionStyleCategory cat in CaptionStyleCategory.values) {
      if (cat.slug == slug || cat.name == slug) {
        return cat;
      }
    }
    throw FormatException('Unknown caption style category "$slug".');
  }

  static CaptionAnimationPreset _parseAnimationPreset(String name) {
    for (final CaptionAnimationPreset preset in CaptionAnimationPreset.values) {
      if (preset.name == name) {
        return preset;
      }
    }
    throw FormatException('Unknown caption animation preset "$name".');
  }

  static FontWeight _parseFontWeight(Object? raw) {
    if (raw is! int) {
      throw const FormatException('fontWeight must be an integer (100..900).');
    }
    return switch (raw) {
      100 => FontWeight.w100,
      200 => FontWeight.w200,
      300 => FontWeight.w300,
      400 => FontWeight.w400,
      500 => FontWeight.w500,
      600 => FontWeight.w600,
      700 => FontWeight.w700,
      800 => FontWeight.w800,
      900 => FontWeight.w900,
      _ => throw FormatException('Invalid fontWeight "$raw" (expected 100..900).'),
    };
  }
}
