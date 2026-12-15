// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'editor_panels_controller.dart';

/// Shared compact button styling for zero-overflow micro layouts.
ButtonStyle compactPanelButtonStyle(bool isMicro) {
  return ButtonStyle(
    visualDensity: VisualDensity.compact,
    padding: WidgetStatePropertyAll<EdgeInsets>(
      EdgeInsets.symmetric(horizontal: isMicro ? 6 : 10, vertical: 4),
    ),
    minimumSize: const WidgetStatePropertyAll<Size>(Size(0, 28)),
  );
}

/// Card showing multi-track B-Roll clip placements with move and delete controls.
class BRollTimelineCard extends StatelessWidget {
  /// Creates a [BRollTimelineCard].
  const BRollTimelineCard({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final EditorPanelsController controller;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;
    final TextTheme text = Theme.of(context).textTheme;
    final List<BRollClip> clips = controller.bRollClips;

    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              'Multi-Track B-Roll (${clips.length})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: isMicro ? text.labelLarge : text.titleMedium,
            ),
            if (controller.lastValidationError != null) ...<Widget>[
              const SizedBox(height: 6),
              Container(
                key: const Key('editor_panels_validation_banner'),
                padding: const EdgeInsets.all(6),
                decoration: BoxDecoration(
                  color: colors.errorContainer,
                  borderRadius: BorderRadius.circular(6),
                ),
                child: Text(
                  controller.lastValidationError!,
                  style: text.bodySmall?.copyWith(color: colors.onErrorContainer),
                ),
              ),
            ],
            const SizedBox(height: 8),
            if (clips.isEmpty)
              Text(
                'No B-Roll clips placed. Pick media from Stock Media.',
                style: text.bodySmall,
              )
            else
              for (final BRollClip clip in clips)
                Container(
                  key: Key('broll_clip_tile_${clip.id}'),
                  margin: const EdgeInsets.only(bottom: 6),
                  padding: EdgeInsets.all(isMicro ? 6 : 10),
                  decoration: BoxDecoration(
                    color: colors.surfaceContainerHighest,
                    borderRadius: BorderRadius.circular(8),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      Text(
                        clip.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: text.labelLarge,
                      ),
                      const SizedBox(height: 2),
                      Text(
                        'T${clip.trackIndex + 1} · ${clip.startMs}–${clip.endMs} ms'
                        '${clip.isPictureInPicture ? ' · PiP' : ''}',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: text.bodySmall,
                      ),
                      const SizedBox(height: 6),
                      Wrap(
                        spacing: 4,
                        runSpacing: 4,
                        children: <Widget>[
                          OutlinedButton(
                            key: Key('broll_nudge_${clip.id}'),
                            style: compactPanelButtonStyle(isMicro),
                            onPressed: () => controller.moveBRollClip(
                              clip.id,
                              newTrackIndex: clip.trackIndex,
                              newStartMs: clip.startMs + 500,
                            ),
                            child: Text(isMicro ? '+.5s' : '+500ms'),
                          ),
                          OutlinedButton(
                            key: Key('broll_track_${clip.id}'),
                            style: compactPanelButtonStyle(isMicro),
                            onPressed: () => controller.moveBRollClip(
                              clip.id,
                              newTrackIndex:
                                  (clip.trackIndex + 1) % EditorPanelsController.maxTracks,
                              newStartMs: clip.startMs,
                            ),
                            child: Text(isMicro ? 'Trk' : 'Next Track'),
                          ),
                          TextButton(
                            key: Key('broll_remove_${clip.id}'),
                            style: compactPanelButtonStyle(isMicro),
                            onPressed: () => controller.removeBRollClip(clip.id),
                            child: const Text('Remove'),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
          ],
        ),
      ),
    );
  }
}

/// Filterable offline/stock media picker card with full-bleed and PiP placement.
class StockMediaPickerCard extends StatelessWidget {
  /// Creates a [StockMediaPickerCard].
  const StockMediaPickerCard({
    super.key,
    required this.controller,
    required this.searchController,
    required this.isMicro,
  });

  final EditorPanelsController controller;
  final TextEditingController searchController;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;
    final TextTheme text = Theme.of(context).textTheme;
    final List<StockMediaAsset> assets = controller.filteredStockAssets;

    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              'Stock Media (${assets.length})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: isMicro ? text.labelLarge : text.titleMedium,
            ),
            const SizedBox(height: 6),
            TextField(
              key: const Key('stock_search_field'),
              controller: searchController,
              onChanged: controller.setStockSearchQuery,
              decoration: InputDecoration(
                isDense: true,
                border: const OutlineInputBorder(),
                hintText: isMicro ? 'Search...' : 'Search offline & stock B-Roll...',
                contentPadding: EdgeInsets.symmetric(
                  horizontal: isMicro ? 6 : 10,
                  vertical: isMicro ? 6 : 10,
                ),
              ),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final String cat in controller.stockCategories)
                  ChoiceChip(
                    key: Key('stock_cat_$cat'),
                    label: Text(cat),
                    selected: controller.stockCategoryFilter == cat,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) => controller.setStockCategory(cat),
                  ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                ChoiceChip(
                  key: const Key('stock_kind_all'),
                  label: const Text('All'),
                  selected: controller.stockKindFilter == null,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => controller.setStockKind(null),
                ),
                for (final StockMediaKind kind in StockMediaKind.values)
                  ChoiceChip(
                    key: Key('stock_kind_${kind.name}'),
                    label: Text(kind.label),
                    selected: controller.stockKindFilter == kind,
                    visualDensity: VisualDensity.compact,
                    onSelected: (_) => controller.setStockKind(kind),
                  ),
              ],
            ),
            const SizedBox(height: 8),
            if (assets.isEmpty)
              Text('No matching stock assets.', style: text.bodySmall)
            else
              for (final StockMediaAsset asset in assets)
                Container(
                  key: Key('stock_asset_${asset.id}'),
                  margin: const EdgeInsets.only(bottom: 6),
                  padding: EdgeInsets.all(isMicro ? 6 : 10),
                  decoration: BoxDecoration(
                    color: colors.surfaceContainerLow,
                    borderRadius: BorderRadius.circular(8),
                    border: Border.all(color: colors.outlineVariant),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      Text(
                        asset.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: text.labelLarge,
                      ),
                      Text(
                        '${asset.kind.label} · ${asset.category} · '
                        '${(asset.durationMs / 1000).toStringAsFixed(1)}s',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: text.bodySmall,
                      ),
                      const SizedBox(height: 6),
                      Wrap(
                        spacing: 4,
                        runSpacing: 4,
                        children: <Widget>[
                          FilledButton.tonal(
                            key: Key('stock_add_${asset.id}'),
                            style: compactPanelButtonStyle(isMicro),
                            onPressed: () => controller.placeStockAsset(asset),
                            child: Text(isMicro ? '+Add' : 'Add Track 1'),
                          ),
                          OutlinedButton(
                            key: Key('stock_pip_${asset.id}'),
                            style: compactPanelButtonStyle(isMicro),
                            onPressed: () => controller.placeStockAsset(
                              asset,
                              trackIndex: 1,
                              isPictureInPicture: true,
                            ),
                            child: const Text('PiP'),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
          ],
        ),
      ),
    );
  }
}
