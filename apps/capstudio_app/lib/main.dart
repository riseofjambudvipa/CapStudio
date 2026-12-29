// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — 6-Platform Thin Flutter Shell (Apple / macOS Liquid Glass)
// Module:      apps/capstudio_app/lib/main.dart
// Purpose:     Bootstraps CapStudio with 50 MiB ImageCache cap, clamped OS
//              text scaling, dynamic 6-palette StudioGlassTheme extension,
//              SQLite WAL StudioProjectStore & StudioSettingsController wiring,
//              Creator Home, and the unified 7-tab Pro NLE workspace.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded OS paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import 'core/ffi/capstudio_engine_service.dart';
import 'core/theme/studio_glass_theme.dart';
import 'core/theme/studio_palettes.dart';
import 'features/content_tools/api_integrations/api_integrations_screen.dart';
import 'features/diagnostics/bug_report_dialog.dart';
import 'features/settings/settings_controller.dart';
import 'features/settings/settings_screen.dart';
import 'features/studio/pro_ai_workspace_hub.dart';
import 'features/studio/pro_studio_shell.dart';
import 'features/studio/studio_home_dashboard.dart';
import 'features/studio/studio_project_store.dart';
import 'features/studio/studio_top_bar.dart';
import 'features/studio/studio_top_bar_nav.dart';
import 'features/studio_manager/emoji_pack_manager_dialog.dart';
import 'features/studio_manager/studio_manager_controller.dart';

/// Maximum decoded image cache size (50 MiB) for 2-3 GB RAM budget Android.
const int kMaxImageCacheBytes = 50 << 20;

/// Maximum decoded image count for filmstrip thumbnail survival.
const int kMaxImageCacheEntries = 200;

/// Locks Flutter's [ImageCache] to budget-RAM limits (50 MiB / 200 entries).
void configureBudgetImageCache([ImageCache? cache]) {
  final ImageCache target = cache ?? PaintingBinding.instance.imageCache;
  target
    ..maximumSizeBytes = kMaxImageCacheBytes
    ..maximumSize = kMaxImageCacheEntries;
}

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  configureBudgetImageCache();
  runApp(const CapStudioApp());
}

/// Root 6-platform CapStudio Flutter application with live palette, glass
/// accessibility state, and SQLite WAL project + settings persistence.
class CapStudioApp extends StatefulWidget {
  /// Creates the root CapStudio application widget.
  const CapStudioApp({
    super.key,
    this.initialPaletteId = StudioPaletteId.obsidianPro,
    this.initialReduceTransparency = false,
    this.projectStore,
    this.settingsController,
    this.engineService,
  });

  final StudioPaletteId initialPaletteId;
  final bool initialReduceTransparency;
  final StudioProjectStore? projectStore;
  final StudioSettingsController? settingsController;
  final CapStudioEngineService? engineService;

  @override
  State<CapStudioApp> createState() => _CapStudioAppState();
}

class _CapStudioAppState extends State<CapStudioApp> {
  late final StudioSettingsController _settingsController;
  late final bool _ownsSettingsController;
  late StudioPaletteId _activePaletteId;
  late bool _reduceTransparency;

  @override
  void initState() {
    super.initState();
    _ownsSettingsController = widget.settingsController == null;
    _settingsController =
        widget.settingsController ??
        StudioSettingsController(
          paletteId: widget.initialPaletteId,
          reduceTransparency: widget.initialReduceTransparency,
        );
    _activePaletteId = _settingsController.paletteId;
    _reduceTransparency = _settingsController.reduceTransparency;
    _settingsController.addListener(_handleSettingsChanged);
  }

  @override
  void dispose() {
    _settingsController.removeListener(_handleSettingsChanged);
    if (_ownsSettingsController) {
      _settingsController.dispose();
    }
    super.dispose();
  }

  void _handleSettingsChanged() {
    final StudioPaletteId nextPalette = _settingsController.paletteId;
    final bool nextReduce = _settingsController.reduceTransparency;
    if (nextPalette == _activePaletteId && nextReduce == _reduceTransparency) {
      return;
    }
    setState(() {
      _activePaletteId = nextPalette;
      _reduceTransparency = nextReduce;
    });
  }

  void _handlePaletteChanged(StudioPaletteId paletteId) {
    _settingsController.setPaletteId(paletteId);
    if (paletteId != _activePaletteId) {
      setState(() => _activePaletteId = paletteId);
    }
  }

  void _handleReduceTransparencyChanged(bool value) {
    _settingsController.setReduceTransparency(value);
    if (value != _reduceTransparency) {
      setState(() => _reduceTransparency = value);
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette palette = StudioPalettes.byId(_activePaletteId);
    final ThemeData theme = buildStudioThemeData(
      palette,
      reduceTransparency: _reduceTransparency,
    );

    return MaterialApp(
      title: 'CapStudio',
      debugShowCheckedModeBanner: false,
      theme: theme,
      builder: (BuildContext context, Widget? child) {
        return MediaQuery.withClampedTextScaling(
          minScaleFactor: 0.85,
          maxScaleFactor: 1.35,
          child: child ?? const SizedBox.shrink(),
        );
      },
      home: CapStudioHomeShell(
        activePaletteId: _activePaletteId,
        onPaletteChanged: _handlePaletteChanged,
        reduceTransparency: _reduceTransparency,
        onReduceTransparencyChanged: _handleReduceTransparencyChanged,
        projectStore: widget.projectStore,
        settingsController: _settingsController,
        engineService: widget.engineService,
      ),
    );
  }
}

/// Top-level macOS Liquid Glass Studio Shell switching between Home & Editor.
class CapStudioHomeShell extends StatefulWidget {
  /// Creates the top-level Studio Shell.
  const CapStudioHomeShell({
    super.key,
    this.activePaletteId = StudioPaletteId.obsidianPro,
    this.onPaletteChanged,
    this.reduceTransparency = false,
    this.onReduceTransparencyChanged,
    this.projectStore,
    this.settingsController,
    this.engineService,
  });

  final StudioPaletteId activePaletteId;
  final ValueChanged<StudioPaletteId>? onPaletteChanged;
  final bool reduceTransparency;
  final ValueChanged<bool>? onReduceTransparencyChanged;
  final StudioProjectStore? projectStore;
  final StudioSettingsController? settingsController;
  final CapStudioEngineService? engineService;

  @override
  State<CapStudioHomeShell> createState() => _CapStudioHomeShellState();
}

class _CapStudioHomeShellState extends State<CapStudioHomeShell> {
  late final StudioProjectStore _projectStore;
  late final bool _ownsProjectStore;
  late final StudioSettingsController _settingsController;
  late final bool _ownsSettingsController;
  bool _inEditor = false;
  StudioHomeNavTab _homeTab = StudioHomeNavTab.projects;
  ProInspectorTab _inspectorTab = ProInspectorTab.styles;
  late final StudioManagerController _packManagerController;
  ProAiHubTab _initialAiTab = ProAiHubTab.contentTools;
  String _projectTitle = 'Launch_Reel_9x16.capstudio';
  StudioProjectRecord? _activeProjectRecord;
  bool _hasUnsavedChanges = true;

  @override
  void initState() {
    super.initState();
    _ownsProjectStore = widget.projectStore == null;
    _projectStore = widget.projectStore ?? StudioProjectStore();
    _ownsSettingsController = widget.settingsController == null;
    _settingsController =
        widget.settingsController ??
        StudioSettingsController(
          paletteId: widget.activePaletteId,
          reduceTransparency: widget.reduceTransparency,
        );
    _packManagerController = StudioManagerController();
  }

  @override
  void dispose() {
    _packManagerController.dispose();
    if (_ownsProjectStore) {
      _projectStore.dispose();
    }
    if (_ownsSettingsController) {
      _settingsController.dispose();
    }
    super.dispose();
  }

  void _handleHomeAction(StudioHomeAction action) {
    setState(() {
      _inEditor = true;
      switch (action) {
        case StudioHomeAction.openEditor:
          _inspectorTab = ProInspectorTab.styles;
        case StudioHomeAction.openWords:
          _inspectorTab = ProInspectorTab.words;
        case StudioHomeAction.openBRollFx:
          _inspectorTab = ProInspectorTab.broll;
        case StudioHomeAction.openAiTools:
          _inspectorTab = ProInspectorTab.aiTools;
          _initialAiTab = ProAiHubTab.contentTools;
        case StudioHomeAction.openStoryStudio:
          _inspectorTab = ProInspectorTab.aiTools;
          _initialAiTab = ProAiHubTab.storyStudio;
        case StudioHomeAction.openExport:
          _inspectorTab = ProInspectorTab.export;
        case StudioHomeAction.openPacks:
          _inspectorTab = ProInspectorTab.packs;
      }
    });
  }

  void _handleOpenProject(StudioProjectSummary summary) {
    StudioProjectRecord? record;
    try {
      record = _projectStore.loadProjectById(summary.id);
    } catch (_) {
      record = null;
    }
    record ??= StudioProjectRecord(
      id: summary.id,
      name: summary.name,
      timelinePayload: const <String, Object?>{},
      updatedAtEpochMs: summary.updatedAtEpochMs,
    );
    setState(() {
      _activeProjectRecord = record;
      _projectTitle = record!.name;
      _hasUnsavedChanges = false;
      _inspectorTab = ProInspectorTab.styles;
      _inEditor = true;
    });
  }

  void _handleProjectTitleChanged(String title) {
    final String trimmed = title.trim();
    StudioProjectRecord? updatedRecord = _activeProjectRecord;
    if (updatedRecord != null && trimmed.isNotEmpty) {
      try {
        updatedRecord = _projectStore.saveProject(
          id: updatedRecord.id,
          name: trimmed,
          timelinePayload: updatedRecord.timelinePayload,
        );
      } catch (_) {
        // Keep in-memory title if storage rejects an invalid name.
      }
    }
    setState(() {
      _projectTitle = title;
      _activeProjectRecord = updatedRecord;
      _hasUnsavedChanges = true;
    });
  }

  void _openSettings() {
    Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (BuildContext _) =>
            StudioSettingsScreen(controller: _settingsController, onManageEmojiPacks: _openEmojiPackManager),
      ),
    );
  }

  void _openEmojiPackManager() {
    showEmojiPackManagerDialog(context, controller: _packManagerController);
  }

  void _openDiagnostics() {
    Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (BuildContext _) => const BugReportPreviewDialog(),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    return PopScope(
      canPop: !_inEditor,
      onPopInvokedWithResult: (bool didPop, Object? _) {
        if (!didPop && _inEditor) {
          setState(() => _inEditor = false);
        }
      },
      child: Scaffold(
        backgroundColor: glass.canvasBackground,
        body: SafeArea(
          child: Column(
            children: <Widget>[
              StudioTopBar(
                inEditor: _inEditor,
                activeHomeTab: _homeTab,
                onHomeTabSelected: (StudioHomeNavTab tab) => setState(() {
                  _inEditor = false;
                  _homeTab = tab;
                }),
                onModeChanged: (bool editor) =>
                    setState(() => _inEditor = editor),
                projectTitle: _projectTitle,
                hasUnsavedChanges: _hasUnsavedChanges,
                onProjectTitleChanged: _handleProjectTitleChanged,
                activePaletteId: widget.activePaletteId,
                onPaletteChanged: (StudioPaletteId id) {
                  widget.onPaletteChanged?.call(id);
                },
                reduceTransparency: widget.reduceTransparency,
                onReduceTransparencyChanged: (bool value) {
                  widget.onReduceTransparencyChanged?.call(value);
                },
                onOpenSettings: _openSettings,
                onOpenDiagnostics: _openDiagnostics,
                onSave: () => setState(() => _hasUnsavedChanges = false),
                onExport: () {
                  setState(() {
                    _inEditor = true;
                    _inspectorTab = ProInspectorTab.export;
                  });
                },
              ),
              Expanded(
                child: _inEditor
                    ? ProStudioWorkspace(
                        initialTab: _inspectorTab,
                        initialAiTab: _initialAiTab,
                        projectTitle: _projectTitle,
                        activeProject: _activeProjectRecord,
                        engineService: widget.engineService,
                        settingsController: _settingsController,
                        onTabChanged: (ProInspectorTab t) {
                          setState(() => _inspectorTab = t);
                        },
                      )
                    : switch (_homeTab) {
                        StudioHomeNavTab.projects => StudioHomeDashboard(
                          onAction: _handleHomeAction,
                          projectStore: _projectStore,
                          onOpenProject: _handleOpenProject,
                          onOpenApiMcp: () => setState(() => _homeTab = StudioHomeNavTab.integrations),
                          onOpen16Tools: () => setState(() => _homeTab = StudioHomeNavTab.tools),
                          onOpenEmojiPackManager: _openEmojiPackManager,
                          onDemoMode: () => setState(() {
                            _activeProjectRecord = null;
                            _projectTitle = 'CapStudio_Demo_Reel_9x16.capstudio';
                            _inspectorTab = ProInspectorTab.styles;
                            _inEditor = true;
                          }),
                          onOpenBrandKits: () => _handleHomeAction(StudioHomeAction.openEditor),
                          onOpenAiThumbnails: () => _handleHomeAction(StudioHomeAction.openAiTools),
                        ),
                        StudioHomeNavTab.tools => ProAiWorkspaceHub(initialTab: _initialAiTab),
                        StudioHomeNavTab.integrations => const ApiIntegrationsScreen(),
                      },
              ),
            ],
          ),
        ),
      ),
    );
  }
}
