// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import 'content_tool_widgets.dart';
import 'content_tools_catalog.dart';

/// Responsive Viral Creator Content Tools screen with search, category filter,
/// 12-language locale switcher preview (including RTL), WCAG-AA palette preview,
/// and interactive deterministic dry-run runner.
class ContentToolsScreen extends StatefulWidget {
  const ContentToolsScreen({
    super.key,
    this.initialLocale = 'en',
    this.initialPalette = StudioPaletteId.obsidianPro,
  });

  final String initialLocale;
  final StudioPaletteId initialPalette;

  @override
  State<ContentToolsScreen> createState() => _ContentToolsScreenState();
}

class _ContentToolsScreenState extends State<ContentToolsScreen> {
  late String _localeCode;
  late StudioPaletteId _paletteId;
  ContentToolCategory? _selectedCategory;
  String _searchQuery = '';
  late ContentToolDefinition _selectedTool;
  ToolDryRunResult? _lastResult;
  late final TextEditingController _searchController;
  late final TextEditingController _toolInputController;

  @override
  void initState() {
    super.initState();
    _localeCode = CapStudioL10n.normalizeLocale(widget.initialLocale);
    _paletteId = widget.initialPalette;
    _selectedTool = ContentToolsCatalog.allTools.first;
    _searchController = TextEditingController();
    _toolInputController = TextEditingController(
      text: _selectedTool.defaultSampleInput,
    );
  }

  @override
  void dispose() {
    _searchController.dispose();
    _toolInputController.dispose();
    super.dispose();
  }

  void _selectTool(ContentToolDefinition tool) {
    setState(() {
      _selectedTool = tool;
      _toolInputController.text = tool.defaultSampleInput;
      _lastResult = null;
    });
  }

  void _runDryRun() {
    setState(() {
      _lastResult = ContentToolsCatalog.executeDryRun(
        _selectedTool,
        input: _toolInputController.text,
      );
    });
  }

  String _categoryLabel(CapStudioL10n l10n, ContentToolCategory? category) =>
      switch (category) {
        null => l10n.t('category_all'),
        ContentToolCategory.creation => l10n.t('category_creation'),
        ContentToolCategory.editing => l10n.t('category_editing'),
        ContentToolCategory.growth => l10n.t('category_growth'),
        ContentToolCategory.distribution => l10n.t('category_distribution'),
      };

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(_localeCode);
    final StudioPalette palette = StudioPalettes.byId(_paletteId);
    final List<ContentToolDefinition> tools = ContentToolsCatalog.filter(
      query: _searchQuery,
      category: _selectedCategory,
    );

    return Directionality(
      textDirection: l10n.textDirection,
      child: Theme(
        data: buildStudioThemeData(
          palette,
          reduceTransparency: MediaQuery.highContrastOf(context),
        ),
        child: Scaffold(
          backgroundColor: palette.background,
          body: SafeArea(
            child: LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final bool isWide = constraints.maxWidth >= 900;
                final int cols = constraints.maxWidth >= 1600 ? 3 : 2;
                final Widget runner = ContentToolRunnerPanel(
                  tool: _selectedTool,
                  l10n: l10n,
                  palette: palette,
                  inputController: _toolInputController,
                  result: _lastResult,
                  isMicro: isMicro,
                  onExecute: _runDryRun,
                );

                return SingleChildScrollView(
                  padding: EdgeInsets.all(isMicro ? 4 : 12),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      _buildHeader(l10n, palette, isMicro, tools.length),
                      SizedBox(height: isMicro ? 6 : 10),
                      _buildControls(l10n, palette, isMicro),
                      SizedBox(height: isMicro ? 6 : 10),
                      _buildCategoryBar(l10n, palette, isMicro),
                      SizedBox(height: isMicro ? 8 : 12),
                      if (isWide)
                        Row(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: <Widget>[
                            Expanded(
                              flex: 3,
                              child: _buildToolList(
                                tools, l10n, palette, isMicro: false, cols: cols,
                              ),
                            ),
                            const SizedBox(width: 12),
                            Expanded(flex: 2, child: runner),
                          ],
                        )
                      else ...<Widget>[
                        runner,
                        SizedBox(height: isMicro ? 8 : 12),
                        _buildToolList(
                          tools, l10n, palette, isMicro: isMicro, cols: 1,
                        ),
                      ],
                    ],
                  ),
                );
              },
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildHeader(
    CapStudioL10n l10n,
    StudioPalette p,
    bool isMicro,
    int count,
  ) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(
          l10n.t('tools_title'),
          key: const Key('content_tools_title'),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: p.onBackground,
            fontSize: isMicro ? 13 : 20,
            fontWeight: FontWeight.w700,
          ),
        ),
        if (!isMicro)
          Text(
            l10n.t('tools_subtitle'),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: p.secondaryText, fontSize: 13),
          ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 6,
          runSpacing: 4,
          children: <Widget>[
            ToolBadge(
              label:
                  '$count/${ContentToolsCatalog.allTools.length} '
                  '${l10n.t('tools_count')}',
              background: p.surface,
              foreground: p.onSurface,
              borderColor: p.border,
              isMicro: isMicro,
            ),
            if (l10n.isRtl)
              ToolBadge(
                key: const Key('content_tools_rtl_badge'),
                label: l10n.t('rtl_active'),
                background: p.accent,
                foreground: p.onAccent,
                borderColor: p.accent,
                isMicro: isMicro,
              ),
          ],
        ),
      ],
    );
  }

  Widget _buildControls(CapStudioL10n l10n, StudioPalette p, bool isMicro) {
    final OutlineInputBorder border = OutlineInputBorder(
      borderSide: BorderSide(color: p.border),
      borderRadius: BorderRadius.circular(8),
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        TextField(
          key: const Key('content_tools_search_field'),
          controller: _searchController,
          style: TextStyle(color: p.onSurface, fontSize: isMicro ? 11 : 14),
          onChanged: (String v) => setState(() => _searchQuery = v),
          decoration: InputDecoration(
            isDense: true,
            filled: true,
            fillColor: p.surface,
            hintText: l10n.t('search_hint'),
            hintStyle: TextStyle(
              color: p.secondaryText,
              fontSize: isMicro ? 10 : 13,
            ),
            contentPadding: EdgeInsets.symmetric(
              horizontal: isMicro ? 6 : 10,
              vertical: isMicro ? 6 : 10,
            ),
            border: border,
            enabledBorder: border,
          ),
        ),
        SizedBox(height: isMicro ? 4 : 8),
        Wrap(
          spacing: 8,
          runSpacing: 6,
          children: <Widget>[
            _dropdownShell<String>(
              key: const Key('content_tools_locale_dropdown'),
              palette: p,
              isMicro: isMicro,
              maxWidth: isMicro ? 110 : 210,
              value: _localeCode,
              items: CapStudioL10n.localeInfos
                  .map(
                    (CapStudioLocaleInfo info) => DropdownMenuItem<String>(
                      value: info.code,
                      child: Text(
                        isMicro
                            ? info.code.toUpperCase()
                            : '${info.code.toUpperCase()} · ${info.nativeName}',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                  )
                  .toList(growable: false),
              onChanged: (String? next) {
                if (next != null) setState(() => _localeCode = next);
              },
            ),
            _dropdownShell<StudioPaletteId>(
              key: const Key('content_tools_palette_dropdown'),
              palette: p,
              isMicro: isMicro,
              maxWidth: isMicro ? 110 : 230,
              value: _paletteId,
              items: StudioPalettes.all
                  .map(
                    (StudioPalette sp) => DropdownMenuItem<StudioPaletteId>(
                      value: sp.id,
                      child: Text(
                        sp.name,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                  )
                  .toList(growable: false),
              onChanged: (StudioPaletteId? next) {
                if (next != null) setState(() => _paletteId = next);
              },
            ),
          ],
        ),
      ],
    );
  }

  Widget _dropdownShell<T>({
    required Key key,
    required StudioPalette palette,
    required bool isMicro,
    required double maxWidth,
    required T value,
    required List<DropdownMenuItem<T>> items,
    required ValueChanged<T?> onChanged,
  }) {
    return ConstrainedBox(
      constraints: BoxConstraints(maxWidth: maxWidth),
      child: Container(
        padding: EdgeInsets.symmetric(horizontal: isMicro ? 4 : 8),
        decoration: BoxDecoration(
          color: palette.surface,
          border: Border.all(color: palette.border),
          borderRadius: BorderRadius.circular(8),
        ),
        child: DropdownButtonHideUnderline(
          child: DropdownButton<T>(
            key: key,
            value: value,
            isExpanded: true,
            isDense: true,
            dropdownColor: palette.surface,
            style: TextStyle(
              color: palette.onSurface,
              fontSize: isMicro ? 10 : 13,
            ),
            items: items,
            onChanged: onChanged,
          ),
        ),
      ),
    );
  }

  Widget _buildCategoryBar(CapStudioL10n l10n, StudioPalette p, bool isMicro) {
    const List<ContentToolCategory?> cats = <ContentToolCategory?>[
      null,
      ContentToolCategory.creation,
      ContentToolCategory.editing,
      ContentToolCategory.growth,
      ContentToolCategory.distribution,
    ];
    return Wrap(
      spacing: isMicro ? 4 : 6,
      runSpacing: isMicro ? 4 : 6,
      children: cats.map((ContentToolCategory? cat) {
        final bool selected = _selectedCategory == cat;
        return InkWell(
          key: Key('content_tools_cat_${cat?.name ?? 'all'}'),
          onTap: () => setState(() => _selectedCategory = cat),
          borderRadius: BorderRadius.circular(16),
          child: ToolBadge(
            label: _categoryLabel(l10n, cat),
            background: selected ? p.accent : p.surface,
            foreground: selected ? p.onAccent : p.onSurface,
            borderColor: selected ? p.accent : p.border,
            isMicro: isMicro,
          ),
        );
      }).toList(growable: false),
    );
  }

  Widget _buildToolList(
    List<ContentToolDefinition> tools,
    CapStudioL10n l10n,
    StudioPalette p, {
    required bool isMicro,
    required int cols,
  }) {
    if (tools.isEmpty) {
      return Container(
        padding: EdgeInsets.all(isMicro ? 8 : 16),
        decoration: BoxDecoration(
          color: p.surface,
          border: Border.all(color: p.border),
          borderRadius: BorderRadius.circular(10),
        ),
        child: Text(
          l10n.t('no_tools_found'),
          style: TextStyle(color: p.secondaryText, fontSize: isMicro ? 11 : 14),
        ),
      );
    }
    Widget cardFor(ContentToolDefinition tool) => ContentToolCard(
      tool: tool,
      l10n: l10n,
      palette: p,
      categoryLabel: _categoryLabel(l10n, tool.category),
      selected: _selectedTool.id == tool.id,
      isMicro: isMicro,
      onTap: () => _selectTool(tool),
    );

    if (cols == 1) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: tools
            .map(
              (ContentToolDefinition t) => Padding(
                padding: EdgeInsets.only(bottom: isMicro ? 6 : 8),
                child: cardFor(t),
              ),
            )
            .toList(growable: false),
      );
    }
    final List<Widget> rows = <Widget>[];
    for (int i = 0; i < tools.length; i += cols) {
      rows.add(
        Padding(
          padding: const EdgeInsets.only(bottom: 8),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              for (int c = 0; c < cols; c++) ...<Widget>[
                if (c > 0) const SizedBox(width: 8),
                Expanded(
                  child: i + c < tools.length
                      ? cardFor(tools[i + c])
                      : const SizedBox.shrink(),
                ),
              ],
            ],
          ),
        ),
      );
    }
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: rows);
  }
}
