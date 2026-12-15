// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — 6-Platform Flutter Application Shell
// Module:      apps/capstudio_app/lib/main.dart
// Purpose:     Thin UI entry point enforcing budget Android ImageCache caps
//              (50 MiB / 200 entries), clamped text scaling, PopScope back
//              navigation, 12-language L10n, 6 WCAG-AA palettes, and zero-overflow
//              responsive workspace switching (Studio Home, Editor, Content Tools).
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
enum CapStudioWorkspaceTab { overview, editorStudio, contentTools }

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
    return Padding(
      padding: EdgeInsets.symmetric(
        horizontal: isMicro ? 6 : 16,
        vertical: isMicro ? 4 : 10,
      ),
      child: Wrap(
        spacing: isMicro ? 4 : 8,
        runSpacing: 4,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: <Widget>[
          Text(
            'CapStudio',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: isMicro
                ? Theme.of(context).textTheme.titleSmall
                : Theme.of(context).textTheme.headlineSmall,
          ),
          ChoiceChip(
            label: Text(isMicro ? 'Home' : 'Studio'),
            selected: _activeTab == CapStudioWorkspaceTab.overview,
            onSelected: (_) =>
                setState(() => _activeTab = CapStudioWorkspaceTab.overview),
          ),
          ChoiceChip(
            label: Text(isMicro ? 'Edit' : 'Editor Studio'),
            selected: _activeTab == CapStudioWorkspaceTab.editorStudio,
            onSelected: (_) =>
                setState(() => _activeTab = CapStudioWorkspaceTab.editorStudio),
          ),
          ChoiceChip(
            label: Text(isMicro ? 'Tools' : '16 Tools'),
            selected: _activeTab == CapStudioWorkspaceTab.contentTools,
            onSelected: (_) =>
                setState(() => _activeTab = CapStudioWorkspaceTab.contentTools),
          ),
        ],
      ),
    );
  }

  Widget _buildActiveWorkspace({required bool isMicro}) {
    switch (_activeTab) {
      case CapStudioWorkspaceTab.editorStudio:
        return const EditorStudioScreen();
      case CapStudioWorkspaceTab.contentTools:
        return ContentToolsScreen(
          initialLocale: widget.localeCode,
          initialPalette: widget.paletteId,
        );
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
              Chip(label: Text('120 Styles')),
              Chip(label: Text('12 Languages')),
              Chip(label: Text('16 Creator Tools')),
            ],
          ),
        );
    }
  }
}
