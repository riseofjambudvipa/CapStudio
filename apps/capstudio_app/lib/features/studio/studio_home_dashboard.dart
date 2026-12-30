// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — v1.0-Parity Obsidian Amber Creator Home Dashboard
// Module:      apps/capstudio_app/lib/features/studio/studio_home_dashboard.dart
// Purpose:     Emoji packs banner, 5-card CREATE NEW PROJECT row, quick action
//              pills (all 7 StudioHomeAction destinations), Active/Archive,
//              Sort, Search, Folders, and SQLite WAL persisted project cards.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import '../onboarding/studio_onboarding_wizard.dart';
import 'studio_home_action_pills.dart';
import 'studio_home_filter_bar.dart';
import 'studio_project_store.dart';

part 'studio_home_cards.dart';

/// Quick-launch studio action destinations from the Creator Home.
enum StudioHomeAction { openEditor, openWords, openBRollFx, openAiTools, openStoryStudio, openExport, openPacks }

/// Obsidian Amber Creator Home Dashboard with v1.0 5-card layout & filters.
class StudioHomeDashboard extends StatefulWidget {
  const StudioHomeDashboard({
    super.key,
    required this.onAction,
    this.projectStore,
    this.onOpenProject,
    this.onOpenApiMcp,
    this.onOpen16Tools,
    this.onOpenEmojiPackManager,
    this.onDemoMode,
    this.onOpenBrandKits,
    this.onOpenAiThumbnails,
  });

  final ValueChanged<StudioHomeAction> onAction;
  final StudioProjectStore? projectStore;
  final ValueChanged<StudioProjectSummary>? onOpenProject;
  final VoidCallback? onOpenApiMcp;
  final VoidCallback? onOpen16Tools;
  final VoidCallback? onOpenEmojiPackManager;
  final VoidCallback? onDemoMode;
  final VoidCallback? onOpenBrandKits;
  final VoidCallback? onOpenAiThumbnails;

  @override
  State<StudioHomeDashboard> createState() => _StudioHomeDashboardState();
}

class _StudioHomeDashboardState extends State<StudioHomeDashboard> {
  bool _packsBannerDismissed = false;
  bool _isArchive = false;
  HomeProjectSort _sortOption = HomeProjectSort.newest;
  String _searchQuery = '';
  final List<String> _folders = <String>['All Projects'];
  String _selectedFolder = 'All Projects';

  @override
  Widget build(BuildContext context) {
    final StudioProjectStore? store = widget.projectStore;
    if (store == null) return _buildLayout(context, null);
    return AnimatedBuilder(animation: store, builder: (BuildContext ctx, Widget? _) => _buildLayout(ctx, store));
  }

  Widget _buildLayout(BuildContext context, StudioProjectStore? store) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 260;
        final double usableW = constraints.maxWidth.clamp(100, 1220);
        final int totalProjects = store?.projects.length ?? 3;
        return SingleChildScrollView(
          padding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 24, vertical: isMicro ? 8 : 16),
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 1220),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  if (!_packsBannerDismissed && !isMicro) ...<Widget>[
                    _buildEmojiPacksBanner(
                      onManage: widget.onOpenEmojiPackManager ?? () => widget.onAction(StudioHomeAction.openPacks),
                      onDismiss: () => setState(() => _packsBannerDismissed = true),
                    ),
                    const SizedBox(height: 14),
                  ],
                  _buildCreateNewProjectHeader(
                    isMicro: isMicro,
                    onAction: widget.onAction,
                    onOpenOnboarding: () => _showOnboardingDialog(context),
                    onOpenApiMcp: widget.onOpenApiMcp,
                    onOpen16Tools: widget.onOpen16Tools,
                    onDemoMode: widget.onDemoMode,
                    onOpenBrandKits: widget.onOpenBrandKits,
                    onOpenAiThumbnails: widget.onOpenAiThumbnails,
                  ),
                  SizedBox(height: isMicro ? 6 : 12),
                  _buildFiveCreationCards(isMicro: isMicro, maxWidth: usableW, onAction: widget.onAction),
                  SizedBox(height: isMicro ? 10 : 18),
                  StudioHomeFilterBar(
                    isMicro: isMicro,
                    totalCount: totalProjects,
                    store: store,
                    isArchive: _isArchive,
                    sortOption: _sortOption,
                    searchQuery: _searchQuery,
                    folders: _folders,
                    selectedFolder: _selectedFolder,
                    onCreateProject: () => store != null ? _createProject(store) : widget.onAction(StudioHomeAction.openEditor),
                    onImportProject: () => widget.onAction(StudioHomeAction.openEditor),
                    onArchiveChanged: (bool arch) => setState(() => _isArchive = arch),
                    onSortChanged: (HomeProjectSort s) => setState(() => _sortOption = s),
                    onSearchChanged: (String q) => setState(() => _searchQuery = q),
                    onSelectFolder: (String f) => setState(() => _selectedFolder = f),
                    onAddFolder: () => _promptNewFolder(context),
                  ),
                  SizedBox(height: isMicro ? 8 : 14),
                  _buildProjectCards(
                    isMicro: isMicro,
                    maxWidth: usableW,
                    store: store,
                    searchQuery: _searchQuery,
                    sortOption: _sortOption,
                    isArchive: _isArchive,
                    selectedFolder: _selectedFolder,
                    onResetFolder: () => setState(() => _selectedFolder = 'All Projects'),
                    onAction: widget.onAction,
                    onOpenProject: widget.onOpenProject,
                  ),
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  void _createProject(StudioProjectStore store) {
    final int nextIndex = store.projects.length + 1;
    store.saveProject(
      name: 'Studio Project #$nextIndex',
      timelinePayload: <String, Object?>{
        'aspect_ratio': '9:16',
        'fps': <String, int>{'num': 30000, 'den': 1001},
        'tracks': 2,
      },
    );
  }

  Future<void> _promptNewFolder(BuildContext context) async {
    final TextEditingController ctrl = TextEditingController();
    final String? name;
    try {
      name = await showDialog<String>(
        context: context,
        builder: (BuildContext ctx) => AlertDialog(
          backgroundColor: StudioTokens.bgWindow,
          title: const Text('New Project Folder', style: TextStyle(color: StudioTokens.textPrimary, fontSize: 15)),
          content: TextField(
            controller: ctrl,
            autofocus: true,
            style: const TextStyle(color: StudioTokens.textPrimary),
            decoration: const InputDecoration(hintText: 'e.g. YouTube Shorts'),
          ),
          actions: <Widget>[
            TextButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('Cancel')),
            ElevatedButton(onPressed: () => Navigator.of(ctx).pop(ctrl.text.trim()), child: const Text('Create')),
          ],
        ),
      );
    } finally {
      ctrl.dispose();
    }
    if (!mounted) return;
    final String? folderName = name;
    if (folderName != null &&
        folderName.isNotEmpty &&
        !_folders.contains(folderName)) {
      setState(() {
        _folders.add(folderName);
        _selectedFolder = folderName;
      });
    }
  }

  Future<void> _showOnboardingDialog(BuildContext context) async {
    await showDialog<void>(
      context: context,
      builder: (BuildContext ctx) => Dialog(
        backgroundColor: Colors.transparent,
        insetPadding: const EdgeInsets.all(12),
        child: StudioOnboardingWizard(onComplete: () => Navigator.of(ctx).pop()),
      ),
    );
  }
}
