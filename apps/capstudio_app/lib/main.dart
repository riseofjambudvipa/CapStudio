// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — 6-Platform Thin Flutter Shell (Apple / macOS Liquid Glass)
// Module:      apps/capstudio_app/lib/main.dart
// Purpose:     Bootstraps CapStudio with 50 MiB ImageCache cap, clamped OS
//              text scaling, dynamic 6-palette StudioGlassTheme extension,
//              native minimal-chrome StudioTopBar, Creator Home, and Pro NLE.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded OS paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import 'core/theme/studio_glass_theme.dart';
import 'core/theme/studio_palettes.dart';
import 'features/diagnostics/bug_report_dialog.dart';
import 'features/studio/pro_studio_shell.dart';
import 'features/studio/studio_home_dashboard.dart';
import 'features/studio/studio_top_bar.dart';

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

/// Root 6-platform CapStudio Flutter application with live palette & glass
/// accessibility state.
class CapStudioApp extends StatefulWidget {
  /// Creates the root CapStudio application widget.
  const CapStudioApp({
    super.key,
    this.initialPaletteId = StudioPaletteId.obsidianPro,
    this.initialReduceTransparency = false,
  });

  final StudioPaletteId initialPaletteId;
  final bool initialReduceTransparency;

  @override
  State<CapStudioApp> createState() => _CapStudioAppState();
}

class _CapStudioAppState extends State<CapStudioApp> {
  late StudioPaletteId _activePaletteId;
  late bool _reduceTransparency;

  @override
  void initState() {
    super.initState();
    _activePaletteId = widget.initialPaletteId;
    _reduceTransparency = widget.initialReduceTransparency;
  }

  void _handlePaletteChanged(StudioPaletteId paletteId) {
    if (paletteId == _activePaletteId) {
      return;
    }
    setState(() => _activePaletteId = paletteId);
  }

  void _handleReduceTransparencyChanged(bool value) {
    if (value == _reduceTransparency) {
      return;
    }
    setState(() => _reduceTransparency = value);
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
  });

  final StudioPaletteId activePaletteId;
  final ValueChanged<StudioPaletteId>? onPaletteChanged;
  final bool reduceTransparency;
  final ValueChanged<bool>? onReduceTransparencyChanged;

  @override
  State<CapStudioHomeShell> createState() => _CapStudioHomeShellState();
}

class _CapStudioHomeShellState extends State<CapStudioHomeShell> {
  bool _inEditor = false;
  ProInspectorTab _inspectorTab = ProInspectorTab.styles;
  String _projectTitle = 'Launch_Reel_9x16.capstudio';
  bool _hasUnsavedChanges = true;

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
        case StudioHomeAction.openExport:
          _inspectorTab = ProInspectorTab.export;
        case StudioHomeAction.openPacks:
          _inspectorTab = ProInspectorTab.packs;
      }
    });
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
                onModeChanged: (bool editor) =>
                    setState(() => _inEditor = editor),
                projectTitle: _projectTitle,
                hasUnsavedChanges: _hasUnsavedChanges,
                onProjectTitleChanged: (String title) {
                  setState(() {
                    _projectTitle = title;
                    _hasUnsavedChanges = true;
                  });
                },
                activePaletteId: widget.activePaletteId,
                onPaletteChanged: (StudioPaletteId id) {
                  widget.onPaletteChanged?.call(id);
                },
                reduceTransparency: widget.reduceTransparency,
                onReduceTransparencyChanged: (bool value) {
                  widget.onReduceTransparencyChanged?.call(value);
                },
                onOpenDiagnostics: _openDiagnostics,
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
                        onTabChanged: (ProInspectorTab t) {
                          setState(() => _inspectorTab = t);
                        },
                      )
                    : StudioHomeDashboard(onAction: _handleHomeAction),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
