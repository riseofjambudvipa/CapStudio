// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import 'studio_project_store.dart';

/// Sort ordering for the Home Dashboard project list.
enum HomeProjectSort {
  newest('Last modified (Newest)'),
  nameAz('Name (A-Z)');

  const HomeProjectSort(this.label);
  final String label;
}

/// Clean-room v1.0-parity Projects Filter, Search, Sort & Folders bar.
class StudioHomeFilterBar extends StatelessWidget {
  const StudioHomeFilterBar({
    super.key,
    required this.isMicro,
    required this.totalCount,
    required this.store,
    required this.isArchive,
    required this.sortOption,
    required this.searchQuery,
    required this.folders,
    required this.selectedFolder,
    required this.onCreateProject,
    required this.onImportProject,
    required this.onArchiveChanged,
    required this.onSortChanged,
    required this.onSearchChanged,
    required this.onSelectFolder,
    required this.onAddFolder,
  });

  final bool isMicro;
  final int totalCount;
  final StudioProjectStore? store;
  final bool isArchive;
  final HomeProjectSort sortOption;
  final String searchQuery;
  final List<String> folders;
  final String selectedFolder;
  final VoidCallback onCreateProject;
  final VoidCallback onImportProject;
  final ValueChanged<bool> onArchiveChanged;
  final ValueChanged<HomeProjectSort> onSortChanged;
  final ValueChanged<String> onSearchChanged;
  final ValueChanged<String> onSelectFolder;
  final VoidCallback onAddFolder;

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color amber = StudioTokens.accentAmber;
    final Color amberFg = g.isLight ? ensureLightContrast(amber, g.windowSurface) : amber;
    final Color amberInk = highContrastInkFor(amber);

    if (isMicro) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          if (store != null)
            FittedBox(
              fit: BoxFit.scaleDown,
              alignment: AlignmentDirectional.centerStart,
              child: StudioBadgePill(
                key: ValueKey<String>(
                  store!.isNativeActive ? 'home_sqlite_wal_badge' : 'home_in_memory_badge',
                ),
                label: store!.storageBackendLabel,
                accent: store!.isNativeActive ? StudioTokens.accentMint : amber,
              ),
            ),
          const SizedBox(height: 4),
          FittedBox(
            fit: BoxFit.scaleDown,
            alignment: AlignmentDirectional.centerStart,
            child: StudioGlassActionChip(
              key: const ValueKey<String>('home_new_project_btn'),
              icon: Icons.add_rounded,
              label: 'New',
              onTap: onCreateProject,
            ),
          ),
        ],
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(
          spacing: 8,
          runSpacing: 8,
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            Wrap(
              spacing: 8,
              runSpacing: 6,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                  decoration: BoxDecoration(
                    color: StudioTokens.bgWindow,
                    borderRadius: BorderRadius.circular(8),
                    border: Border.all(color: StudioTokens.borderGlass),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: <Widget>[
                      Icon(Icons.folder_copy_outlined, size: 14, color: amber),
                      const SizedBox(width: 6),
                      Flexible(
                        child: Text(
                          '$totalCount projects · Local Unlimited Studio',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: const TextStyle(
                            color: StudioTokens.textPrimary,
                            fontSize: 11.5,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
                if (store != null)
                  StudioBadgePill(
                    key: ValueKey<String>(
                      store!.isNativeActive
                          ? 'home_sqlite_wal_badge'
                          : 'home_in_memory_badge',
                    ),
                    label: store!.storageBackendLabel,
                    accent: store!.isNativeActive ? StudioTokens.accentMint : amber,
                    icon: store!.isNativeActive
                        ? Icons.storage_rounded
                        : Icons.memory_rounded,
                  ),
              ],
            ),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: <Widget>[
                ElevatedButton.icon(
                  key: const ValueKey<String>('home_new_project_btn'),
                  style: ElevatedButton.styleFrom(
                    backgroundColor: amber,
                    foregroundColor: amberInk,
                    padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 9),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    elevation: 0,
                  ),
                  onPressed: onCreateProject,
                  icon: const Icon(Icons.add_rounded, size: 16),
                  label: const Text(
                    'Quick Create',
                    style: TextStyle(fontSize: 12, fontWeight: FontWeight.w800),
                  ),
                ),
                OutlinedButton.icon(
                  key: const ValueKey<String>('home_import_project_btn'),
                  style: OutlinedButton.styleFrom(
                    foregroundColor: amberFg,
                    backgroundColor: amberFg.withValues(alpha: 0.08),
                    side: BorderSide(color: amberFg.withValues(alpha: 0.45)),
                    padding: const EdgeInsets.symmetric(horizontal: 11, vertical: 9),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  ),
                  onPressed: onImportProject,
                  icon: const Icon(Icons.file_upload_outlined, size: 15),
                  label: const Text(
                    'Import (.capstudio)',
                    style: TextStyle(fontSize: 12, fontWeight: FontWeight.w700),
                  ),
                ),
              ],
            ),
          ],
        ),
        const SizedBox(height: 12),
        Wrap(
          spacing: 10,
          runSpacing: 8,
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                _tabPill(
                  key: const ValueKey<String>('home_tab_active'),
                  label: 'Active',
                  selected: !isArchive,
                  onTap: () => onArchiveChanged(false),
                ),
                _tabPill(
                  key: const ValueKey<String>('home_tab_archive'),
                  label: 'Archive',
                  selected: isArchive,
                  onTap: () => onArchiveChanged(true),
                ),
              ],
            ),
            Row(
              mainAxisSize: MainAxisSize.min,
              children: <Widget>[
                const Text(
                  'Sort:',
                  style: TextStyle(color: StudioTokens.textMuted, fontSize: 11.5),
                ),
                const SizedBox(width: 6),
                Flexible(
                  child: PopupMenuButton<HomeProjectSort>(
                    key: const ValueKey<String>('home_sort_dropdown'),
                    onSelected: onSortChanged,
                    itemBuilder: (BuildContext _) => HomeProjectSort.values
                        .map(
                          (HomeProjectSort s) =>
                              PopupMenuItem<HomeProjectSort>(value: s, child: Text(s.label)),
                        )
                        .toList(growable: false),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                      decoration: BoxDecoration(
                        color: StudioTokens.bgWindow,
                        borderRadius: BorderRadius.circular(8),
                        border: Border.all(color: StudioTokens.borderGlass),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: <Widget>[
                          Flexible(
                            child: Text(
                              sortOption.label,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: const TextStyle(
                                color: StudioTokens.textPrimary,
                                fontSize: 11.5,
                                fontWeight: FontWeight.w600,
                              ),
                            ),
                          ),
                          const SizedBox(width: 4),
                          const Icon(
                            Icons.keyboard_arrow_down_rounded,
                            size: 16,
                            color: StudioTokens.textSecondary,
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ],
        ),
        const SizedBox(height: 10),
        SizedBox(
          height: 38,
          child: TextField(
            key: const ValueKey<String>('home_projects_search'),
            onChanged: onSearchChanged,
            style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12.5),
            decoration: InputDecoration(
              isDense: true,
              hintText: 'Search projects...',
              hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 12),
              prefixIcon: const Icon(Icons.search_rounded, size: 16, color: StudioTokens.textMuted),
              filled: true,
              fillColor: StudioTokens.bgWindow,
              contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
              border: OutlineInputBorder(
                borderRadius: BorderRadius.circular(8),
                borderSide: const BorderSide(color: StudioTokens.borderGlass),
              ),
              focusedBorder: OutlineInputBorder(
                borderRadius: BorderRadius.circular(8),
                borderSide: BorderSide(color: amber),
              ),
            ),
          ),
        ),
        const SizedBox(height: 10),
        SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(
            children: <Widget>[
              Icon(Icons.folder_outlined, size: 15, color: g.isLight ? g.textMuted : StudioTokens.textSecondary),
              const SizedBox(width: 6),
              Text(
                'Folders',
                style: TextStyle(
                  color: g.isLight ? g.textMuted : StudioTokens.textSecondary,
                  fontSize: 12,
                  fontWeight: FontWeight.w700,
                ),
              ),
              const SizedBox(width: 8),
              ...folders.map((String f) {
                final bool active = f == selectedFolder;
                final String label = f == 'All Projects' ? 'All Projects ($totalCount)' : f;
                return Padding(
                  padding: const EdgeInsetsDirectional.only(end: 6),
                  child: _tabPill(
                    amberFg: amberFg,
                    mutedFg: g.isLight ? g.textMuted : StudioTokens.textSecondary,
                    key: ValueKey<String>('home_folder_$f'),
                    label: label,
                    selected: active,
                    onTap: () => onSelectFolder(f),
                  ),
                );
              }),
              InkWell(
                key: const ValueKey<String>('home_new_folder_btn'),
                onTap: onAddFolder,
                borderRadius: BorderRadius.circular(6),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
                  decoration: BoxDecoration(
                    color: StudioTokens.bgWindow,
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: StudioTokens.borderGlass),
                  ),
                  child: const Text(
                    '+ New Folder',
                    style: TextStyle(
                      color: StudioTokens.textSecondary,
                      fontSize: 11.5,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _tabPill({
    required Key key,
    required String label,
    required bool selected,
    required VoidCallback onTap,
    Color? amberFg,
    Color? mutedFg,
  }) {
    final Color activeColor = amberFg ?? StudioTokens.accentAmber;
    final Color inactiveColor = mutedFg ?? StudioTokens.textSecondary;
    return Semantics(
      button: true,
      selected: selected,
      label: label,
      child: InkWell(
        key: key,
        onTap: onTap,
        borderRadius: BorderRadius.circular(6),
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 5),
          decoration: BoxDecoration(
            color: selected ? activeColor.withValues(alpha: 0.14) : Colors.transparent,
            borderRadius: BorderRadius.circular(6),
            border: Border.all(
              color: selected ? activeColor : StudioTokens.borderGlass,
              width: selected ? 1.2 : 0.8,
            ),
          ),
          child: Text(
            label,
            style: TextStyle(
              color: selected ? activeColor : inactiveColor,
              fontSize: 11.5,
              fontWeight: selected ? FontWeight.w800 : FontWeight.w600,
            ),
          ),
        ),
      ),
    );
  }
}
