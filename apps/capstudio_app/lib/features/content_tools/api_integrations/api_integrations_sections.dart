// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import 'mcp_catalog_models.dart';

/// Client tab labels for MCP configuration snippet generation.
const List<String> kMcpClientTabs = <String>['Claude CLI', 'Claude Desktop', 'Cursor', 'Antigravity'];

double _gridItemWidth(double maxWidth, {double spacing = 10}) {
  final int cols = maxWidth >= 900 ? 3 : (maxWidth >= 520 ? 2 : 1);
  final double w = (maxWidth - spacing * (cols - 1)) / cols;
  return w > 0 ? w : 0;
}

/// Responsive card displaying copyable MCP client configuration snippets.
class McpClientConfigCard extends StatelessWidget {
  const McpClientConfigCard({
    super.key,
    required this.apiKey,
    this.displayApiKey,
    required this.selectedTabIndex,
    required this.onTabChanged,
    required this.onCopy,
  });

  final String apiKey;
  final String? displayApiKey;
  final int selectedTabIndex;
  final ValueChanged<int> onTabChanged;
  final ValueChanged<String> onCopy;

  String _snippetForIndex(int index, String keyText) => switch (index) {
        0 => buildClaudeCliSnippet(keyText),
        1 => buildClaudeDesktopJson(keyText),
        2 => buildCursorJson(keyText),
        _ => buildAntigravityJson(keyText),
      };

  @override
  Widget build(BuildContext context) {
    final int safeIndex = selectedTabIndex.clamp(0, kMcpClientTabs.length - 1);
    final String copySnippet = _snippetForIndex(safeIndex, apiKey);
    final String visibleSnippet = _snippetForIndex(safeIndex, displayApiKey ?? apiKey);
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(14),
      decoration: StudioTokens.glassBox(radius: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Wrap(
            spacing: 8,
            runSpacing: 8,
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              const Text(
                'MCP Client Setup',
                style: TextStyle(color: StudioTokens.textPrimary, fontSize: 15, fontWeight: FontWeight.w600),
              ),
              TextButton.icon(
                onPressed: () => onCopy(copySnippet),
                icon: const Icon(Icons.copy_rounded, size: 16),
                label: const Text('Copy'),
                style: TextButton.styleFrom(
                  foregroundColor: StudioTokens.accentAmber,
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                ),
              ),
            ],
          ),
          const SizedBox(height: 10),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: List<Widget>.generate(kMcpClientTabs.length, (int i) {
              final bool selected = i == safeIndex;
              return ChoiceChip(
                label: Text(
                  kMcpClientTabs[i],
                  style: TextStyle(
                    color: selected ? StudioTokens.bgCanvas : StudioTokens.textSecondary,
                    fontSize: 12,
                    fontWeight: selected ? FontWeight.w600 : FontWeight.w500,
                  ),
                ),
                selected: selected,
                selectedColor: StudioTokens.accentAmber,
                backgroundColor: StudioTokens.cardElevated,
                side: BorderSide(color: selected ? StudioTokens.accentAmber : StudioTokens.borderGlass),
                onSelected: (_) => onTabChanged(i),
              );
            }),
          ),
          const SizedBox(height: 12),
          Container(
            width: double.infinity,
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: StudioTokens.bgStage,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: StudioTokens.borderGlass),
            ),
            child: SelectableText(
              visibleSnippet,
              style: const TextStyle(color: StudioTokens.textSecondary, fontFamily: 'monospace', fontSize: 12, height: 1.45),
            ),
          ),
        ],
      ),
    );
  }
}

/// Responsive 1/2/3 column grid of the 16 local MCP catalog tools.
class McpToolCatalogGrid extends StatelessWidget {
  const McpToolCatalogGrid({super.key, this.tools = kMcpCatalogTools});
  final List<McpToolSpec> tools;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(
          'MCP Tool Catalog (${tools.length})',
          style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 15, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 10),
        LayoutBuilder(
          builder: (BuildContext context, BoxConstraints c) {
            final double w = _gridItemWidth(c.maxWidth);
            return Wrap(
              spacing: 10,
              runSpacing: 10,
              children: tools.map((McpToolSpec t) => _toolCard(t, w)).toList(),
            );
          },
        ),
      ],
    );
  }

  Widget _toolCard(McpToolSpec tool, double width) => SizedBox(
        width: width,
        child: Container(
          padding: const EdgeInsets.all(12),
          decoration: StudioTokens.glassBox(radius: 14),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(
                tool.name,
                style: const TextStyle(color: StudioTokens.accentCyan, fontFamily: 'monospace', fontSize: 12.5, fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 6),
              Text(tool.description, style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 12, height: 1.35)),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: tool.parameters
                    .map(
                      (String p) => Container(
                        padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2),
                        decoration: BoxDecoration(
                          color: StudioTokens.cardElevated,
                          borderRadius: BorderRadius.circular(6),
                          border: Border.all(color: StudioTokens.borderGlass),
                        ),
                        child: Text(p, style: const TextStyle(color: StudioTokens.textMuted, fontFamily: 'monospace', fontSize: 10.5)),
                      ),
                    )
                    .toList(),
              ),
            ],
          ),
        ),
      );
}

/// Responsive 1/2/3 column grid of automation workflow recipes.
class WorkflowRecipesGrid extends StatelessWidget {
  const WorkflowRecipesGrid({super.key, this.recipes = kWorkflowRecipes});
  final List<WorkflowRecipeSpec> recipes;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(
          'Workflow Recipes (${recipes.length})',
          style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 15, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 10),
        LayoutBuilder(
          builder: (BuildContext context, BoxConstraints c) {
            final double w = _gridItemWidth(c.maxWidth);
            return Wrap(
              spacing: 10,
              runSpacing: 10,
              children: recipes.map((WorkflowRecipeSpec r) {
                final Color accent = Color(r.accentHex);
                return SizedBox(
                  width: w,
                  child: Container(
                    padding: const EdgeInsets.all(12),
                    decoration: StudioTokens.glassBox(radius: 14),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Wrap(
                          spacing: 6,
                          runSpacing: 4,
                          crossAxisAlignment: WrapCrossAlignment.center,
                          children: <Widget>[
                            Container(width: 8, height: 8, decoration: BoxDecoration(color: accent, shape: BoxShape.circle)),
                            Text(r.category, style: TextStyle(color: accent, fontSize: 11, fontWeight: FontWeight.w600)),
                          ],
                        ),
                        const SizedBox(height: 6),
                        Text(r.title, style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 13.5, fontWeight: FontWeight.w600)),
                        const SizedBox(height: 4),
                        Text(r.pipeline, style: const TextStyle(color: StudioTokens.textMuted, fontSize: 11.5, height: 1.35)),
                      ],
                    ),
                  ),
                );
              }).toList(),
            );
          },
        ),
      ],
    );
  }
}
