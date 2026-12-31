// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — 141-Style Live Visual Caption Gallery & Customizer Switcher
// Module:      apps/capstudio_app/lib/features/studio/caption_style_cards.dart
// Purpose:     Exposes 120 core styles from CaptionStyleRegistry and all 141
//              unique parity styles (120 + 21 from CaptionStyleParityCatalog)
//              in a v1.0-inspired 3-column Obsidian Amber grid with top action
//              strip (Customize, Save Current, Brand Kits, Community), NEW
//              badge on Kinetic Pop, rich cards, and quick Edit pill badge.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_palettes.dart';
import '../editor/caption_style_registry.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_actions_bar.dart';
import 'caption_style_customizer.dart';
import 'caption_style_preset_model.dart';
import 'caption_style_rich_preview.dart';

export 'caption_style_preset_model.dart';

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

/// Type alias for caption style presets preserved for callers.
typedef ProCaptionStyleGallery = ProCaptionStyleBrowser;

class _ProCaptionStyleBrowserState extends State<ProCaptionStyleBrowser> {
  _GalleryTab _tab = _GalleryTab.presets;
  CaptionStyleCategory? _selectedCategory;
  String _query = '';
  final TextEditingController _searchController = TextEditingController();
  final List<ProCaptionStylePreset> _savedCustomPresets = <ProCaptionStylePreset>[];
  final Set<String> _mutedSfxIds = <String>{};

  List<ProCaptionStylePreset> get _catalog => <ProCaptionStylePreset>[
        ..._savedCustomPresets,
        ...(widget.includeParityStyles ? kProCaptionParityPresets : kProCaptionPresets),
      ];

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

  Future<void> _handleSaveCurrent() async {
    final ProCaptionStylePreset? saved = await showSaveCaptionPresetDialog(
      context,
      currentPreset: widget.selectedPreset,
    );
    if (saved == null || !mounted) return;
    setState(() => _savedCustomPresets.insert(0, saved));
    widget.onSelectPreset(saved);
  }

  Future<void> _handleBrandKits() async {
    final QuickBrandKit? kit = await showBrandKitsQuickDialog(context);
    if (kit == null || !mounted) return;
    final ProCaptionStylePreset branded = widget.selectedPreset.copyWith(
      highlightColor: kit.highlightColor,
    );
    widget.onPresetCustomized?.call(branded);
    widget.onSelectPreset(branded);
  }

  Future<void> _handleCommunity() async {
    final CommunityStylePack? pack = await showCommunityPacksDialog(context);
    if (pack == null || !mounted) return;
    _searchController.text = pack.searchQuery;
    _onQueryChanged(pack.searchQuery);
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
                const Expanded(
                  child: Text(
                    'Caption Styles',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: StudioTokens.textPrimary, fontSize: 14, fontWeight: FontWeight.w700, letterSpacing: -0.2),
                  ),
                ),
                if (!isMicro) StudioBadgePill(label: '${filtered.length} / $total', accent: StudioTokens.accentAmber),
              ],
            ),
            SizedBox(height: isMicro ? 6 : 8),
            _buildSegmentedTabs(total),
            SizedBox(height: isMicro ? 6 : 8),
            if (_tab == _GalleryTab.customize)
              Expanded(
                child: CaptionStyleCustomizerPanel(
                  selectedPreset: widget.selectedPreset,
                  controller: widget.controller,
                  onPresetCustomized: widget.onPresetCustomized,
                  onSaveCurrent: _handleSaveCurrent,
                ),
              )
            else ...<Widget>[
              CaptionStyleActionsBar(
                isMicro: isMicro,
                onCustomize: () => setState(() => _tab = _GalleryTab.customize),
                onSaveCurrent: _handleSaveCurrent,
                onBrandKits: _handleBrandKits,
                onCommunity: _handleCommunity,
              ),
              SizedBox(height: isMicro ? 6 : 8),
              _buildSearchField(isMicro: isMicro, total: total),
              SizedBox(height: isMicro ? 6 : 8),
              _buildCategoryPills(ctx, isMicro: isMicro),
              SizedBox(height: isMicro ? 6 : 8),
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
      decoration: BoxDecoration(
        color: Colors.white.withValues(alpha: 0.045),
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: StudioTokens.borderGlass, width: 0.8),
      ),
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
          borderRadius: BorderRadius.circular(8),
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 150),
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 5),
            decoration: BoxDecoration(
              color: active ? StudioTokens.accentAmber.withValues(alpha: 0.18) : Colors.transparent,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: active ? StudioTokens.accentAmber.withValues(alpha: 0.65) : Colors.transparent, width: 0.85),
            ),
            child: FittedBox(
              fit: BoxFit.scaleDown,
              child: Text(
                label,
                maxLines: 1,
                style: TextStyle(color: active ? StudioTokens.textPrimary : StudioTokens.textMuted, fontSize: 11, fontWeight: active ? FontWeight.w700 : FontWeight.w500),
              ),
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
        hintText: isMicro ? 'Search...' : 'Search $total styles or fonts...',
        hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 11.5),
        prefixIcon: const Icon(Icons.search_rounded, size: 15, color: StudioTokens.textMuted),
        suffixIcon: _query.isNotEmpty
            ? IconButton(
                padding: EdgeInsets.zero,
                tooltip: 'Clear search',
                constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                icon: const Icon(Icons.close_rounded, size: 14, color: StudioTokens.textMuted),
                onPressed: () {
                  _searchController.clear();
                  _onQueryChanged('');
                },
              )
            : null,
        filled: true,
        fillColor: Colors.white.withValues(alpha: 0.04),
        contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 7),
        border: border,
        enabledBorder: border,
      ),
    );
  }

  Widget _buildCategoryPills(BuildContext context, {required bool isMicro}) {
    final List<CaptionStyleCategory?> pills = <CaptionStyleCategory?>[null, ...CaptionStyleCategory.values];
    return SizedBox(
      height: 28,
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: List<Widget>.generate(pills.length, (int index) {
            final CaptionStyleCategory? cat = pills[index];
            final bool active = cat == _selectedCategory;
            final bool showNewBadge = !isMicro && cat == CaptionStyleCategory.kineticPop;
            final Color pillBg = active ? StudioTokens.accentAmber : Colors.white.withValues(alpha: 0.045);
            final Color pillFg = active ? highContrastInkFor(pillBg) : StudioTokens.textSecondary;
            return Padding(
              padding: EdgeInsetsDirectional.only(end: index == pills.length - 1 ? 0 : 6),
              child: InkWell(
                key: ValueKey<String>('category_pill_${cat == null ? 'all' : cat.slug}'),
                onTap: () => _onCategorySelected(cat),
                borderRadius: BorderRadius.circular(999),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                  decoration: BoxDecoration(
                    color: pillBg,
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(color: active ? StudioTokens.accentAmber : StudioTokens.borderGlass, width: 0.85),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: <Widget>[
                      Flexible(child: Text(cat == null ? 'All' : cat.label, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: pillFg, fontSize: 11, fontWeight: active ? FontWeight.w700 : FontWeight.w500))),
                      if (showNewBadge) ...<Widget>[
                        const SizedBox(width: 4),
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                          decoration: BoxDecoration(color: const Color(0xFFB91C47), borderRadius: BorderRadius.circular(4)),
                          child: const Text('NEW', style: TextStyle(color: Colors.white, fontSize: 7.5, fontWeight: FontWeight.w800)),
                        ),
                      ],
                    ],
                  ),
                ),
              ),
            );
          }),
        ),
      ),
    );
  }

  Widget _buildStyleGrid(BuildContext context, List<ProCaptionStylePreset> filtered, double width) {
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

    final int cols = width >= 310 ? 3 : (width >= 190 ? 2 : 1);
    final double ratio = cols == 1 ? 2.1 : (cols == 3 ? 1.16 : 1.34);
    return GridView.builder(
      itemCount: filtered.length,
      gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: cols, mainAxisSpacing: 8, crossAxisSpacing: 8, childAspectRatio: ratio),
      itemBuilder: (BuildContext _, int index) {
        final ColorScheme scheme = Theme.of(context).colorScheme;
        final ProCaptionStylePreset preset = filtered[index];
        final bool selected = preset.id == widget.selectedPreset.id;
        final bool sfxMuted = _mutedSfxIds.contains(preset.id);
        final StyleCardVisualRecipe recipe = StyleCardVisualRecipe.forPreset(preset);
        final Color cardBg = selected ? scheme.primaryContainer : Colors.white.withValues(alpha: 0.035);
        final Color cardFg = selected ? highContrastInkFor(cardBg) : StudioTokens.textSecondary;
        final Color sfxColor = sfxMuted ? StudioTokens.textMuted : (selected ? highContrastInkFor(cardBg) : StudioTokens.accentAmber);
        return InkWell(
          key: ValueKey<String>('style_card_${preset.id}'),
          onTap: () {
            widget.controller?.selectStyle(preset.id);
            widget.onSelectPreset(preset);
          },
          borderRadius: BorderRadius.circular(12),
          child: Container(
            padding: const EdgeInsets.all(5),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: selected ? StudioTokens.accentAmber : StudioTokens.borderGlass, width: selected ? 1.7 : 0.85),
              boxShadow: selected
                  ? const <BoxShadow>[BoxShadow(color: Color(0x40F97316), blurRadius: 12, offset: Offset(0, 2))]
                  : const <BoxShadow>[],
            ),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: <Widget>[
                Expanded(
                  child: Container(
                    width: double.infinity,
                    decoration: BoxDecoration(
                      gradient: LinearGradient(colors: recipe.cardGradient, begin: AlignmentDirectional.topStart, end: AlignmentDirectional.bottomEnd),
                      borderRadius: BorderRadius.circular(8),
                    ),
                    child: Stack(
                      fit: StackFit.expand,
                      children: <Widget>[
                        Padding(
                          padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 3),
                          child: Center(
                            child: FittedBox(
                              fit: BoxFit.scaleDown,
                              child: LiveStyledCaptionText(
                                preset: preset,
                                words: const <String>['The', 'boy', 'slips'],
                                activeIndex: 1,
                                fontSize: cols == 3 ? 12.0 : 13.5,
                                onLightSurface: recipe.lightSurface,
                              ),
                            ),
                          ),
                        ),
                        if (selected)
                          PositionedDirectional(
                            top: 4,
                            end: 4,
                            child: Semantics(
                              button: true,
                              label: 'Customize ${preset.name} caption style',
                              child: Tooltip(
                                message: 'Customize style',
                                child: GestureDetector(
                                  onTap: () => setState(() => _tab = _GalleryTab.customize),
                                  child: Container(
                                padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 2),
                                decoration: BoxDecoration(
                                  color: StudioTokens.accentAmber,
                                  borderRadius: BorderRadius.circular(5),
                                ),
                                child: const Row(
                                  mainAxisSize: MainAxisSize.min,
                                  children: <Widget>[
                                    Icon(Icons.tune_rounded, size: 8.5, color: Color(0xFF141414)),
                                    SizedBox(width: 2),
                                    Flexible(child: Text('Edit', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: Color(0xFF141414), fontSize: 8.2, fontWeight: FontWeight.w800))),
                                  ],
                                ),
                              ),
                            ),
                          ),
                        ),
                      ),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 4),
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: <Widget>[
                    Expanded(
                      child: Text(
                        preset.name,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(color: cardFg, fontSize: 9.8, fontWeight: FontWeight.w600),
                      ),
                    ),
                    if (preset.hasSfx)
                      Semantics(
                        button: true,
                        toggled: !sfxMuted,
                        label: sfxMuted ? 'Unmute ${preset.name} SFX' : 'Mute ${preset.name} SFX',
                        child: Tooltip(
                          message: sfxMuted ? 'Unmute SFX' : 'Mute SFX',
                          child: GestureDetector(
                            key: ValueKey<String>('style_card_sfx_${preset.id}'),
                            onTap: () => setState(() {
                              if (!_mutedSfxIds.remove(preset.id)) {
                                _mutedSfxIds.add(preset.id);
                              }
                            }),
                            child: Icon(sfxMuted ? Icons.volume_off_rounded : Icons.volume_up_rounded, size: 11.5, color: sfxColor),
                          ),
                        ),
                      ),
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
