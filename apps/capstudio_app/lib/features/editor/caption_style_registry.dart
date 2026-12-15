// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

/// Ten creator-focused categories organizing the 120 kinetic caption styles.
enum CaptionStyleCategory {
  viralShorts('Viral Shorts', 'viral_shorts'),
  kineticPop('Kinetic Pop', 'kinetic_pop'),
  neonCyber('Neon Cyber', 'neon_cyber'),
  editorialSerif('Editorial Serif', 'editorial_serif'),
  newsroom('Newsroom', 'newsroom'),
  typewriterSfx('Typewriter SFX', 'typewriter_sfx'),
  cinemaSub('Cinema Sub', 'cinema_sub'),
  comicBold('Comic Bold', 'comic_bold'),
  minimalGlass('Minimal Glass', 'minimal_glass'),
  devanagariPro('Devanagari Pro', 'devanagari_pro');

  const CaptionStyleCategory(this.label, this.slug);

  /// Human-readable category name shown in filter chips.
  final String label;

  /// Stable machine-readable slug used in style IDs.
  final String slug;
}

/// Motion preset controlling active-word and emoji animation curves.
enum CaptionAnimationPreset {
  popBounce('Pop Bounce'),
  karaokeSweep('Karaoke Sweep'),
  typewriterReveal('Typewriter Reveal'),
  slideUp('Slide Up'),
  neonPulse('Neon Pulse'),
  wordSlam('Word Slam'),
  fadeGlow('Fade Glow'),
  elasticScale('Elastic Scale');

  const CaptionAnimationPreset(this.label);

  /// Human-readable preset label.
  final String label;
}

/// Immutable specification for a CapStudio kinetic caption style.
class KineticCaptionStyle {
  /// Creates a kinetic caption style definition.
  const KineticCaptionStyle({
    required this.id,
    required this.name,
    required this.category,
    required this.animationPreset,
    required this.fillColor,
    required this.highlightColor,
    required this.strokeColor,
    required this.backgroundColor,
    required this.fontWeight,
    required this.defaultSfx,
    this.uppercaseDefault = false,
    this.letterSpacing = 0.4,
    this.strokeWidth = 2.5,
  });

  /// Globally unique style identifier.
  final String id;

  /// Creator-facing style display name.
  final String name;

  /// Category grouping for gallery filtering.
  final CaptionStyleCategory category;

  /// Kinetic animation preset applied to active words and emoji badges.
  final CaptionAnimationPreset animationPreset;

  /// Base fill color for inactive caption words.
  final Color fillColor;

  /// Accent color for the currently spoken word.
  final Color highlightColor;

  /// Outline stroke color for legibility over video frames.
  final Color strokeColor;

  /// Pill or plate background color behind the caption group.
  final Color backgroundColor;

  /// Primary font weight for the caption typography.
  final FontWeight fontWeight;

  /// Default sound effect cue paired with this style.
  final String defaultSfx;

  /// Whether this style defaults to uppercase lettering.
  final bool uppercaseDefault;

  /// Default horizontal letter spacing.
  final double letterSpacing;

  /// Default outline stroke width in logical pixels.
  final double strokeWidth;
}

class _StyleSeed {
  const _StyleSeed(
    this.slug,
    this.name,
    this.preset,
    this.fill,
    this.highlight,
    this.stroke,
    this.bg,
    this.weight,
    this.sfx, {
    this.upper = false,
    this.tracking = 0.4,
    this.strokeWidth = 2.5,
  });

  final String slug;
  final String name;
  final CaptionAnimationPreset preset;
  final int fill;
  final int highlight;
  final int stroke;
  final int bg;
  final FontWeight weight;
  final String sfx;
  final bool upper;
  final double tracking;
  final double strokeWidth;
}

const Map<CaptionStyleCategory, List<_StyleSeed>> _kCategorySeeds =
    <CaptionStyleCategory, List<_StyleSeed>>{
  CaptionStyleCategory.viralShorts: <_StyleSeed>[
    _StyleSeed('hormozi_gold', 'Hormozi Gold', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFFFFE600, 0xFF000000, 0x00000000, FontWeight.w900, 'Soft Pop', upper: true, strokeWidth: 3.5),
    _StyleSeed('beast_impact', 'Beast Impact', CaptionAnimationPreset.wordSlam, 0xFFFFFFFF, 0xFF00FF66, 0xFF000000, 0x00000000, FontWeight.w900, 'Impact Boom', upper: true, strokeWidth: 4.0),
    _StyleSeed('retention_red', 'Retention Red', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFFFF2E4C, 0xFF0B0B0B, 0x66000000, FontWeight.w800, 'Pop Crisp', upper: true),
    _StyleSeed('reel_sunburst', 'Reel Sunburst', CaptionAnimationPreset.elasticScale, 0xFFFFF8E1, 0xFFFFB300, 0xFF1A1200, 0x00000000, FontWeight.w800, 'Whoosh Soft', upper: true),
    _StyleSeed('shorts_emerald', 'Shorts Emerald', CaptionAnimationPreset.karaokeSweep, 0xFFFFFFFF, 0xFF10B981, 0xFF062016, 0x55000000, FontWeight.w800, 'Click Pop', upper: true),
    _StyleSeed('hook_electric', 'Hook Electric', CaptionAnimationPreset.wordSlam, 0xFFF8FAFC, 0xFF38BDF8, 0xFF020617, 0x66020617, FontWeight.w900, 'Zap Hit', upper: true),
    _StyleSeed('creator_amber', 'Creator Amber', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFFF59E0B, 0xFF111827, 0x00000000, FontWeight.w800, 'Soft Pop'),
    _StyleSeed('viral_coral', 'Viral Coral', CaptionAnimationPreset.slideUp, 0xFFFFFFFF, 0xFFFF6B6B, 0xFF1E1B18, 0x55000000, FontWeight.w800, 'Snap Tick'),
    _StyleSeed('pulse_lime', 'Pulse Lime', CaptionAnimationPreset.elasticScale, 0xFFF7FEE7, 0xFFA3E635, 0xFF14532D, 0x00000000, FontWeight.w900, 'Bubble Pop', upper: true),
    _StyleSeed('punch_cobalt', 'Punch Cobalt', CaptionAnimationPreset.wordSlam, 0xFFFFFFFF, 0xFF60A5FA, 0xFF0F172A, 0x770F172A, FontWeight.w900, 'Punch Sub', upper: true),
    _StyleSeed('spark_magenta', 'Spark Magenta', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFFE879F9, 0xFF2E1065, 0x55000000, FontWeight.w800, 'Spark Chime'),
    _StyleSeed('turbo_tangerine', 'Turbo Tangerine', CaptionAnimationPreset.karaokeSweep, 0xFFFFFFFF, 0xFFFB923C, 0xFF1C1917, 0x00000000, FontWeight.w900, 'Whoosh Fast', upper: true),
  ],
  CaptionStyleCategory.kineticPop: <_StyleSeed>[
    _StyleSeed('bubble_gum', 'Bubble Gum', CaptionAnimationPreset.elasticScale, 0xFFFFFFFF, 0xFFFF66B3, 0xFF3B0764, 0x553B0764, FontWeight.w800, 'Bubble Pop'),
    _StyleSeed('candy_mint', 'Candy Mint', CaptionAnimationPreset.popBounce, 0xFFF0FDFA, 0xFF2DD4BF, 0xFF134E4A, 0x44000000, FontWeight.w800, 'Soft Pop'),
    _StyleSeed('lemon_fizz', 'Lemon Fizz', CaptionAnimationPreset.elasticScale, 0xFFFFFFFF, 0xFFFACC15, 0xFF422006, 0x00000000, FontWeight.w900, 'Fizz Pop', upper: true),
    _StyleSeed('berry_bounce', 'Berry Bounce', CaptionAnimationPreset.popBounce, 0xFFFDF4FF, 0xFFC084FC, 0xFF3B0764, 0x661E1B4B, FontWeight.w800, 'Boing Soft'),
    _StyleSeed('peach_wave', 'Peach Wave', CaptionAnimationPreset.slideUp, 0xFFFFF7ED, 0xFFFDBA74, 0xFF431407, 0x55000000, FontWeight.w700, 'Wave Swish'),
    _StyleSeed('sky_hop', 'Sky Hop', CaptionAnimationPreset.popBounce, 0xFFF0F9FF, 0xFF38BDF8, 0xFF0C4A6E, 0x440C4A6E, FontWeight.w800, 'Hop Click'),
    _StyleSeed('mango_snap', 'Mango Snap', CaptionAnimationPreset.wordSlam, 0xFFFFFFFF, 0xFFFF9F1C, 0xFF2B1B00, 0x00000000, FontWeight.w900, 'Snap Crisp', upper: true),
    _StyleSeed('kiwi_zest', 'Kiwi Zest', CaptionAnimationPreset.karaokeSweep, 0xFFFFFFFF, 0xFF84CC16, 0xFF1A2E05, 0x55000000, FontWeight.w800, 'Zest Tick'),
    _StyleSeed('cherry_spring', 'Cherry Spring', CaptionAnimationPreset.elasticScale, 0xFFFFF1F2, 0xFFFB7185, 0xFF4C0519, 0x55000000, FontWeight.w800, 'Spring Pop'),
    _StyleSeed('aqua_jump', 'Aqua Jump', CaptionAnimationPreset.popBounce, 0xFFECFEFF, 0xFF22D3EE, 0xFF164E63, 0x55083344, FontWeight.w800, 'Drop Pluck'),
    _StyleSeed('lavender_flip', 'Lavender Flip', CaptionAnimationPreset.slideUp, 0xFFF5F3FF, 0xFFA78BFA, 0xFF2E1065, 0x66000000, FontWeight.w700, 'Flip Swish'),
    _StyleSeed('confetti_burst', 'Confetti Burst', CaptionAnimationPreset.elasticScale, 0xFFFFFFFF, 0xFFF472B6, 0xFF1F2937, 0x66111827, FontWeight.w900, 'Party Pop', upper: true),
  ],
  CaptionStyleCategory.neonCyber: <_StyleSeed>[
    _StyleSeed('cyber_cyan', 'Cyber Cyan', CaptionAnimationPreset.neonPulse, 0xFFE0F2FE, 0xFF00F5D4, 0xFF003B46, 0x88020617, FontWeight.w800, 'Synth Pulse', upper: true, tracking: 1.0),
    _StyleSeed('synth_magenta', 'Synth Magenta', CaptionAnimationPreset.neonPulse, 0xFFFCE7F3, 0xFFFF00A8, 0xFF3B002B, 0x88090218, FontWeight.w800, 'Laser Hum', upper: true, tracking: 0.9),
    _StyleSeed('matrix_green', 'Matrix Green', CaptionAnimationPreset.typewriterReveal, 0xFFDCFCE7, 0xFF00FF41, 0xFF052E16, 0x99020A04, FontWeight.w700, 'Data Tick', tracking: 1.1),
    _StyleSeed('plasma_violet', 'Plasma Violet', CaptionAnimationPreset.fadeGlow, 0xFFF3E8FF, 0xFFA855F7, 0xFF1E0038, 0x880B041A, FontWeight.w800, 'Plasma Whoosh', upper: true),
    _StyleSeed('arc_reactor', 'Arc Reactor', CaptionAnimationPreset.neonPulse, 0xFFE0F2FE, 0xFF38BDF8, 0xFF082F49, 0x88020617, FontWeight.w900, 'Electric Arc', upper: true),
    _StyleSeed('hyper_laser', 'Hyper Laser', CaptionAnimationPreset.wordSlam, 0xFFFFFFFF, 0xFFFF3366, 0xFF26000D, 0x880D0008, FontWeight.w900, 'Laser Zap', upper: true),
    _StyleSeed('volt_yellow', 'Volt Yellow', CaptionAnimationPreset.neonPulse, 0xFFFEFCE8, 0xFFE6FF00, 0xFF1A1F00, 0x88090B00, FontWeight.w900, 'Volt Buzz', upper: true),
    _StyleSeed('holo_ice', 'Holo Ice', CaptionAnimationPreset.fadeGlow, 0xFFF0F9FF, 0xFF67E8F9, 0xFF083344, 0x77020617, FontWeight.w700, 'Holo Chime', tracking: 1.2),
    _StyleSeed('outrun_sunset', 'Outrun Sunset', CaptionAnimationPreset.karaokeSweep, 0xFFFFF1F2, 0xFFFF6B00, 0xFF2D0A31, 0x88140420, FontWeight.w800, 'Retro Synth', upper: true),
    _StyleSeed('glitch_amber', 'Glitch Amber', CaptionAnimationPreset.typewriterReveal, 0xFFFFFBEB, 0xFFFBBF24, 0xFF271700, 0x880C0A09, FontWeight.w800, 'Glitch Tick', upper: true),
    _StyleSeed('quantum_teal', 'Quantum Teal', CaptionAnimationPreset.neonPulse, 0xFFCCFBF1, 0xFF14B8A6, 0xFF042F2E, 0x88021211, FontWeight.w800, 'Quantum Ping'),
    _StyleSeed('night_runner', 'Night Runner', CaptionAnimationPreset.slideUp, 0xFFE2E8F0, 0xFF818CF8, 0xFF0F172A, 0x99020617, FontWeight.w800, 'Sub Sweep', upper: true),
  ],
  CaptionStyleCategory.editorialSerif: <_StyleSeed>[
    _StyleSeed('vogue_ivory', 'Vogue Ivory', CaptionAnimationPreset.fadeGlow, 0xFFFAF7F2, 0xFFE6C79C, 0xFF1C1917, 0x661C1917, FontWeight.w600, 'Soft Turn', tracking: 0.8, strokeWidth: 1.5),
    _StyleSeed('magazine_gold', 'Magazine Gold', CaptionAnimationPreset.slideUp, 0xFFFFFFFF, 0xFFD4AF37, 0xFF18181B, 0x7718181B, FontWeight.w600, 'Page Brush', tracking: 0.7, strokeWidth: 1.5),
    _StyleSeed('essay_charcoal', 'Essay Charcoal', CaptionAnimationPreset.fadeGlow, 0xFFE7E5E4, 0xFFFFA94D, 0xFF0C0A09, 0x880C0A09, FontWeight.w500, 'Paper Rustle', strokeWidth: 1.2),
    _StyleSeed('chronicle_cream', 'Chronicle Cream', CaptionAnimationPreset.karaokeSweep, 0xFFFEF3C7, 0xFFF59E0B, 0xFF292524, 0x771C1917, FontWeight.w600, 'Soft Click', strokeWidth: 1.4),
    _StyleSeed('atelier_rose', 'Atelier Rose', CaptionAnimationPreset.fadeGlow, 0xFFFFF1F2, 0xFFFDA4AF, 0xFF27111A, 0x6627111A, FontWeight.w500, 'Silk Swish', strokeWidth: 1.2),
    _StyleSeed('monocle_ink', 'Monocle Ink', CaptionAnimationPreset.slideUp, 0xFFF8FAFC, 0xFF93C5FD, 0xFF0F172A, 0x880F172A, FontWeight.w600, 'Ink Tap', strokeWidth: 1.5),
    _StyleSeed('journal_sage', 'Journal Sage', CaptionAnimationPreset.fadeGlow, 0xFFECFDF5, 0xFF6EE7B7, 0xFF064E3B, 0x77052E16, FontWeight.w500, 'Leaf Brush', strokeWidth: 1.3),
    _StyleSeed('literary_burgundy', 'Literary Burgundy', CaptionAnimationPreset.karaokeSweep, 0xFFFFF5F5, 0xFFFCA5A5, 0xFF450A0A, 0x882B0707, FontWeight.w600, 'Book Thump', strokeWidth: 1.5),
    _StyleSeed('gazette_slate', 'Gazette Slate', CaptionAnimationPreset.slideUp, 0xFFF1F5F9, 0xFFCBD5E1, 0xFF0F172A, 0x881E293B, FontWeight.w600, 'Press Click', strokeWidth: 1.4),
    _StyleSeed('salon_champagne', 'Salon Champagne', CaptionAnimationPreset.fadeGlow, 0xFFFFFBEB, 0xFFFDE68A, 0xFF292524, 0x661C1917, FontWeight.w500, 'Glass Chime', tracking: 0.9, strokeWidth: 1.2),
    _StyleSeed('folio_espresso', 'Folio Espresso', CaptionAnimationPreset.karaokeSweep, 0xFFFAF5F0, 0xFFD97706, 0xFF1C140D, 0x881C140D, FontWeight.w600, 'Wood Tap', strokeWidth: 1.4),
    _StyleSeed('curated_pearl', 'Curated Pearl', CaptionAnimationPreset.fadeGlow, 0xFFFFFFFF, 0xFFE2E8F0, 0xFF1E293B, 0x770F172A, FontWeight.w500, 'Air Swish', tracking: 0.8, strokeWidth: 1.2),
  ],
  CaptionStyleCategory.newsroom: <_StyleSeed>[
    _StyleSeed('breaking_crimson', 'Breaking Crimson', CaptionAnimationPreset.slideUp, 0xFFFFFFFF, 0xFFFFEB3B, 0xFF7F1D1D, 0xCCDC2626, FontWeight.w800, 'News Stinger', upper: true),
    _StyleSeed('anchor_navy', 'Anchor Navy', CaptionAnimationPreset.karaokeSweep, 0xFFFFFFFF, 0xFF38BDF8, 0xFF0C1E3A, 0xCC1E3A8A, FontWeight.w700, 'Broadcast Tone', upper: true),
    _StyleSeed('ticker_amber', 'Ticker Amber', CaptionAnimationPreset.slideUp, 0xFF111827, 0xFFDC2626, 0xFFFFFFFF, 0xDDFACC15, FontWeight.w800, 'Ticker Ping', upper: true, strokeWidth: 1.0),
    _StyleSeed('desk_graphite', 'Desk Graphite', CaptionAnimationPreset.karaokeSweep, 0xFFF8FAFC, 0xFFF97316, 0xFF020617, 0xCC1E293B, FontWeight.w700, 'Desk Click'),
    _StyleSeed('live_bulletin', 'Live Bulletin', CaptionAnimationPreset.wordSlam, 0xFFFFFFFF, 0xFFFF5252, 0xFF000000, 0xCC111827, FontWeight.w800, 'Alert Beep', upper: true),
    _StyleSeed('finance_green', 'Finance Green', CaptionAnimationPreset.karaokeSweep, 0xFFF0FDF4, 0xFF4ADE80, 0xFF052E16, 0xCC064E3B, FontWeight.w700, 'Market Bell'),
    _StyleSeed('briefing_steel', 'Briefing Steel', CaptionAnimationPreset.slideUp, 0xFFFFFFFF, 0xFF93C5FD, 0xFF0F172A, 0xCC334155, FontWeight.w700, 'Soft Chime'),
    _StyleSeed('headline_ivory', 'Headline Ivory', CaptionAnimationPreset.slideUp, 0xFF0F172A, 0xFF1D4ED8, 0xFFFFFFFF, 0xDDF8FAFC, FontWeight.w800, 'Press Snap', strokeWidth: 1.0),
    _StyleSeed('global_cobalt', 'Global Cobalt', CaptionAnimationPreset.karaokeSweep, 0xFFFFFFFF, 0xFFFDE047, 0xFF172554, 0xCC1D4ED8, FontWeight.w800, 'Globe Whoosh', upper: true),
    _StyleSeed('studio_slate', 'Studio Slate', CaptionAnimationPreset.fadeGlow, 0xFFE2E8F0, 0xFF22D3EE, 0xFF020617, 0xCC0F172A, FontWeight.w700, 'Studio Tick'),
    _StyleSeed('report_scarlet', 'Report Scarlet', CaptionAnimationPreset.slideUp, 0xFFFFFFFF, 0xFFFDA4AF, 0xFF4C0519, 0xCC9F1239, FontWeight.w800, 'Urgent Pulse', upper: true),
    _StyleSeed('wire_monochrome', 'Wire Monochrome', CaptionAnimationPreset.typewriterReveal, 0xFFFFFFFF, 0xFFD1D5DB, 0xFF000000, 0xCC030712, FontWeight.w700, 'Teletype'),
  ],
  CaptionStyleCategory.typewriterSfx: <_StyleSeed>[
    _StyleSeed('mechanical_key', 'Mechanical Key', CaptionAnimationPreset.typewriterReveal, 0xFFF8FAFC, 0xFFFF5A36, 0xFF09090B, 0xBB09090B, FontWeight.w700, 'Keystroke'),
    _StyleSeed('terminal_amber', 'Terminal Amber', CaptionAnimationPreset.typewriterReveal, 0xFFFEF3C7, 0xFFF59E0B, 0xFF1C1917, 0xCC0C0A09, FontWeight.w700, 'CRT Beep', tracking: 0.9),
    _StyleSeed('code_emerald', 'Code Emerald', CaptionAnimationPreset.typewriterReveal, 0xFFDCFCE7, 0xFF34D399, 0xFF022C22, 0xCC020617, FontWeight.w600, 'Mech Clack', tracking: 0.8),
    _StyleSeed('vintage_ribbon', 'Vintage Ribbon', CaptionAnimationPreset.typewriterReveal, 0xFF1C1917, 0xFFB91C1C, 0xFFFAF5E8, 0xDDFAF5E8, FontWeight.w700, 'Carriage Return', strokeWidth: 1.0),
    _StyleSeed('noir_dossier', 'Noir Dossier', CaptionAnimationPreset.typewriterReveal, 0xFFE5E7EB, 0xFFFACC15, 0xFF000000, 0xCC111827, FontWeight.w700, 'Type Clack', upper: true),
    _StyleSeed('hacker_cyan', 'Hacker Cyan', CaptionAnimationPreset.typewriterReveal, 0xFFECFEFF, 0xFF06B6D4, 0xFF083344, 0xCC020617, FontWeight.w700, 'Terminal Tick', tracking: 1.0),
    _StyleSeed('draft_blueprint', 'Draft Blueprint', CaptionAnimationPreset.typewriterReveal, 0xFFEFF6FF, 0xFF93C5FD, 0xFF1E3A8A, 0xCC172554, FontWeight.w600, 'Draft Click'),
    _StyleSeed('script_sepia', 'Script Sepia', CaptionAnimationPreset.typewriterReveal, 0xFFFFFBEB, 0xFFD97706, 0xFF292524, 0xBB1C1917, FontWeight.w600, 'Keystroke Soft'),
    _StyleSeed('log_lime', 'Log Lime', CaptionAnimationPreset.typewriterReveal, 0xFFECFCCB, 0xFFA3E635, 0xFF1A2E05, 0xCC09090B, FontWeight.w700, 'Console Blip'),
    _StyleSeed('memo_coral', 'Memo Coral', CaptionAnimationPreset.typewriterReveal, 0xFFFFFFFF, 0xFFFB7185, 0xFF18181B, 0xBB18181B, FontWeight.w700, 'Switch Click'),
    _StyleSeed('telegraph_gold', 'Telegraph Gold', CaptionAnimationPreset.typewriterReveal, 0xFFFEF9C3, 0xFFEAB308, 0xFF1C1917, 0xCC0A0A0A, FontWeight.w700, 'Morse Tap', upper: true),
    _StyleSeed('cursor_indigo', 'Cursor Indigo', CaptionAnimationPreset.typewriterReveal, 0xFFEEF2FF, 0xFF818CF8, 0xFF1E1B4B, 0xCC0F172A, FontWeight.w700, 'Key Click'),
  ],
  CaptionStyleCategory.cinemaSub: <_StyleSeed>[
    _StyleSeed('anamorphic_white', 'Anamorphic White', CaptionAnimationPreset.fadeGlow, 0xFFF8FAFC, 0xFFFFFFFF, 0xFF000000, 0x00000000, FontWeight.w500, 'Cinema Breath', tracking: 0.9, strokeWidth: 1.8),
    _StyleSeed('festival_yellow', 'Festival Yellow', CaptionAnimationPreset.fadeGlow, 0xFFFEF08A, 0xFFFACC15, 0xFF000000, 0x00000000, FontWeight.w600, 'Film Click', tracking: 0.6, strokeWidth: 2.0),
    _StyleSeed('imax_silver', 'IMAX Silver', CaptionAnimationPreset.fadeGlow, 0xFFE2E8F0, 0xFFFFFFFF, 0xFF020617, 0x55000000, FontWeight.w500, 'Sub Boom', tracking: 1.2, strokeWidth: 1.6),
    _StyleSeed('noir_amber', 'Noir Amber', CaptionAnimationPreset.fadeGlow, 0xFFFDE68A, 0xFFF59E0B, 0xFF0C0A09, 0x44000000, FontWeight.w600, 'Reel Hum', strokeWidth: 1.8),
    _StyleSeed('docu_clean', 'Docu Clean', CaptionAnimationPreset.slideUp, 0xFFFFFFFF, 0xFFBAE6FD, 0xFF0F172A, 0x77000000, FontWeight.w500, 'Soft Air', strokeWidth: 1.5),
    _StyleSeed('arthouse_cream', 'Arthouse Cream', CaptionAnimationPreset.fadeGlow, 0xFFFFFBEB, 0xFFFED7AA, 0xFF1C1917, 0x33000000, FontWeight.w500, 'Projector Tick', strokeWidth: 1.5),
    _StyleSeed('trailer_steel', 'Trailer Steel', CaptionAnimationPreset.wordSlam, 0xFFF1F5F9, 0xFF38BDF8, 0xFF020617, 0x66020617, FontWeight.w800, 'Trailer Braam', upper: true, tracking: 1.4),
    _StyleSeed('widescreen_mist', 'Widescreen Mist', CaptionAnimationPreset.fadeGlow, 0xFFE5E7EB, 0xFFF9FAFB, 0xFF111827, 0x55111827, FontWeight.w500, 'Ambient Swell', tracking: 1.0, strokeWidth: 1.4),
    _StyleSeed('biopic_gold', 'Biopic Gold', CaptionAnimationPreset.karaokeSweep, 0xFFFEF3C7, 0xFFD4AF37, 0xFF1C1917, 0x55000000, FontWeight.w600, 'Warm String', strokeWidth: 1.6),
    _StyleSeed('thriller_ice', 'Thriller Ice', CaptionAnimationPreset.fadeGlow, 0xFFE0F2FE, 0xFF7DD3FC, 0xFF020617, 0x66000000, FontWeight.w600, 'Tension Pulse', tracking: 1.1),
    _StyleSeed('indie_sand', 'Indie Sand', CaptionAnimationPreset.slideUp, 0xFFFAF7F2, 0xFFFDBA74, 0xFF292524, 0x441C1917, FontWeight.w500, 'Soft Swish', strokeWidth: 1.4),
    _StyleSeed('director_cut', 'Director Cut', CaptionAnimationPreset.fadeGlow, 0xFFFFFFFF, 0xFFE879F9, 0xFF09090B, 0x6609090B, FontWeight.w600, 'Slate Clap', tracking: 0.8),
  ],
  CaptionStyleCategory.comicBold: <_StyleSeed>[
    _StyleSeed('manga_kapow', 'Manga Kapow', CaptionAnimationPreset.wordSlam, 0xFFFFFFFF, 0xFFFFE600, 0xFF000000, 0xCCDC2626, FontWeight.w900, 'Comic Bam', upper: true, strokeWidth: 4.0),
    _StyleSeed('hero_cobalt', 'Hero Cobalt', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFF38BDF8, 0xFF000000, 0xCC1D4ED8, FontWeight.w900, 'Hero Zap', upper: true, strokeWidth: 3.8),
    _StyleSeed('pop_art_pink', 'Pop Art Pink', CaptionAnimationPreset.elasticScale, 0xFFFFFFFF, 0xFFFACC15, 0xFF000000, 0xCCDB2777, FontWeight.w900, 'Comic Pop', upper: true, strokeWidth: 3.8),
    _StyleSeed('arcade_punch', 'Arcade Punch', CaptionAnimationPreset.wordSlam, 0xFFFFFBEB, 0xFF4ADE80, 0xFF000000, 0xCC166534, FontWeight.w900, '8-Bit Coin', upper: true, strokeWidth: 3.6),
    _StyleSeed('toon_orange', 'Toon Orange', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFFFFE600, 0xFF1C1917, 0xCCEA580C, FontWeight.w900, 'Boing Cartoon', upper: true, strokeWidth: 3.8),
    _StyleSeed('villain_purple', 'Villain Purple', CaptionAnimationPreset.wordSlam, 0xFFF5F3FF, 0xFFA3E635, 0xFF000000, 0xCC581C87, FontWeight.w900, 'Thunder Clap', upper: true, strokeWidth: 4.0),
    _StyleSeed('sketch_ink', 'Sketch Ink', CaptionAnimationPreset.popBounce, 0xFF111827, 0xFFDC2626, 0xFFFFFFFF, 0xEEFFFFFF, FontWeight.w900, 'Marker Squeak', upper: true, strokeWidth: 2.0),
    _StyleSeed('bubble_cyan', 'Bubble Cyan', CaptionAnimationPreset.elasticScale, 0xFFFFFFFF, 0xFFFFE600, 0xFF083344, 0xCC0284C7, FontWeight.w900, 'Bubble Bloop', upper: true, strokeWidth: 3.5),
    _StyleSeed('zap_crimson', 'Zap Crimson', CaptionAnimationPreset.wordSlam, 0xFFFFF1F2, 0xFFFDE047, 0xFF000000, 0xCC991B1B, FontWeight.w900, 'Zap Crack', upper: true, strokeWidth: 4.0),
    _StyleSeed('retro_halftone', 'Retro Halftone', CaptionAnimationPreset.karaokeSweep, 0xFFFEF3C7, 0xFFFB7185, 0xFF1C1917, 0xCC1E293B, FontWeight.w900, 'Retro Ding', upper: true, strokeWidth: 3.2),
    _StyleSeed('slapstick_lime', 'Slapstick Lime', CaptionAnimationPreset.elasticScale, 0xFF052E16, 0xFFDC2626, 0xFFFFFFFF, 0xDDA3E635, FontWeight.w900, 'Slide Whistle', upper: true, strokeWidth: 2.2),
    _StyleSeed('sticker_boom', 'Sticker Boom', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFFFF9F1C, 0xFF000000, 0xCC111827, FontWeight.w900, 'Sticker Peel', upper: true, strokeWidth: 3.8),
  ],
  CaptionStyleCategory.minimalGlass: <_StyleSeed>[
    _StyleSeed('frosted_pill', 'Frosted Pill', CaptionAnimationPreset.fadeGlow, 0xFFF8FAFC, 0xFFFFFFFF, 0x33000000, 0x66FFFFFF, FontWeight.w600, 'Glass Tap', strokeWidth: 1.0),
    _StyleSeed('obsidian_glass', 'Obsidian Glass', CaptionAnimationPreset.slideUp, 0xFFE2E8F0, 0xFF38BDF8, 0x44000000, 0x770F172A, FontWeight.w600, 'Soft Click', strokeWidth: 1.0),
    _StyleSeed('cloud_whisper', 'Cloud Whisper', CaptionAnimationPreset.fadeGlow, 0xFF0F172A, 0xFF2563EB, 0x00000000, 0xBBF8FAFC, FontWeight.w600, 'Air Breath', strokeWidth: 0.0),
    _StyleSeed('quartz_tint', 'Quartz Tint', CaptionAnimationPreset.karaokeSweep, 0xFFFFF1F2, 0xFFF472B6, 0x33000000, 0x6627111A, FontWeight.w600, 'Quartz Ping', strokeWidth: 1.0),
    _StyleSeed('mist_emerald', 'Mist Emerald', CaptionAnimationPreset.fadeGlow, 0xFFECFDF5, 0xFF34D399, 0x33000000, 0x66064E3B, FontWeight.w600, 'Drop Soft', strokeWidth: 1.0),
    _StyleSeed('smoke_amber', 'Smoke Amber', CaptionAnimationPreset.slideUp, 0xFFFFFBEB, 0xFFFBBF24, 0x33000000, 0x771C1917, FontWeight.w600, 'Warm Click', strokeWidth: 1.0),
    _StyleSeed('aero_sky', 'Aero Sky', CaptionAnimationPreset.fadeGlow, 0xFFF0F9FF, 0xFF7DD3FC, 0x33000000, 0x660C4A6E, FontWeight.w600, 'Aero Swish', strokeWidth: 1.0),
    _StyleSeed('velvet_indigo', 'Velvet Indigo', CaptionAnimationPreset.karaokeSweep, 0xFFEEF2FF, 0xFFA5B4FC, 0x33000000, 0x771E1B4B, FontWeight.w600, 'Velvet Hum', strokeWidth: 1.0),
    _StyleSeed('pearl_outline', 'Pearl Outline', CaptionAnimationPreset.fadeGlow, 0xFFFFFFFF, 0xFFFDE68A, 0x66000000, 0x44000000, FontWeight.w500, 'Pearl Chime', strokeWidth: 1.2),
    _StyleSeed('slate_capsule', 'Slate Capsule', CaptionAnimationPreset.slideUp, 0xFFF1F5F9, 0xFF94A3B8, 0x33000000, 0x88334155, FontWeight.w600, 'Capsule Pop', strokeWidth: 1.0),
    _StyleSeed('lunar_silver', 'Lunar Silver', CaptionAnimationPreset.fadeGlow, 0xFFF9FAFB, 0xFFD1D5DB, 0x44000000, 0x66111827, FontWeight.w500, 'Lunar Ping', strokeWidth: 1.0),
    _StyleSeed('zen_bamboo', 'Zen Bamboo', CaptionAnimationPreset.karaokeSweep, 0xFFF7FEE7, 0xFFBEF264, 0x33000000, 0x661A2E05, FontWeight.w600, 'Bamboo Knock', strokeWidth: 1.0),
  ],
  CaptionStyleCategory.devanagariPro: <_StyleSeed>[
    _StyleSeed('hindi_viral_gold', 'Hindi Viral Gold', CaptionAnimationPreset.popBounce, 0xFFFFFFFF, 0xFFFFD600, 0xFF1A0F00, 0x66000000, FontWeight.w800, 'Tabla Pop', strokeWidth: 3.0),
    _StyleSeed('saffron_kinetic', 'Saffron Kinetic', CaptionAnimationPreset.elasticScale, 0xFFFFF7ED, 0xFFFF7A00, 0xFF2B1000, 0x661C0A00, FontWeight.w800, 'Dhol Hit', strokeWidth: 3.0),
    _StyleSeed('lucknow_heritage', 'Lucknow Heritage', CaptionAnimationPreset.fadeGlow, 0xFFFFFBEB, 0xFFEAB308, 0xFF292524, 0x771C1917, FontWeight.w700, 'Sitar Pluck', strokeWidth: 2.0),
    _StyleSeed('bollywood_neon', 'Bollywood Neon', CaptionAnimationPreset.neonPulse, 0xFFFCE7F3, 0xFFFF2E93, 0xFF3B0764, 0x881A0526, FontWeight.w800, 'Synth Beat', strokeWidth: 2.8),
    _StyleSeed('desh_emerald', 'Desh Emerald', CaptionAnimationPreset.karaokeSweep, 0xFFECFDF5, 0xFF10B981, 0xFF064E3B, 0x77022C22, FontWeight.w800, 'Soft Pop', strokeWidth: 2.6),
    _StyleSeed('jaipur_terracotta', 'Jaipur Terracotta', CaptionAnimationPreset.slideUp, 0xFFFFF1F2, 0xFFFB7185, 0xFF4C0519, 0x773B0D11, FontWeight.w700, 'Clay Tap', strokeWidth: 2.2),
    _StyleSeed('mumbai_reel', 'Mumbai Reel', CaptionAnimationPreset.wordSlam, 0xFFFFFFFF, 0xFF38BDF8, 0xFF0C4A6E, 0x77020617, FontWeight.w900, 'Impact Boom', strokeWidth: 3.2),
    _StyleSeed('banaras_amber', 'Banaras Amber', CaptionAnimationPreset.fadeGlow, 0xFFFEF3C7, 0xFFF59E0B, 0xFF291802, 0x771C1002, FontWeight.w700, 'Temple Bell', strokeWidth: 2.0),
    _StyleSeed('podcast_hinglish', 'Podcast Hinglish', CaptionAnimationPreset.karaokeSweep, 0xFFFFFFFF, 0xFFA3E635, 0xFF111827, 0x8809090B, FontWeight.w800, 'Mic Pop', strokeWidth: 2.6),
    _StyleSeed('news_bharat', 'News Bharat', CaptionAnimationPreset.slideUp, 0xFFFFFFFF, 0xFFFFEB3B, 0xFF7F1D1D, 0xCCB91C1C, FontWeight.w800, 'News Stinger', strokeWidth: 2.0),
    _StyleSeed('creator_peacock', 'Creator Peacock', CaptionAnimationPreset.popBounce, 0xFFECFEFF, 0xFF2DD4BF, 0xFF0F172A, 0x77083344, FontWeight.w800, 'Flute Swish', strokeWidth: 2.6),
    _StyleSeed('minimal_devanagari', 'Minimal Devanagari', CaptionAnimationPreset.fadeGlow, 0xFFF8FAFC, 0xFFFDE047, 0xFF0F172A, 0x660F172A, FontWeight.w600, 'Soft Click', strokeWidth: 1.6),
  ],
};

/// Central registry of all 120 CapStudio kinetic caption styles across 10 categories.
class CaptionStyleRegistry {
  CaptionStyleRegistry._();

  static final List<KineticCaptionStyle> _styles = List<KineticCaptionStyle>.unmodifiable(
    <KineticCaptionStyle>[
      for (final CaptionStyleCategory cat in CaptionStyleCategory.values)
        for (final _StyleSeed seed in _kCategorySeeds[cat]!)
          KineticCaptionStyle(
            id: '${cat.slug}_${seed.slug}',
            name: seed.name,
            category: cat,
            animationPreset: seed.preset,
            fillColor: Color(seed.fill),
            highlightColor: Color(seed.highlight),
            strokeColor: Color(seed.stroke),
            backgroundColor: Color(seed.bg),
            fontWeight: seed.weight,
            defaultSfx: seed.sfx,
            uppercaseDefault: seed.upper,
            letterSpacing: seed.tracking,
            strokeWidth: seed.strokeWidth,
          ),
    ],
  );

  /// Complete unmodifiable catalog of all 120 kinetic caption styles.
  static List<KineticCaptionStyle> get allStyles => _styles;

  /// All 10 creator style categories in display order.
  static List<CaptionStyleCategory> get categories => CaptionStyleCategory.values;

  /// Default fallback style when no explicit selection is active.
  static KineticCaptionStyle get defaultStyle => _styles.first;

  /// Looks up a style by exact [id], returning [defaultStyle] if not found.
  static KineticCaptionStyle byId(String id) {
    for (final KineticCaptionStyle style in _styles) {
      if (style.id == id) {
        return style;
      }
    }
    return defaultStyle;
  }

  /// Filters styles by optional [category] and case-insensitive [query].
  static List<KineticCaptionStyle> filter({
    String query = '',
    CaptionStyleCategory? category,
  }) {
    final String normalized = query.trim().toLowerCase();
    return _styles.where((KineticCaptionStyle style) {
      if (category != null && style.category != category) {
        return false;
      }
      if (normalized.isEmpty) {
        return true;
      }
      return style.name.toLowerCase().contains(normalized) ||
          style.id.toLowerCase().contains(normalized) ||
          style.category.label.toLowerCase().contains(normalized) ||
          style.animationPreset.label.toLowerCase().contains(normalized) ||
          style.defaultSfx.toLowerCase().contains(normalized);
    }).toList(growable: false);
  }
}
