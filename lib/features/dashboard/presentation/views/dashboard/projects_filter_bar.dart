// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../../app/theme.dart';

/// Professional projects filter, folders and search bar for CapStudio project organization:
/// - Local project count & offline storage status badge
/// - Quick Create action button
/// - Active / Archive tabs with orange bottom indicator
/// - Search projects input with clear action
/// - Sort dropdown (Newest, Name A-Z, Duration)
/// - Folders management bar with '+ New Folder'
class ProjectsFilterBar extends StatelessWidget {
  final String searchQuery;
  final ValueChanged<String> onSearchChanged;
  final bool isArchiveSelected;
  final ValueChanged<bool> onTabChanged;
  final int totalCount;
  final VoidCallback onImport;
  final VoidCallback? onQuickCreate;
  final String sortOption;
  final ValueChanged<String>? onSortChanged;
  final List<String> folders;
  final String selectedFolder;
  final ValueChanged<String>? onFolderSelected;
  final VoidCallback? onNewFolder;
  final ValueChanged<String>? onDeleteFolder;

  const ProjectsFilterBar({
    super.key,
    required this.searchQuery,
    required this.onSearchChanged,
    required this.isArchiveSelected,
    required this.onTabChanged,
    required this.totalCount,
    required this.onImport,
    this.onQuickCreate,
    this.sortOption = 'newest',
    this.onSortChanged,
    this.folders = const ['All Projects'],
    this.selectedFolder = 'All Projects',
    this.onFolderSelected,
    this.onNewFolder,
    this.onDeleteFolder,
  });

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final isMobile = constraints.maxWidth < 600;

        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // 1. Local Project Library Status & Quick Create row
            Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 12,
              runSpacing: 10,
              children: [
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                  decoration: BoxDecoration(
                    color: AppTheme.cardBgElevated,
                    borderRadius: BorderRadius.circular(8),
                    border: Border.all(color: AppTheme.borderGlass),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(Icons.folder_copy_outlined, size: 14, color: AppTheme.accentOrange),
                      const SizedBox(width: 6),
                      Text(
                        '$totalCount ${totalCount == 1 ? 'project' : 'projects'} • Local Unlimited Studio',
                        style: TextStyle(
                          fontSize: 11,
                          fontWeight: FontWeight.w600,
                          color: AppTheme.secondaryText,
                        ),
                      ),
                    ],
                  ),
                ),
                // Action buttons: "+ Quick Create" and "IMPORT"
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    if (onQuickCreate != null)
                      ElevatedButton.icon(
                        onPressed: onQuickCreate,
                        icon: const Icon(Icons.add_rounded, size: 15),
                        label: Text(
                          isMobile ? 'Create' : 'Quick Create',
                          style: const TextStyle(fontSize: 11, fontWeight: FontWeight.bold),
                        ),
                        style: ElevatedButton.styleFrom(
                          backgroundColor: AppTheme.accentOrange,
                          foregroundColor: AppTheme.onAccentText,
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                          elevation: 0,
                        ),
                      ),
                    const SizedBox(width: 8),
                    OutlinedButton.icon(
                      onPressed: onImport,
                      icon: Icon(Icons.file_upload_outlined, size: 14, color: AppTheme.accentOrange),
                      label: Text(
                        isMobile ? 'Import' : 'Import (.capstudio)',
                        style: TextStyle(
                          fontSize: 11,
                          fontWeight: FontWeight.bold,
                          color: AppTheme.accentOrange,
                        ),
                      ),
                      style: OutlinedButton.styleFrom(
                        side: BorderSide(color: AppTheme.accentOrange.withValues(alpha: 0.35)),
                        backgroundColor: AppTheme.accentOrange.withValues(alpha: 0.08),
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 7),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      ),
                    ),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 16),

            // 2. Active / Archive Tabs + Search + Sort row
            Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 12,
              runSpacing: 10,
              children: [
                // Left: Active & Archive Tabs
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    _buildTab(
                      label: 'Active',
                      isSelected: !isArchiveSelected,
                      onTap: () => onTabChanged(false),
                    ),
                    const SizedBox(width: 8),
                    _buildTab(
                      label: 'Archive',
                      isSelected: isArchiveSelected,
                      onTap: () => onTabChanged(true),
                    ),
                  ],
                ),

                // Right: Sort dropdown
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      'Sort:',
                      style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                    ),
                    const SizedBox(width: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                      decoration: BoxDecoration(
                        color: AppTheme.cardBgElevated,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: AppTheme.borderGlass),
                      ),
                      child: DropdownButtonHideUnderline(
                        child: DropdownButton<String>(
                          value: sortOption,
                          isDense: true,
                          icon: Icon(Icons.keyboard_arrow_down_rounded, size: 16, color: AppTheme.secondaryText),
                          style: TextStyle(fontSize: 11, color: AppTheme.primaryText, fontWeight: FontWeight.w600),
                          dropdownColor: AppTheme.cardBgElevated,
                          onChanged: (val) {
                            if (val != null && onSortChanged != null) {
                              onSortChanged!(val);
                            }
                          },
                          items: const [
                            DropdownMenuItem(value: 'newest', child: Text('Last modified (Newest)')),
                            DropdownMenuItem(value: 'az', child: Text('Name (A-Z)')),
                            DropdownMenuItem(value: 'duration', child: Text('Duration (Longest)')),
                          ],
                        ),
                      ),
                    ),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 10),

            // 3. Search field
            SizedBox(
              height: 38,
              child: TextField(
                onChanged: onSearchChanged,
                style: TextStyle(fontSize: 12.5, color: AppTheme.primaryText),
                decoration: InputDecoration(
                  hintText: 'Search projects...',
                  hintStyle: TextStyle(fontSize: 12, color: AppTheme.mutedText),
                  prefixIcon: Icon(Icons.search, size: 16, color: AppTheme.mutedText),
                  suffixIcon: searchQuery.isNotEmpty
                      ? IconButton(
                          icon: Icon(Icons.close, size: 14, color: AppTheme.mutedText),
                          onPressed: () => onSearchChanged(''),
                        )
                      : null,
                  filled: true,
                  fillColor: AppTheme.cardBgElevated.withValues(alpha: 0.5),
                  contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 0),
                  border: OutlineInputBorder(
                    borderRadius: BorderRadius.circular(8),
                    borderSide: BorderSide(color: AppTheme.borderGlass),
                  ),
                  enabledBorder: OutlineInputBorder(
                    borderRadius: BorderRadius.circular(8),
                    borderSide: BorderSide(color: AppTheme.borderGlass),
                  ),
                  focusedBorder: OutlineInputBorder(
                    borderRadius: BorderRadius.circular(8),
                    borderSide: BorderSide(color: AppTheme.accentOrange),
                  ),
                ),
              ),
            ),
            const SizedBox(height: 12),

            // 4. Studio Folders bar
            SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Row(
                children: [
                  Icon(Icons.folder_outlined, size: 15, color: AppTheme.secondaryText),
                  const SizedBox(width: 6),
                  Text(
                    'Folders',
                    style: TextStyle(
                      fontSize: 12,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.primaryText,
                    ),
                  ),
                  const SizedBox(width: 12),
                  for (final folder in folders) ...[
                    _buildFolderChip(
                      label: folder == 'All Projects' ? '$folder ($totalCount)' : folder,
                      isSelected: selectedFolder == folder,
                      onTap: () => onFolderSelected?.call(folder),
                      onDelete: (folder != 'All Projects' && onDeleteFolder != null)
                          ? () => onDeleteFolder!(folder)
                          : null,
                    ),
                    const SizedBox(width: 6),
                  ],
                  if (onNewFolder != null)
                    InkWell(
                      onTap: onNewFolder,
                      borderRadius: BorderRadius.circular(6),
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                        decoration: BoxDecoration(
                          color: AppTheme.cardBgElevated,
                          borderRadius: BorderRadius.circular(6),
                          border: Border.all(color: AppTheme.borderGlass),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(Icons.add, size: 12, color: AppTheme.accentOrange),
                            const SizedBox(width: 4),
                            Text(
                              'New Folder',
                              style: TextStyle(
                                fontSize: 10.5,
                                fontWeight: FontWeight.w600,
                                color: AppTheme.accentOrange,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                ],
              ),
            ),
          ],
        );
      },
    );
  }

  Widget _buildTab({
    required String label,
    required bool isSelected,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
        decoration: BoxDecoration(
          color: isSelected ? AppTheme.accentOrange.withValues(alpha: 0.12) : AppTheme.transparent,
          borderRadius: BorderRadius.circular(6),
          border: isSelected
              ? Border.all(color: AppTheme.accentOrange, width: 1.2)
              : Border.all(color: AppTheme.transparent),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 12,
            fontWeight: isSelected ? FontWeight.w800 : FontWeight.w500,
            color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildFolderChip({
    required String label,
    required bool isSelected,
    required VoidCallback onTap,
    VoidCallback? onDelete,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        decoration: BoxDecoration(
          color: isSelected ? AppTheme.accentOrange.withValues(alpha: 0.15) : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(6),
          border: Border.all(
            color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
          ),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              label,
              style: TextStyle(
                fontSize: 10.5,
                fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
                color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
              ),
            ),
            if (onDelete != null) ...[
              const SizedBox(width: 6),
              InkWell(
                onTap: onDelete,
                borderRadius: BorderRadius.circular(8),
                child: Icon(
                  Icons.close_rounded,
                  size: 12,
                  color: isSelected ? AppTheme.accentOrange : AppTheme.mutedText,
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
