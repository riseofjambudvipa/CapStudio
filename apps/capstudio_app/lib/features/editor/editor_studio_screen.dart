// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_palettes.dart';
import 'caption_overlay.dart';
import 'caption_style_registry.dart';
import 'editor_studio_controller.dart';

/// Responsive zero-overflow CapStudio Editor Studio (`120x240` to `3840x2160`)
/// with live [CaptionOverlay] preview, searchable 120-Style Gallery + Customizer,
/// Word-Level Caption Editor, Auto-SFX bar, and `.srt` preview dialog.
class EditorStudioScreen extends StatefulWidget {
  /// Creates the CapStudio Editor Studio screen.
  const EditorStudioScreen({super.key, this.controller});

  /// Optional external controller for state inspection and testing.
  final EditorStudioController? controller;

  @override
  State<EditorStudioScreen> createState() => _EditorStudioScreenState();
}

class _EditorStudioScreenState extends State<EditorStudioScreen> {
  late final EditorStudioController _controller;
  late final bool _ownsController;
  late final TextEditingController _searchController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? EditorStudioController();
    _searchController = TextEditingController(text: _controller.styleSearchQuery);
  }

  @override
  void dispose() {
    _searchController.dispose();
    if (_ownsController) _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, Widget? _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final bool isWide = constraints.maxWidth >= 960;
                final double pad = isMicro ? 4 : 16;
                final double gap = isMicro ? 6 : 12;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(pad),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      _buildTopBar(context, isMicro: isMicro),
                      SizedBox(height: gap),
                      if (isWide)
                        Row(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: <Widget>[
                            Expanded(
                              flex: 5,
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.stretch,
                                children: <Widget>[
                                  _buildPreviewCanvas(context, colors, isMicro: false),
                                  SizedBox(height: gap),
                                  _buildWordAndSfxPanel(context, colors, isMicro: false),
                                ],
                              ),
                            ),
                            SizedBox(width: gap),
                            Expanded(
                              flex: 4,
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.stretch,
                                children: <Widget>[
                                  _buildStyleGallery(context, colors, isMicro: false),
                                  SizedBox(height: gap),
                                  _buildStyleCustomizer(context, colors, isMicro: false),
                                ],
                              ),
                            ),
                          ],
                        )
                      else ...<Widget>[
                        _buildPreviewCanvas(context, colors, isMicro: isMicro),
                        SizedBox(height: gap),
                        _buildStyleGallery(context, colors, isMicro: isMicro),
                        SizedBox(height: gap),
                        _buildStyleCustomizer(context, colors, isMicro: isMicro),
                        SizedBox(height: gap),
                        _buildWordAndSfxPanel(context, colors, isMicro: isMicro),
                      ],
                    ],
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }

  Widget _buildTopBar(BuildContext context, {required bool isMicro}) {
    final TextTheme text = Theme.of(context).textTheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text('Editor Studio', maxLines: 1, overflow: TextOverflow.ellipsis, style: isMicro ? text.titleSmall : text.titleLarge),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            OutlinedButton(key: const Key('editor_undo_button'), onPressed: _controller.canUndo ? _controller.undo : null, child: const Text('Undo')),
            OutlinedButton(key: const Key('editor_redo_button'), onPressed: _controller.canRedo ? _controller.redo : null, child: const Text('Redo')),
            FilledButton.tonal(key: const Key('editor_srt_button'), onPressed: () => _showSrtPreviewDialog(context), child: Text(isMicro ? 'SRT' : 'SRT Preview')),
          ],
        ),
      ],
    );
  }

  Widget _buildPreviewCanvas(BuildContext context, ColorScheme colors, {required bool isMicro}) {
    final KineticCaptionStyle style = _controller.selectedStyle;
    return _sectionBox(
      color: colors.surfaceContainerHighest,
      isMicro: isMicro,
      children: <Widget>[
        Container(
          key: const Key('editor_preview_canvas'),
          height: isMicro ? 96.0 : 210.0,
          decoration: BoxDecoration(
            gradient: const LinearGradient(begin: AlignmentDirectional.topStart, end: AlignmentDirectional.bottomEnd, colors: <Color>[Color(0xFF0F172A), Color(0xFF1E293B)]),
            borderRadius: BorderRadius.circular(8),
          ),
          child: CaptionOverlay(
            words: _controller.visiblePhraseWords,
            activeWordId: _controller.activeWord?.id,
            style: style,
            fontScale: _controller.fontScale,
            strokeWidth: _controller.strokeWidth,
            uppercase: _controller.uppercase,
          ),
        ),
        const SizedBox(height: 6),
        Semantics(
          label: 'Editor Playhead Position',
          child: Slider(
            key: const Key('editor_playhead_slider'),
            min: 0.0,
            max: _controller.totalDurationMs.toDouble(),
            value: _controller.playheadMs.clamp(0, _controller.totalDurationMs).toDouble(),
            semanticFormatterCallback: (double v) => '${v.round()} ms',
            onChanged: (double v) => _controller.setPlayheadMs(v.round()),
          ),
        ),
        Text(
          '${_controller.playheadMs}ms / ${_controller.totalDurationMs}ms · ${style.name}',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: Theme.of(context).textTheme.labelSmall,
        ),
      ],
    );
  }

  Widget _buildStyleGallery(BuildContext context, ColorScheme colors, {required bool isMicro}) {
    final List<KineticCaptionStyle> styles = _controller.filteredStyles;
    final TextTheme text = Theme.of(context).textTheme;
    final Color chipInk = highContrastInkFor(colors.primaryContainer);
    return _sectionBox(
      color: colors.surfaceContainerHigh,
      isMicro: isMicro,
      children: <Widget>[
        Text('120 Kinetic Caption Styles', maxLines: 1, overflow: TextOverflow.ellipsis, style: isMicro ? text.labelLarge : text.titleMedium),
        const SizedBox(height: 4),
        Text('${styles.length} matching styles', key: const Key('editor_style_count_label'), maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall),
        const SizedBox(height: 6),
        TextField(
          key: const Key('editor_style_search_field'),
          controller: _searchController,
          onChanged: _controller.setStyleSearchQuery,
          decoration: InputDecoration(
            isDense: true,
            hintText: isMicro ? 'Search...' : 'Search 120 styles, SFX, category...',
            border: const OutlineInputBorder(),
            contentPadding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 10, vertical: isMicro ? 6 : 8),
          ),
        ),
        const SizedBox(height: 6),
        SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(
            children: <Widget>[
              _categoryChip(const Key('editor_category_all'), 'All', _controller.selectedCategory == null, colors, chipInk, () => _controller.setSelectedCategory(null)),
              for (final CaptionStyleCategory cat in CaptionStyleRegistry.categories)
                _categoryChip(Key('editor_category_${cat.slug}'), cat.label, _controller.selectedCategory == cat, colors, chipInk, () => _controller.setSelectedCategory(cat)),
            ],
          ),
        ),
        const SizedBox(height: 6),
        SizedBox(
          height: isMicro ? 130 : 210,
          child: styles.isEmpty
              ? const Center(child: Text('No styles match filter', maxLines: 2, overflow: TextOverflow.ellipsis))
              : ListView.builder(
                  itemCount: styles.length,
                  itemExtent: isMicro ? 46 : 56,
                  itemBuilder: (BuildContext context, int index) {
                    final KineticCaptionStyle item = styles[index];
                    final bool selected = item.id == _controller.selectedStyle.id;
                    final Color cardBg = selected ? colors.primaryContainer : colors.surface;
                    final Color cardFg = selected ? highContrastInkFor(cardBg) : colors.onSurface;
                    return Padding(
                      padding: const EdgeInsets.only(bottom: 4),
                      child: InkWell(
                        key: Key('editor_style_card_${item.id}'),
                        onTap: () => _controller.selectStyle(item.id),
                        borderRadius: BorderRadius.circular(8),
                        child: Container(
                          padding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 10, vertical: 4),
                          decoration: BoxDecoration(
                            color: cardBg,
                            borderRadius: BorderRadius.circular(8),
                            border: Border.all(color: selected ? colors.primary : colors.outlineVariant),
                          ),
                          child: Column(
                            mainAxisAlignment: MainAxisAlignment.center,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text(item.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: cardFg, fontWeight: item.fontWeight, fontSize: isMicro ? 10 : 13)),
                              Text('${item.category.label} · ${item.defaultSfx}', maxLines: 1, overflow: TextOverflow.ellipsis, style: (text.labelSmall ?? const TextStyle(fontSize: 11)).copyWith(color: cardFg)),
                            ],
                          ),
                        ),
                      ),
                    );
                  },
                ),
        ),
      ],
    );
  }

  Widget _categoryChip(Key key, String label, bool selected, ColorScheme colors, Color chipInk, VoidCallback onTap) {
    return Padding(
      padding: const EdgeInsetsDirectional.only(end: 6),
      child: ChoiceChip(
        key: key,
        label: Text(label),
        selected: selected,
        selectedColor: colors.primaryContainer,
        checkmarkColor: chipInk,
        labelStyle: TextStyle(color: selected ? chipInk : colors.onSurface),
        onSelected: (_) => onTap(),
      ),
    );
  }

  Widget _buildStyleCustomizer(BuildContext context, ColorScheme colors, {required bool isMicro}) {
    final TextTheme text = Theme.of(context).textTheme;
    final Color chipInk = highContrastInkFor(colors.primaryContainer);
    return _sectionBox(
      color: colors.surfaceContainerHigh,
      isMicro: isMicro,
      children: <Widget>[
        Text('Style Customizer', maxLines: 1, overflow: TextOverflow.ellipsis, style: isMicro ? text.labelLarge : text.titleMedium),
        const SizedBox(height: 4),
        Text('Scale: ${_controller.fontScale.toStringAsFixed(2)}x', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall),
        Semantics(label: 'Caption Font Scale', child: Slider(key: const Key('editor_font_scale_slider'), min: 0.6, max: 2.0, value: _controller.fontScale, semanticFormatterCallback: (double v) => '${v.toStringAsFixed(2)}x', onChanged: _controller.setFontScale)),
        Text('Stroke: ${_controller.strokeWidth.toStringAsFixed(1)}px', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall),
        Semantics(label: 'Caption Stroke Width', child: Slider(key: const Key('editor_stroke_width_slider'), min: 0.0, max: 8.0, value: _controller.strokeWidth, semanticFormatterCallback: (double v) => '${v.toStringAsFixed(1)} px', onChanged: _controller.setStrokeWidth)),
        Wrap(
          spacing: 6,
          runSpacing: 4,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            FilterChip(
              key: const Key('editor_uppercase_switch'),
              label: Text(isMicro ? 'CAPS' : 'Uppercase'),
              selected: _controller.uppercase,
              selectedColor: colors.primaryContainer,
              checkmarkColor: chipInk,
              labelStyle: TextStyle(color: _controller.uppercase ? chipInk : colors.onSurface),
              onSelected: _controller.setUppercase,
            ),
            TextButton(onPressed: _controller.resetCustomizer, child: const Text('Reset')),
          ],
        ),
      ],
    );
  }

  Widget _buildWordAndSfxPanel(BuildContext context, ColorScheme colors, {required bool isMicro}) {
    final TextTheme text = Theme.of(context).textTheme;
    final Color chipInk = highContrastInkFor(colors.primaryContainer);
    return _sectionBox(
      color: colors.surfaceContainerHigh,
      isMicro: isMicro,
      children: <Widget>[
        Text('Words & Auto-SFX', maxLines: 1, overflow: TextOverflow.ellipsis, style: isMicro ? text.labelLarge : text.titleMedium),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            FilterChip(
              key: const Key('editor_auto_sfx_toggle'),
              label: Text(isMicro ? 'Auto-SFX' : 'Auto-Fill SFX'),
              selected: _controller.autoFillSfx,
              selectedColor: colors.primaryContainer,
              checkmarkColor: chipInk,
              labelStyle: TextStyle(color: _controller.autoFillSfx ? chipInk : colors.onSurface),
              onSelected: _controller.toggleAutoFillSfx,
            ),
            OutlinedButton(key: const Key('editor_apply_auto_sfx_button'), onPressed: _controller.applyAutoFillSfx, child: Text(isMicro ? 'Fill' : 'Apply SFX')),
            FilledButton.tonal(key: const Key('editor_add_word_button'), onPressed: () => _controller.addWord(text: 'New'), child: Text(isMicro ? '+Word' : 'Add Word')),
          ],
        ),
        const SizedBox(height: 4),
        Text('${_controller.words.length} words · ${_controller.sfxAssignedCount} SFX cues', maxLines: 1, overflow: TextOverflow.ellipsis, style: text.labelSmall),
        const SizedBox(height: 6),
        for (final CaptionWord word in _controller.words) _buildWordCard(context, colors, word, isMicro: isMicro),
      ],
    );
  }

  Widget _buildWordCard(BuildContext context, ColorScheme colors, CaptionWord word, {required bool isMicro}) {
    final bool isActive = _controller.activeWord?.id == word.id;
    final Color cardBg = isActive ? colors.secondaryContainer : colors.surface;
    final Color cardFg = isActive ? highContrastInkFor(cardBg) : colors.onSurface;
    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: InkWell(
        key: Key('editor_word_row_${word.id}'),
        onTap: () => _controller.setPlayheadMs(word.startMs),
        borderRadius: BorderRadius.circular(8),
        child: Container(
          padding: EdgeInsets.all(isMicro ? 4 : 8),
          decoration: BoxDecoration(
            color: cardBg,
            borderRadius: BorderRadius.circular(8),
            border: Border.all(color: isActive ? colors.primary : colors.outlineVariant),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('${word.emoji.isNotEmpty ? '${word.emoji} ' : ''}${word.text}', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: cardFg, fontWeight: FontWeight.w700, fontSize: isMicro ? 10 : 13)),
              Text('${word.startMs}-${word.endMs}ms${word.sfx.isNotEmpty ? ' · ${word.sfx}' : ''}', maxLines: 1, overflow: TextOverflow.ellipsis, style: (Theme.of(context).textTheme.labelSmall ?? const TextStyle(fontSize: 11)).copyWith(color: cardFg)),
              const SizedBox(height: 4),
              Wrap(
                spacing: 4,
                runSpacing: 4,
                children: <Widget>[
                  TextButton(key: Key('editor_word_split_${word.id}'), style: TextButton.styleFrom(foregroundColor: cardFg), onPressed: () => _controller.splitWord(word.id), child: const Text('Split')),
                  TextButton(key: Key('editor_word_delete_${word.id}'), style: TextButton.styleFrom(foregroundColor: cardFg), onPressed: () => _controller.deleteWord(word.id), child: const Text('Del')),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _sectionBox({required Color color, required bool isMicro, required List<Widget> children}) {
    return Container(
      padding: EdgeInsets.all(isMicro ? 4 : 10),
      decoration: BoxDecoration(color: color, borderRadius: BorderRadius.circular(10)),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: children),
    );
  }

  Future<void> _showSrtPreviewDialog(BuildContext context) {
    final String srt = _controller.exportSrt();
    return showDialog<void>(
      context: context,
      builder: (BuildContext dialogContext) => AlertDialog(
        title: const Text('SRT Export Preview'),
        content: SingleChildScrollView(
          child: SelectableText(srt.isEmpty ? '(No caption cues)' : srt, key: const Key('editor_srt_preview_text')),
        ),
        actions: <Widget>[
          TextButton(onPressed: () => Navigator.of(dialogContext).pop(), child: const Text('Close')),
        ],
      ),
    );
  }
}
