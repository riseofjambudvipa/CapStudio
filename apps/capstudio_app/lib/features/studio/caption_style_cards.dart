// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — 141-Style Live Visual Caption Gallery & Customizer Switcher
// Module:      apps/capstudio_app/lib/features/studio/caption_style_cards.dart
// Purpose:     Exposes 120 core styles from CaptionStyleRegistry and all 141
//              unique parity styles (120 + 21 from CaptionStyleParityCatalog)
//              across 10 CaptionStyleCategory pills with search & customizer.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_palettes.dart';
import '../editor/caption_style_parity_ext.dart';
import '../editor/caption_style_registry.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_customizer.dart';

/// Visual rendering mode for each CapStudio caption style template.
enum CaptionVisualVariant { boldOutline, pillHighlight, neonGlow, minimalClean, italicSerif, typewriterMono, musicWave }

/// Rich visual preset specification for CapStudio's authentic style cards.
class ProCaptionStylePreset {
  const ProCaptionStylePreset({
    required this.id,
    required this.name,
    required this.category,
    required this.variant,
    required this.baseColor,
    required this.highlightColor,
    this.styleCategory,
    this.highlightBg,
    this.glowColor,
    this.strokeColor = Colors.black,
    this.strokeWidth = 2.5,
    this.letterSpacing = 0.4,
    this.fontWeight = FontWeight.w800,
    this.animationPreset = CaptionAnimationPreset.popBounce,
    this.defaultSfx = '',
    this.uppercase = true,
    this.italic = false,
    this.hasSfx = false,
  });

  /// Converts a registry [KineticCaptionStyle] into a live card preset.
  factory ProCaptionStylePreset.fromKinetic(KineticCaptionStyle spec) {
    final bool hasBg = spec.backgroundColor.a > 0.01;
    final bool hasGlow = spec.category == CaptionStyleCategory.neonCyber ||
        spec.animationPreset == CaptionAnimationPreset.neonPulse ||
        spec.animationPreset == CaptionAnimationPreset.fadeGlow;
    return ProCaptionStylePreset(
      id: spec.id,
      name: spec.name,
      category: spec.category.label,
      styleCategory: spec.category,
      variant: _variantFor(spec.category, hasBg: hasBg),
      baseColor: spec.fillColor,
      highlightColor: spec.highlightColor,
      highlightBg: hasBg ? spec.backgroundColor : null,
      glowColor: hasGlow ? spec.highlightColor : null,
      strokeColor: spec.strokeColor,
      strokeWidth: spec.strokeWidth,
      letterSpacing: spec.letterSpacing,
      fontWeight: spec.fontWeight,
      animationPreset: spec.animationPreset,
      defaultSfx: spec.defaultSfx,
      uppercase: spec.uppercaseDefault,
      italic: spec.category == CaptionStyleCategory.editorialSerif,
      hasSfx: spec.defaultSfx.trim().isNotEmpty,
    );
  }

  final String id;
  final String name;
  final String category;
  final CaptionStyleCategory? styleCategory;
  final CaptionVisualVariant variant;
  final Color baseColor;
  final Color highlightColor;
  final Color? highlightBg;
  final Color? glowColor;
  final Color strokeColor;
  final double strokeWidth;
  final double letterSpacing;
  final FontWeight fontWeight;
  final CaptionAnimationPreset animationPreset;
  final String defaultSfx;
  final bool uppercase;
  final bool italic;
  final bool hasSfx;

  /// Returns a copy with overridden visual properties for live customization.
  ProCaptionStylePreset copyWith({
    Color? highlightColor,
    double? strokeWidth,
    bool? uppercase,
    CaptionAnimationPreset? animationPreset,
    bool? hasSfx,
  }) =>
      ProCaptionStylePreset(
        id: id, name: name, category: category, styleCategory: styleCategory, variant: variant,
        baseColor: baseColor, highlightColor: highlightColor ?? this.highlightColor,
        highlightBg: highlightBg, glowColor: glowColor != null ? (highlightColor ?? glowColor) : null,
        strokeColor: strokeColor, strokeWidth: strokeWidth ?? this.strokeWidth,
        letterSpacing: letterSpacing, fontWeight: fontWeight,
        animationPreset: animationPreset ?? this.animationPreset, defaultSfx: defaultSfx,
        uppercase: uppercase ?? this.uppercase, italic: italic, hasSfx: hasSfx ?? this.hasSfx,
      );

  static CaptionVisualVariant _variantFor(CaptionStyleCategory cat, {required bool hasBg}) {
    switch (cat) {
      case CaptionStyleCategory.neonCyber:
        return CaptionVisualVariant.neonGlow;
      case CaptionStyleCategory.editorialSerif:
        return CaptionVisualVariant.italicSerif;
      case CaptionStyleCategory.typewriterSfx:
        return CaptionVisualVariant.typewriterMono;
      case CaptionStyleCategory.cinemaSub:
      case CaptionStyleCategory.minimalGlass:
        return CaptionVisualVariant.minimalClean;
      case CaptionStyleCategory.newsroom:
      case CaptionStyleCategory.comicBold:
        return CaptionVisualVariant.pillHighlight;
      case CaptionStyleCategory.kineticPop:
        return hasBg ? CaptionVisualVariant.pillHighlight : CaptionVisualVariant.boldOutline;
      case CaptionStyleCategory.viralShorts:
      case CaptionStyleCategory.devanagariPro:
        return CaptionVisualVariant.boldOutline;
    }
  }
}

/// Alias matching Milestone 6 specification naming while preserving callers.
typedef ProCaptionPreset = ProCaptionStylePreset;

/// Core 120-style catalog converted directly from [CaptionStyleRegistry.allStyles].
final List<ProCaptionStylePreset> kProCaptionPresets = List<ProCaptionStylePreset>.unmodifiable(
  CaptionStyleRegistry.allStyles.map(ProCaptionStylePreset.fromKinetic),
);

/// Unified 141-style parity catalog (120 core + 21 extended creator styles)
/// converted directly from [CaptionStyleParityCatalog.allPresets].
final List<ProCaptionStylePreset> kProCaptionParityPresets = List<ProCaptionStylePreset>.unmodifiable(
  CaptionStyleParityCatalog.allPresets.map(ProCaptionStylePreset.fromKinetic),
);

/// Renders a live miniature or full-stage styled caption preview.
class LiveStyledCaptionText extends StatelessWidget {
  const LiveStyledCaptionText({super.key, required this.preset, required this.words, required this.activeIndex, this.fontSize = 14});

  final ProCaptionStylePreset preset;
  final List<String> words;
  final int activeIndex;
  final double fontSize;

  @override
  Widget build(BuildContext context) {
    final List<Widget> spans = <Widget>[];
    final double blur = (preset.strokeWidth * 1.6).clamp(1.0, 12.0);
    for (int i = 0; i < words.length; i++) {
      final bool isActive = i == activeIndex;
      final String token = preset.uppercase ? words[i].toUpperCase() : words[i];
      final TextStyle style = TextStyle(
        fontSize: fontSize,
        fontWeight: preset.variant == CaptionVisualVariant.minimalClean ? (isActive ? FontWeight.w700 : FontWeight.w500) : preset.fontWeight,
        fontStyle: preset.italic ? FontStyle.italic : FontStyle.normal,
        letterSpacing: preset.variant == CaptionVisualVariant.typewriterMono ? (preset.letterSpacing < 1.0 ? 1.0 : preset.letterSpacing) : preset.letterSpacing,
        color: isActive ? preset.highlightColor : preset.baseColor,
        shadows: <Shadow>[
          Shadow(color: preset.strokeColor.withValues(alpha: 0.9), blurRadius: blur, offset: const Offset(0, 1.4)),
          if (isActive && preset.glowColor != null) Shadow(color: preset.glowColor!.withValues(alpha: 0.88), blurRadius: 14),
        ],
      );
      Widget wordWidget = Text(token, style: style);
      if (isActive && preset.highlightBg != null) {
        wordWidget = Container(
          padding: EdgeInsets.symmetric(horizontal: fontSize * 0.32, vertical: fontSize * 0.1),
          decoration: BoxDecoration(color: preset.highlightBg, borderRadius: BorderRadius.circular(fontSize * 0.3)),
          child: wordWidget,
        );
      }
      spans.add(wordWidget);
    }

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Wrap(spacing: fontSize * 0.26, runSpacing: fontSize * 0.16, alignment: WrapAlignment.center, crossAxisAlignment: WrapCrossAlignment.center, children: spans),
        if (preset.variant == CaptionVisualVariant.musicWave) ...<Widget>[
          SizedBox(height: fontSize * 0.25),
          Row(
            mainAxisSize: MainAxisSize.min,
            children: const <double>[5, 11, 7, 13, 8, 10, 5]
                .map((double h) => Container(width: 2.5, height: h, margin: const EdgeInsets.symmetric(horizontal: 1.5), decoration: BoxDecoration(color: StudioTokens.accentCyan, borderRadius: BorderRadius.circular(2))))
                .toList(growable: false),
          ),
        ],
      ],
    );
  }
}

enum _GalleryTab { presets, customize }

/// Live visual caption style gallery (120 core or 141 full parity) & customizer.
class ProCaptionStyleBrowser extends StatefulWidget {
  const ProCaptionStyleBrowser({
    super.key,
    required this.selectedPreset,
    required this.onSelectPreset,
    this.controller,
    this.onPresetCustomized,
    this.includeParityStyles = false,
  });

  final ProCaptionStylePreset selectedPreset;
  final ValueChanged<ProCaptionStylePreset> onSelectPreset;
  final EditorStudioController? controller;
  final ValueChanged<ProCaptionStylePreset>? onPresetCustomized;

  /// When `true`, exposes all 141 unique presets (120 core + 21 parity styles).
  final bool includeParityStyles;

  @override
  State<ProCaptionStyleBrowser> createState() => _ProCaptionStyleBrowserState();
}

/// Alias matching Milestone 6 specification naming while preserving callers.
typedef ProCaptionStyleGallery = ProCaptionStyleBrowser;

class _ProCaptionStyleBrowserState extends State<ProCaptionStyleBrowser> {
  _GalleryTab _tab = _GalleryTab.presets;
  CaptionStyleCategory? _selectedCategory;
  String _query = '';
  final TextEditingController _searchController = TextEditingController();

  List<ProCaptionStylePreset> get _catalog =>
      widget.includeParityStyles ? kProCaptionParityPresets : kProCaptionPresets;

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  List<ProCaptionStylePreset> _filteredPresets() {
    final String q = _query.trim().toLowerCase();
    return _catalog.where((ProCaptionStylePreset item) {
      if (_selectedCategory != null && item.styleCategory != _selectedCategory) return false;
      if (q.isEmpty) return true;
      return item.name.toLowerCase().contains(q) ||
          item.id.toLowerCase().contains(q) ||
          item.category.toLowerCase().contains(q) ||
          item.animationPreset.label.toLowerCase().contains(q) ||
          item.defaultSfx.toLowerCase().contains(q);
    }).toList(growable: false);
  }

  void _onQueryChanged(String value) {
    setState(() => _query = value);
    widget.controller?.setStyleSearchQuery(value);
  }

  void _onCategorySelected(CaptionStyleCategory? cat) {
    setState(() => _selectedCategory = cat);
    widget.controller?.setSelectedCategory(cat);
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext ctx, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 190;
        final List<ProCaptionStylePreset> filtered = _filteredPresets();
        final int total = _catalog.length;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Row(
              children: <Widget>[
                const Expanded(child: Text('Caption Styles', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textPrimary, fontSize: 14.5, fontWeight: FontWeight.w700, letterSpacing: -0.2))),
                if (!isMicro) StudioBadgePill(label: '${filtered.length} / $total', accent: StudioTokens.accentCyan),
              ],
            ),
            SizedBox(height: isMicro ? 6 : 8),
            _buildSegmentedTabs(total),
            SizedBox(height: isMicro ? 6 : 10),
            if (_tab == _GalleryTab.customize)
              Expanded(child: CaptionStyleCustomizerPanel(selectedPreset: widget.selectedPreset, controller: widget.controller, onPresetCustomized: widget.onPresetCustomized))
            else ...<Widget>[
              _buildSearchField(isMicro: isMicro, total: total),
              SizedBox(height: isMicro ? 6 : 8),
              _buildCategoryPills(ctx),
              SizedBox(height: isMicro ? 6 : 10),
              Expanded(child: _buildStyleGrid(ctx, filtered, constraints.maxWidth)),
            ],
          ],
        );
      },
    );
  }

  Widget _buildSegmentedTabs(int total) {
    return Container(
      padding: const EdgeInsets.all(2.5),
      decoration: BoxDecoration(color: Colors.white.withValues(alpha: 0.05), borderRadius: BorderRadius.circular(999), border: Border.all(color: StudioTokens.borderGlass, width: 0.8)),
      child: Row(
        children: <Widget>[
          _buildTabBtn(const ValueKey<String>('gallery_tab_presets'), 'Presets ($total)', _tab == _GalleryTab.presets, () => setState(() => _tab = _GalleryTab.presets)),
          _buildTabBtn(const ValueKey<String>('gallery_tab_customize'), 'Customize', _tab == _GalleryTab.customize, () => setState(() => _tab = _GalleryTab.customize)),
        ],
      ),
    );
  }

  Widget _buildTabBtn(Key key, String label, bool active, VoidCallback onTap) {
    return Expanded(
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          key: key,
          onTap: onTap,
          borderRadius: BorderRadius.circular(999),
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 150),
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 5),
            decoration: BoxDecoration(
              color: active ? Colors.white.withValues(alpha: 0.14) : Colors.transparent,
              borderRadius: BorderRadius.circular(999),
              border: Border.all(color: active ? StudioTokens.borderSpecular : Colors.transparent, width: 0.8),
            ),
            child: FittedBox(
              fit: BoxFit.scaleDown,
              child: Text(label, maxLines: 1, style: TextStyle(color: active ? StudioTokens.textPrimary : StudioTokens.textMuted, fontSize: 11, fontWeight: active ? FontWeight.w600 : FontWeight.w500)),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildSearchField({required bool isMicro, required int total}) {
    final OutlineInputBorder border = OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: const BorderSide(color: StudioTokens.borderGlass));
    return TextField(
      key: const ValueKey<String>('style_gallery_search'),
      controller: _searchController,
      onChanged: _onQueryChanged,
      style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12),
      decoration: InputDecoration(
        isDense: true,
        hintText: isMicro ? 'Search...' : 'Search $total styles...',
        hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 11.5),
        prefixIcon: const Icon(Icons.search_rounded, size: 15, color: StudioTokens.textMuted),
        suffixIcon: _query.isNotEmpty
            ? IconButton(
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 26, minHeight: 26),
                icon: const Icon(Icons.close_rounded, size: 14, color: StudioTokens.textMuted),
                onPressed: () {
                  _searchController.clear();
                  _onQueryChanged('');
                },
              )
            : null,
        filled: true,
        fillColor: Colors.white.withValues(alpha: 0.045),
        contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 7),
        border: border,
        enabledBorder: border,
      ),
    );
  }

  Widget _buildCategoryPills(BuildContext context) {
    final ColorScheme scheme = Theme.of(context).colorScheme;
    final List<CaptionStyleCategory?> pills = <CaptionStyleCategory?>[null, ...CaptionStyleCategory.values];
    return SizedBox(
      height: 28,
      child: ListView.separated(
        scrollDirection: Axis.horizontal,
        itemCount: pills.length,
        separatorBuilder: (_, _) => const SizedBox(width: 6),
        itemBuilder: (BuildContext _, int index) {
          final CaptionStyleCategory? cat = pills[index];
          final bool active = cat == _selectedCategory;
          final Color pillBg = active ? scheme.primary : Colors.white.withValues(alpha: 0.04);
          final Color pillFg = active ? highContrastInkFor(pillBg) : StudioTokens.textMuted;
          return InkWell(
            key: ValueKey<String>('category_pill_${cat == null ? 'all' : cat.slug}'),
            onTap: () => _onCategorySelected(cat),
            borderRadius: BorderRadius.circular(999),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
              decoration: BoxDecoration(
                color: pillBg,
                borderRadius: BorderRadius.circular(999),
                border: Border.all(color: active ? scheme.primary : StudioTokens.borderGlass, width: 0.8),
              ),
              child: Text(cat == null ? 'All' : cat.label, style: TextStyle(color: pillFg, fontSize: 11, fontWeight: active ? FontWeight.w700 : FontWeight.w500)),
            ),
          );
        },
      ),
    );
  }

  Widget _buildStyleGrid(BuildContext context, List<ProCaptionStylePreset> filtered, double width) {
    final ColorScheme scheme = Theme.of(context).colorScheme;
    if (filtered.isEmpty) {
      return Center(
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              const Text('No matching styles', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textMuted, fontSize: 11.5)),
              const SizedBox(height: 6),
              StudioGlassActionChip(
                icon: Icons.filter_alt_off_rounded,
                label: 'Reset',
                onTap: () {
                  _searchController.clear();
                  setState(() {
                    _query = '';
                    _selectedCategory = null;
                  });
                  widget.controller?.setStyleSearchQuery('');
                  widget.controller?.setSelectedCategory(null);
                },
              ),
            ],
          ),
        ),
      );
    }

    final int cols = width >= 640 ? 3 : (width >= 220 ? 2 : 1);
    return GridView.builder(
      itemCount: filtered.length,
      gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: cols, mainAxisSpacing: 8, crossAxisSpacing: 8, childAspectRatio: cols == 1 ? 2.1 : 1.38),
      itemBuilder: (BuildContext _, int index) {
        final ProCaptionStylePreset preset = filtered[index];
        final bool selected = preset.id == widget.selectedPreset.id;
        final Color cardBg = selected ? scheme.primaryContainer : Colors.white.withValues(alpha: 0.035);
        final Color cardFg = selected ? highContrastInkFor(cardBg) : StudioTokens.textSecondary;
        final Color sfxColor = selected ? highContrastInkFor(cardBg) : StudioTokens.accentCyan;
        return InkWell(
          key: ValueKey<String>('style_card_${preset.id}'),
          onTap: () {
            widget.controller?.selectStyle(preset.id);
            widget.onSelectPreset(preset);
          },
          borderRadius: BorderRadius.circular(14),
          child: Container(
            padding: const EdgeInsets.all(8),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: BorderRadius.circular(14),
              border: Border.all(color: selected ? scheme.primary : StudioTokens.borderGlass, width: selected ? 1.4 : 0.8),
            ),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: <Widget>[
                Expanded(
                  child: Container(
                    width: double.infinity,
                    padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 2),
                    decoration: BoxDecoration(
                      color: const Color(0xFF0E1322),
                      borderRadius: BorderRadius.circular(9),
                    ),
                    child: Center(
                      child: FittedBox(fit: BoxFit.scaleDown, child: LiveStyledCaptionText(preset: preset, words: const <String>['The', 'boy', 'slips'], activeIndex: 1, fontSize: 13.5)),
                    ),
                  ),
                ),
                const SizedBox(height: 4),
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: <Widget>[
                    Expanded(child: Text(preset.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: cardFg, fontSize: 10.5, fontWeight: FontWeight.w600))),
                    if (preset.hasSfx) Icon(Icons.volume_up_rounded, size: 11, color: sfxColor),
                  ],
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}
