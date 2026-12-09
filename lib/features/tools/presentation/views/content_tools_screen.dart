// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../../../../app/theme.dart';
import '../../../../core/audio/audio_service.dart';
import '../../domain/content_tools_catalog.dart';
import '../widgets/tool_runner_dialog.dart';

/// Full screen catalog of all 16 CapStudio creator content tools.
class ContentToolsScreen extends StatefulWidget {
  const ContentToolsScreen({super.key});

  @override
  State<ContentToolsScreen> createState() => _ContentToolsScreenState();
}

class _ContentToolsScreenState extends State<ContentToolsScreen> {
  ContentToolCategory? _selectedCategory;
  String _searchQuery = '';
  late final TextEditingController _searchController;

  @override
  void initState() {
    super.initState();
    _searchController = TextEditingController();
  }

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  List<ContentToolItem> get _filteredTools {
    return ContentToolsCatalog.allTools.where((t) {
      if (_selectedCategory != null && t.category != _selectedCategory) {
        return false;
      }
      if (_searchQuery.isNotEmpty) {
        final q = _searchQuery.toLowerCase();
        final matchTitle = t.title.toLowerCase().contains(q);
        final matchDesc = t.description.toLowerCase().contains(q);
        if (!matchTitle && !matchDesc) return false;
      }
      return true;
    }).toList();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppTheme.background,
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            _buildTopAppBar(context),
            _buildCategoryTabs(),
            Expanded(
              child: _buildToolsGrid(),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildTopAppBar(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 14),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        border: Border(bottom: BorderSide(color: AppTheme.borderGlass)),
      ),
      child: Row(
        children: [
          IconButton(
            icon: Icon(Icons.arrow_back_rounded, size: 20, color: AppTheme.primaryText),
            tooltip: 'Back to Studio',
            onPressed: () {
              if (GoRouter.of(context).canPop()) {
                GoRouter.of(context).pop();
              } else {
                GoRouter.of(context).go('/');
              }
            },
          ),
          const SizedBox(width: 8),
          Container(
            padding: const EdgeInsets.all(6),
            decoration: BoxDecoration(
              color: AppTheme.accentOrange.withValues(alpha: 0.15),
              borderRadius: BorderRadius.circular(8),
            ),
            child: Icon(Icons.auto_awesome_rounded, size: 18, color: AppTheme.accentOrange),
          ),
          const SizedBox(width: 10),
          Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                'Professional Content Tools',
                style: TextStyle(
                  fontSize: 16,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
              Text(
                '16 AI-powered tools to transform, edit, and enhance your viral media',
                style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
              ),
            ],
          ),
          const Spacer(),
          SizedBox(
            width: 240,
            height: 36,
            child: TextField(
              controller: _searchController,
              onChanged: (val) => setState(() => _searchQuery = val.trim()),
              style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
              decoration: InputDecoration(
                hintText: 'Search 16 tools...',
                hintStyle: TextStyle(fontSize: 11.5, color: AppTheme.mutedText),
                prefixIcon: Icon(Icons.search_rounded, size: 16, color: AppTheme.mutedText),
                suffixIcon: _searchQuery.isNotEmpty
                    ? IconButton(
                        icon: Icon(Icons.clear, size: 14, color: AppTheme.mutedText),
                        onPressed: () {
                          _searchController.clear();
                          setState(() => _searchQuery = '');
                        },
                      )
                    : null,
                contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                border: AppTheme.defaultBorder(),
                focusedBorder: AppTheme.focusedBorder(),
                filled: true,
                fillColor: AppTheme.cardBg,
                isDense: true,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildCategoryTabs() {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 10),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: [
            _buildFilterChip('All Tools (16)', null),
            const SizedBox(width: 8),
            _buildFilterChip('YouTube (6)', ContentToolCategory.youtube, icon: Icons.video_library_rounded),
            const SizedBox(width: 8),
            _buildFilterChip('Instagram (5)', ContentToolCategory.instagram, icon: Icons.camera_alt_outlined),
            const SizedBox(width: 8),
            _buildFilterChip('TikTok (4)', ContentToolCategory.tiktok, icon: Icons.music_video_rounded),
            const SizedBox(width: 8),
            _buildFilterChip('General (1)', ContentToolCategory.general, icon: Icons.record_voice_over_rounded),
          ],
        ),
      ),
    );
  }

  Widget _buildFilterChip(String label, ContentToolCategory? category, {IconData? icon}) {
    final isSelected = _selectedCategory == category;

    return InkWell(
      onTap: () {
        AudioService.instance.playSfx('click', 0.3);
        setState(() => _selectedCategory = category);
      },
      borderRadius: BorderRadius.circular(20),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
        decoration: BoxDecoration(
          color: isSelected
              ? AppTheme.accentOrange.withValues(alpha: 0.2)
              : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(20),
          border: Border.all(
            color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
          ),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (icon != null) ...[
              Icon(
                icon,
                size: 13,
                color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
              ),
              const SizedBox(width: 6),
            ],
            Text(
              label,
              style: TextStyle(
                fontSize: 11.5,
                fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
                color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildToolsGrid() {
    final tools = _filteredTools;

    if (tools.isEmpty) {
      return Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(Icons.search_off_rounded, size: 48, color: AppTheme.mutedText),
            const SizedBox(height: 12),
            Text(
              'No content tools found matching "$_searchQuery"',
              style: TextStyle(color: AppTheme.secondaryText, fontSize: 13),
            ),
          ],
        ),
      );
    }

    return LayoutBuilder(
      builder: (context, constraints) {
        int crossAxisCount = 3;
        if (constraints.maxWidth < 650) {
          crossAxisCount = 1;
        } else if (constraints.maxWidth < 1050) {
          crossAxisCount = 2;
        }

        return GridView.builder(
          padding: const EdgeInsets.all(20),
          gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: crossAxisCount,
            childAspectRatio: 1.35,
            crossAxisSpacing: 16,
            mainAxisSpacing: 16,
          ),
          itemCount: tools.length,
          itemBuilder: (context, index) {
            return _buildToolCard(tools[index]);
          },
        );
      },
    );
  }

  Widget _buildToolCard(ContentToolItem tool) {
    return InkWell(
      onTap: () => ToolRunnerDialog.show(context, tool),
      borderRadius: BorderRadius.circular(12),
      child: Container(
        padding: const EdgeInsets.all(16),
        decoration: BoxDecoration(
          color: AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(12),
          border: Border.all(color: AppTheme.borderGlass),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Header Row: Icon + Badge
            Row(
              children: [
                Container(
                  width: 36,
                  height: 36,
                  decoration: BoxDecoration(
                    color: tool.accentColor.withValues(alpha: 0.15),
                    borderRadius: BorderRadius.circular(8),
                  ),
                  child: Center(
                    child: Icon(tool.icon, size: 18, color: tool.accentColor),
                  ),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    tool.title,
                    style: TextStyle(
                      fontSize: 14,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.primaryText,
                    ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Text(
              tool.description,
              style: TextStyle(fontSize: 11, color: AppTheme.secondaryText, height: 1.3),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
            ),
            const SizedBox(height: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: tool.bulletPoints.map((bp) {
                  return Padding(
                    padding: const EdgeInsets.only(bottom: 3),
                    child: Row(
                      children: [
                        Icon(Icons.check, size: 12, color: tool.accentColor),
                        const SizedBox(width: 6),
                        Expanded(
                          child: Text(
                            bp,
                            style: TextStyle(fontSize: 10.5, color: AppTheme.primaryText),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                      ],
                    ),
                  );
                }).toList(),
              ),
            ),
            const SizedBox(height: 8),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                Text(
                  'Try Now',
                  style: TextStyle(
                    fontSize: 11.5,
                    fontWeight: FontWeight.bold,
                    color: tool.accentColor,
                  ),
                ),
                const SizedBox(width: 4),
                Icon(Icons.arrow_forward_rounded, size: 13, color: tool.accentColor),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
