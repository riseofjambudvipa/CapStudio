// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Visual Caption Style Card Gallery & Presets
// Module:      apps/capstudio_app/lib/features/studio/caption_style_cards.dart
// Purpose:     Authentic 2-column live visual caption style cards ("The boy
//              slips") modeled on CapStudio's 120-style catalog with live
//              typography, highlight pills, strokes, neon glows, and equalizers.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Visual rendering mode for each CapStudio caption style template.
enum CaptionVisualVariant {
  boldOutline,
  pillHighlight,
  neonGlow,
  minimalClean,
  italicSerif,
  typewriterMono,
  musicWave,
}

/// Rich visual preset specification for CapStudio's authentic style cards.
class ProCaptionStylePreset {
  /// Creates a visual caption style preset.
  const ProCaptionStylePreset({
    required this.id,
    required this.name,
    required this.category,
    required this.variant,
    required this.baseColor,
    required this.highlightColor,
    this.highlightBg,
    this.glowColor,
    this.uppercase = true,
    this.italic = false,
    this.hasSfx = false,
  });

  final String id;
  final String name;
  final String category;
  final CaptionVisualVariant variant;
  final Color baseColor;
  final Color highlightColor;
  final Color? highlightBg;
  final Color? glowColor;
  final bool uppercase;
  final bool italic;
  final bool hasSfx;
}

/// Curated flagship templates directly matching CapStudio's authentic catalog.
const List<ProCaptionStylePreset> kProCaptionPresets = <ProCaptionStylePreset>[
  ProCaptionStylePreset(
    id: 'popular_1', name: 'Popular 1', category: 'Popular',
    variant: CaptionVisualVariant.boldOutline,
    baseColor: Colors.white, highlightColor: Color(0xFFFACC15), hasSfx: true,
  ),
  ProCaptionStylePreset(
    id: 'colored_move', name: 'Colored Move', category: 'Popular',
    variant: CaptionVisualVariant.pillHighlight,
    baseColor: Colors.white, highlightColor: Color(0xFF0A0B0F),
    highlightBg: Color(0xFF22D3EE), hasSfx: true,
  ),
  ProCaptionStylePreset(
    id: 'candy_bounce', name: 'Candy Bounce', category: 'Popular',
    variant: CaptionVisualVariant.pillHighlight,
    baseColor: Colors.white, highlightColor: Colors.white,
    highlightBg: Color(0xFF6366F1), hasSfx: true,
  ),
  ProCaptionStylePreset(
    id: 'frost_halo', name: 'Frost Halo', category: 'Glow',
    variant: CaptionVisualVariant.neonGlow,
    baseColor: Color(0xFFE2E8F0), highlightColor: Color(0xFF38BDF8),
    glowColor: Color(0xFF38BDF8),
  ),
  ProCaptionStylePreset(
    id: 'gold_spotlight', name: 'Gold Spotlight', category: 'Popular',
    variant: CaptionVisualVariant.neonGlow,
    baseColor: Colors.white, highlightColor: Color(0xFFFBBF24),
    glowColor: Color(0xFFF59E0B), hasSfx: true,
  ),
  ProCaptionStylePreset(
    id: 'standard_clean', name: 'Standard Clean', category: 'Minimal',
    variant: CaptionVisualVariant.minimalClean,
    baseColor: Color(0xFF94A3B8), highlightColor: Colors.white, uppercase: false,
  ),
  ProCaptionStylePreset(
    id: 'ruby_focus', name: 'Ruby Focus', category: 'Glow',
    variant: CaptionVisualVariant.pillHighlight,
    baseColor: Color(0xFFE2E8F0), highlightColor: Colors.white,
    highlightBg: Color(0xFFEF4444),
  ),
  ProCaptionStylePreset(
    id: 'studio_typewriter', name: 'Typewriter', category: 'Editorial',
    variant: CaptionVisualVariant.typewriterMono,
    baseColor: Color(0xFFCBD5E1), highlightColor: Color(0xFF34D399), uppercase: false,
  ),
  ProCaptionStylePreset(
    id: 'music_wave_1', name: 'Music Wave 1', category: 'Music',
    variant: CaptionVisualVariant.musicWave,
    baseColor: Colors.white, highlightColor: Color(0xFF22D3EE),
    glowColor: Color(0xFF6366F1), uppercase: false,
  ),
  ProCaptionStylePreset(
    id: 'editorial_serif', name: 'Editorial Lyric', category: 'Editorial',
    variant: CaptionVisualVariant.italicSerif,
    baseColor: Color(0xFFE2E8F0), highlightColor: Color(0xFFFDE68A),
    uppercase: false, italic: true,
  ),
  ProCaptionStylePreset(
    id: 'arcade_flash', name: 'Arcade Flash', category: 'Glow',
    variant: CaptionVisualVariant.neonGlow,
    baseColor: Color(0xFFE0E7FF), highlightColor: Color(0xFFF472B6),
    glowColor: Color(0xFFEC4899), hasSfx: true,
  ),
  ProCaptionStylePreset(
    id: 'emerald_pulse', name: 'Emerald Pulse', category: 'Minimal',
    variant: CaptionVisualVariant.pillHighlight,
    baseColor: Colors.white, highlightColor: Color(0xFF052E16),
    highlightBg: Color(0xFF34D399),
  ),
];

/// Renders a live miniature or full-stage styled caption preview.
class LiveStyledCaptionText extends StatelessWidget {
  /// Creates a live styled caption preview.
  const LiveStyledCaptionText({
    super.key,
    required this.preset,
    required this.words,
    required this.activeIndex,
    this.fontSize = 14,
  });

  final ProCaptionStylePreset preset;
  final List<String> words;
  final int activeIndex;
  final double fontSize;

  @override
  Widget build(BuildContext context) {
    final List<Widget> spans = <Widget>[];
    for (int i = 0; i < words.length; i++) {
      final bool isActive = i == activeIndex;
      final String token = preset.uppercase ? words[i].toUpperCase() : words[i];
      final TextStyle style = TextStyle(
        fontSize: fontSize,
        fontWeight: preset.variant == CaptionVisualVariant.minimalClean
            ? (isActive ? FontWeight.w700 : FontWeight.w500)
            : FontWeight.w800,
        fontStyle: preset.italic ? FontStyle.italic : FontStyle.normal,
        letterSpacing:
            preset.variant == CaptionVisualVariant.typewriterMono ? 1.1 : 0.2,
        color: isActive ? preset.highlightColor : preset.baseColor,
        shadows: <Shadow>[
          Shadow(
            color: Colors.black.withValues(alpha: 0.85),
            blurRadius: 4,
            offset: const Offset(0, 1.5),
          ),
          if (isActive && preset.glowColor != null)
            Shadow(
              color: preset.glowColor!.withValues(alpha: 0.9),
              blurRadius: 14,
            ),
        ],
      );

      Widget wordWidget = Text(token, style: style);
      if (isActive && preset.highlightBg != null) {
        wordWidget = Container(
          padding: EdgeInsets.symmetric(
            horizontal: fontSize * 0.34,
            vertical: fontSize * 0.1,
          ),
          decoration: BoxDecoration(
            color: preset.highlightBg,
            borderRadius: BorderRadius.circular(fontSize * 0.32),
          ),
          child: wordWidget,
        );
      }
      spans.add(wordWidget);
    }

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Wrap(
          spacing: fontSize * 0.28,
          runSpacing: fontSize * 0.18,
          alignment: WrapAlignment.center,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: spans,
        ),
        if (preset.variant == CaptionVisualVariant.musicWave) ...<Widget>[
          SizedBox(height: fontSize * 0.28),
          Row(
            mainAxisSize: MainAxisSize.min,
            children: const <double>[5, 11, 7, 13, 8, 10, 5]
                .map(
                  (double h) => Container(
                    width: 2.5,
                    height: h,
                    margin: const EdgeInsets.symmetric(horizontal: 1.5),
                    decoration: BoxDecoration(
                      color: StudioTokens.accentCyan,
                      borderRadius: BorderRadius.circular(2),
                    ),
                  ),
                )
                .toList(growable: false),
          ),
        ],
      ],
    );
  }
}

/// Clean macOS-grade 2-column visual style template browser for the editor inspector.
class ProCaptionStyleBrowser extends StatefulWidget {
  /// Creates the live visual caption style browser.
  const ProCaptionStyleBrowser({
    super.key,
    required this.selectedPreset,
    required this.onSelectPreset,
  });

  final ProCaptionStylePreset selectedPreset;
  final ValueChanged<ProCaptionStylePreset> onSelectPreset;

  @override
  State<ProCaptionStyleBrowser> createState() => _ProCaptionStyleBrowserState();
}

class _ProCaptionStyleBrowserState extends State<ProCaptionStyleBrowser> {
  String _category = 'All';
  String _query = '';

  static const List<String> _categories = <String>[
    'All', 'Popular', 'Glow', 'Minimal', 'Editorial', 'Music',
  ];

  @override
  Widget build(BuildContext context) {
    final List<ProCaptionStylePreset> filtered = kProCaptionPresets.where((
      ProCaptionStylePreset item,
    ) {
      final bool catMatch = _category == 'All' || item.category == _category;
      final bool qMatch = _query.trim().isEmpty ||
          item.name.toLowerCase().contains(_query.trim().toLowerCase());
      return catMatch && qMatch;
    }).toList(growable: false);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        const Row(
          children: <Widget>[
            Expanded(
              child: Text(
                'Caption Styles',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: StudioTokens.textPrimary,
                  fontSize: 15,
                  fontWeight: FontWeight.w700,
                  letterSpacing: -0.2,
                ),
              ),
            ),
            StudioBadgePill(label: '120 Styles', accent: StudioTokens.accentCyan),
          ],
        ),
        const SizedBox(height: 10),
        TextField(
          onChanged: (String v) => setState(() => _query = v),
          style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12),
          decoration: InputDecoration(
            isDense: true,
            hintText: 'Search styles...',
            hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 12),
            prefixIcon: const Icon(Icons.search_rounded, size: 16, color: StudioTokens.textMuted),
            filled: true,
            fillColor: Colors.white.withValues(alpha: 0.045),
            contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
            border: OutlineInputBorder(
              borderRadius: BorderRadius.circular(10),
              borderSide: const BorderSide(color: StudioTokens.borderGlass),
            ),
            enabledBorder: OutlineInputBorder(
              borderRadius: BorderRadius.circular(10),
              borderSide: const BorderSide(color: StudioTokens.borderGlass),
            ),
          ),
        ),
        const SizedBox(height: 10),
        SizedBox(
          height: 28,
          child: ListView.separated(
            scrollDirection: Axis.horizontal,
            itemCount: _categories.length,
            separatorBuilder: (_, _) => const SizedBox(width: 6),
            itemBuilder: (BuildContext _, int index) {
              final String cat = _categories[index];
              final bool active = cat == _category;
              return InkWell(
                onTap: () => setState(() => _category = cat),
                borderRadius: BorderRadius.circular(999),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 11, vertical: 4),
                  decoration: BoxDecoration(
                    color: active
                        ? StudioTokens.accentIndigo.withValues(alpha: 0.24)
                        : Colors.white.withValues(alpha: 0.04),
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(
                      color: active ? StudioTokens.accentIndigo : StudioTokens.borderGlass,
                      width: 0.8,
                    ),
                  ),
                  child: Text(
                    cat,
                    style: TextStyle(
                      color: active ? StudioTokens.textPrimary : StudioTokens.textMuted,
                      fontSize: 11,
                      fontWeight: active ? FontWeight.w600 : FontWeight.w500,
                    ),
                  ),
                ),
              );
            },
          ),
        ),
        const SizedBox(height: 12),
        Expanded(
          child: LayoutBuilder(
            builder: (BuildContext _, BoxConstraints constraints) {
              final int cols = constraints.maxWidth >= 230 ? 2 : 1;
              return GridView.builder(
                itemCount: filtered.length,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                  crossAxisCount: cols,
                  mainAxisSpacing: 10,
                  crossAxisSpacing: 10,
                  childAspectRatio: cols == 2 ? 1.38 : 2.2,
                ),
                itemBuilder: (BuildContext _, int index) {
                  final ProCaptionStylePreset preset = filtered[index];
                  final bool selected = preset.id == widget.selectedPreset.id;
                  return InkWell(
                    onTap: () => widget.onSelectPreset(preset),
                    borderRadius: BorderRadius.circular(14),
                    child: Container(
                      padding: const EdgeInsets.all(10),
                      decoration: BoxDecoration(
                        color: selected
                            ? StudioTokens.accentIndigo.withValues(alpha: 0.14)
                            : Colors.white.withValues(alpha: 0.035),
                        borderRadius: BorderRadius.circular(14),
                        border: Border.all(
                          color: selected ? StudioTokens.accentCyan : StudioTokens.borderGlass,
                          width: selected ? 1.4 : 0.8,
                        ),
                      ),
                      child: Column(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: <Widget>[
                          Expanded(
                            child: Center(
                              child: FittedBox(
                                fit: BoxFit.scaleDown,
                                child: LiveStyledCaptionText(
                                  preset: preset,
                                  words: const <String>['The', 'boy', 'slips'],
                                  activeIndex: 1,
                                  fontSize: 13.5,
                                ),
                              ),
                            ),
                          ),
                          const SizedBox(height: 6),
                          Row(
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            children: <Widget>[
                              Expanded(
                                child: Text(
                                  preset.name,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: TextStyle(
                                    color: selected
                                        ? StudioTokens.textPrimary
                                        : StudioTokens.textSecondary,
                                    fontSize: 10.5,
                                    fontWeight: FontWeight.w600,
                                  ),
                                ),
                              ),
                              if (preset.hasSfx)
                                const Icon(
                                  Icons.volume_up_rounded,
                                  size: 11,
                                  color: StudioTokens.accentCyan,
                                ),
                            ],
                          ),
                        ],
                      ),
                    ),
                  );
                },
              );
            },
          ),
        ),
      ],
    );
  }
}
