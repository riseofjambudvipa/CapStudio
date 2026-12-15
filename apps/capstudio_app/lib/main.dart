// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — 6-Platform Flutter Application Shell
// Module:      apps/capstudio_app/lib/main.dart
// Purpose:     Thin UI entry point enforcing budget Android ImageCache caps
//              (50 MiB / 200 entries), clamped text scaling, PopScope back
//              navigation, 12-language L10n, 6 WCAG-AA palettes, and zero-overflow
//              responsive workspace switching across all studio workspaces.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  Zero timeline business math in Dart; zero RenderFlex overflow.
// Inputs:      Viewport constraints and user interaction intents.
// Outputs:     Adaptive CapStudio studio workspace shell.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

import 'package:material_ui/material_ui.dart';

import 'core/l10n/capstudio_l10n.dart';
import 'core/theme/studio_palettes.dart';
import 'features/content_tools/content_tools_screen.dart';
import 'features/editor/editor_studio_screen.dart';
import 'features/editor/word_panel/word_panel_screen.dart';
import 'features/editor_panels/editor_panels_screen.dart';
import 'features/exporter/export_studio_screen.dart';
import 'features/studio_manager/studio_manager_screen.dart';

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

/// Workspace destination tabs inside the root CapStudio shell.
enum CapStudioWorkspaceTab {
  overview,
  editorStudio,
  wordPanel,
  editorPanels,
  exportStudio,
  contentTools,
  studioManager,
}

/// Root CapStudio Material 3 application shell.
class CapStudioApp extends StatefulWidget {
  /// Creates the root CapStudio application widget.
  const CapStudioApp({super.key});

  @override
  State<CapStudioApp> createState() => _CapStudioAppState();
}

class _CapStudioAppState extends State<CapStudioApp> {
  StudioPaletteId _paletteId = StudioPaletteId.obsidianPro;
  String _localeCode = 'en';

  @override
  Widget build(BuildContext context) {
    final StudioPalette palette = StudioPalettes.byId(_paletteId);
    final TextDirection textDirection = CapStudioL10n(_localeCode).isRtl
        ? TextDirection.rtl
        : TextDirection.ltr;

    return MaterialApp(
      title: 'CapStudio',
      debugShowCheckedModeBanner: false,
      theme: palette.toThemeData(),
      builder: (BuildContext context, Widget? child) {
        // Clamp nonlinear OS text scaling so 120x240dp screens never overflow.
        return Directionality(
          textDirection: textDirection,
          child: MediaQuery.withClampedTextScaling(
            minScaleFactor: 0.85,
            maxScaleFactor: 1.35,
            child: child ?? const SizedBox.shrink(),
          ),
        );
      },
      home: CapStudioHomeShell(
        localeCode: _localeCode,
        paletteId: _paletteId,
        onLocaleChanged: (String next) => setState(() => _localeCode = next),
        onPaletteChanged: (StudioPaletteId next) =>
            setState(() => _paletteId = next),
      ),
    );
  }
}

/// Adaptive zero-overflow workspace shell from 120x240dp to 3840x2160dp.
class CapStudioHomeShell extends StatefulWidget {
  /// Creates the adaptive CapStudio workspace shell.
  const CapStudioHomeShell({
    super.key,
    this.localeCode = 'en',
    this.paletteId = StudioPaletteId.obsidianPro,
    this.onLocaleChanged,
    this.onPaletteChanged,
  });

  final String localeCode;
  final StudioPaletteId paletteId;
  final ValueChanged<String>? onLocaleChanged;
  final ValueChanged<StudioPaletteId>? onPaletteChanged;

  @override
  State<CapStudioHomeShell> createState() => _CapStudioHomeShellState();
}

class _CapStudioHomeShellState extends State<CapStudioHomeShell> {
  CapStudioWorkspaceTab _activeTab = CapStudioWorkspaceTab.overview;

  @override
  Widget build(BuildContext context) {
    return PopScope(
      canPop: _activeTab == CapStudioWorkspaceTab.overview,
      onPopInvokedWithResult: (bool didPop, Object? _) {
        if (!didPop && _activeTab != CapStudioWorkspaceTab.overview) {
          setState(() => _activeTab = CapStudioWorkspaceTab.overview);
        }
      },
      child: Scaffold(
        body: SafeArea(
          child: LayoutBuilder(
            builder: (BuildContext context, BoxConstraints constraints) {
              final bool isMicro = constraints.maxWidth < 260;
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildHeaderBar(context, isMicro: isMicro),
                  Expanded(child: _buildActiveWorkspace(isMicro: isMicro)),
                ],
              );
            },
          ),
        ),
      ),
    );
  }

  Widget _buildHeaderBar(BuildContext context, {required bool isMicro}) {
    final List<Widget> navItems = <Widget>[
      Text(
        'CapStudio',
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: isMicro
            ? Theme.of(context).textTheme.titleSmall
            : Theme.of(context).textTheme.headlineSmall,
      ),
      _navChip(
        label: isMicro ? 'Home' : 'Studio',
        tab: CapStudioWorkspaceTab.overview,
      ),
      _navChip(
        label: isMicro ? 'Edit' : 'Editor Studio',
        tab: CapStudioWorkspaceTab.editorStudio,
      ),
      _navChip(
        label: isMicro ? 'Words' : 'Word Panel',
        tab: CapStudioWorkspaceTab.wordPanel,
      ),
      _navChip(
        label: isMicro ? 'FX' : 'B-Roll & FX',
        tab: CapStudioWorkspaceTab.editorPanels,
      ),
      _navChip(
        label: isMicro ? 'Out' : 'Export',
        tab: CapStudioWorkspaceTab.exportStudio,
      ),
      _navChip(
        label: isMicro ? 'Tools' : '16 Tools',
        tab: CapStudioWorkspaceTab.contentTools,
      ),
      _navChip(
        label: isMicro ? 'Hub' : 'Packs & Plugins',
        tab: CapStudioWorkspaceTab.studioManager,
      ),
    ];

    if (isMicro) {
      return Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
        child: SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(
            children: <Widget>[
              for (int i = 0; i < navItems.length; i++) ...<Widget>[
                if (i > 0) const SizedBox(width: 4),
                navItems[i],
              ],
            ],
          ),
        ),
      );
    }

    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
      child: Wrap(
        spacing: 8,
        runSpacing: 4,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: navItems,
      ),
    );
  }

  Widget _navChip({
    required String label,
    required CapStudioWorkspaceTab tab,
  }) {
    return ChoiceChip(
      label: Text(label),
      selected: _activeTab == tab,
      onSelected: (_) => setState(() => _activeTab = tab),
    );
  }

  Widget _buildActiveWorkspace({required bool isMicro}) {
    switch (_activeTab) {
      case CapStudioWorkspaceTab.editorStudio:
        return const EditorStudioScreen();
      case CapStudioWorkspaceTab.wordPanel:
        return const WordPanelScreen();
      case CapStudioWorkspaceTab.editorPanels:
        return const EditorPanelsScreen();
      case CapStudioWorkspaceTab.exportStudio:
        return const ExportStudioScreen();
      case CapStudioWorkspaceTab.contentTools:
        return ContentToolsScreen(
          initialLocale: widget.localeCode,
          initialPalette: widget.paletteId,
        );
      case CapStudioWorkspaceTab.studioManager:
        return const StudioManagerScreen();
      case CapStudioWorkspaceTab.overview:
        return SingleChildScrollView(
          padding: EdgeInsets.all(isMicro ? 6 : 16),
          child: Wrap(
            spacing: 6,
            runSpacing: 6,
            children: const <Widget>[
              Chip(label: Text('Apache-2.0')),
              Chip(label: Text('Rational64')),
              Chip(label: Text('Rust C-ABI FFI')),
              Chip(label: Text('Live MCP HTTP')),
              Chip(label: Text('120 Styles')),
              Chip(label: Text('Word Panel & Chapters')),
              Chip(label: Text('B-Roll & WGSL FX')),
              Chip(label: Text('Export Studio')),
              Chip(label: Text('12 Languages')),
              Chip(label: Text('16 Creator Tools')),
              Chip(label: Text('Packs & .vskill')),
            ],
          ),
        );
    }
  }
}
