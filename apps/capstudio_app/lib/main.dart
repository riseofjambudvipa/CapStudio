// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — 6-Platform Flutter Application Shell
// Module:      apps/capstudio_app/lib/main.dart
// Purpose:     Thin UI entry point enforcing budget Android ImageCache caps
//              (50 MiB / 200 entries), clamped text scaling, PopScope back
//              navigation, 12-language L10n, 6 WCAG-AA palettes, Obsidian Glass
//              Creator Home Dashboard, and 3-Pane Obsidian Glass Pro NLE Studio.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  Zero timeline business math in Dart; zero RenderFlex overflow.
// Inputs:      Viewport constraints and user interaction intents.
// Outputs:     Adaptive CapStudio studio workspace shell.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

import 'package:material_ui/material_ui.dart';

import 'core/l10n/capstudio_l10n.dart';
import 'core/theme/studio_glass.dart';
import 'core/theme/studio_palettes.dart';
import 'features/studio/pro_studio_shell.dart';
import 'features/studio/studio_home_dashboard.dart';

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

/// Top-level studio mode inside the root CapStudio shell.
enum CapStudioShellMode { homeDashboard, proEditor }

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
      theme: palette.toThemeData().copyWith(
            scaffoldBackgroundColor: StudioTokens.bgCanvas,
          ),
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

/// Adaptive zero-overflow Obsidian Glass studio shell (120x240dp to 4K).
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
  CapStudioShellMode _mode = CapStudioShellMode.homeDashboard;
  ProStudioRailTool _activeTool = ProStudioRailTool.styles;

  void _openTool(ProStudioRailTool tool) {
    setState(() {
      _mode = CapStudioShellMode.proEditor;
      _activeTool = tool;
    });
  }

  void _handleHomeAction(StudioHomeAction action) {
    switch (action) {
      case StudioHomeAction.openEditor:
        _openTool(ProStudioRailTool.styles);
      case StudioHomeAction.openWords:
        _openTool(ProStudioRailTool.captions);
      case StudioHomeAction.openBRollFx:
        _openTool(ProStudioRailTool.brollFx);
      case StudioHomeAction.openAiTools:
        _openTool(ProStudioRailTool.aiTools);
      case StudioHomeAction.openExport:
        _openTool(ProStudioRailTool.exportStudio);
      case StudioHomeAction.openPacks:
        _openTool(ProStudioRailTool.packsHub);
    }
  }

  @override
  Widget build(BuildContext context) {
    return PopScope(
      canPop: _mode == CapStudioShellMode.homeDashboard,
      onPopInvokedWithResult: (bool didPop, Object? _) {
        if (!didPop && _mode != CapStudioShellMode.homeDashboard) {
          setState(() => _mode = CapStudioShellMode.homeDashboard);
        }
      },
      child: Scaffold(
        backgroundColor: StudioTokens.bgCanvas,
        body: SafeArea(
          child: LayoutBuilder(
            builder: (BuildContext context, BoxConstraints constraints) {
              final bool isMicro = constraints.maxWidth < 260;
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildTopGlassHeader(isMicro: isMicro),
                  Expanded(
                    child: Padding(
                      padding: EdgeInsets.all(isMicro ? 2 : 8),
                      child: _mode == CapStudioShellMode.homeDashboard
                          ? StudioHomeDashboard(onAction: _handleHomeAction)
                          : ProStudioWorkspace(
                              activeTool: _activeTool,
                              onToolSelected: (ProStudioRailTool t) =>
                                  setState(() => _activeTool = t),
                            ),
                    ),
                  ),
                ],
              );
            },
          ),
        ),
      ),
    );
  }

  Widget _buildTopGlassHeader({required bool isMicro}) {
    return Container(
      height: isMicro ? 36 : 54,
      padding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 16),
      decoration: const BoxDecoration(
        color: StudioTokens.cardBg,
        border: Border(
          bottom: BorderSide(color: StudioTokens.borderGlass, width: 1),
        ),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: <Widget>[
            Container(
              width: isMicro ? 20 : 28,
              height: isMicro ? 20 : 28,
              decoration: BoxDecoration(
                gradient: StudioTokens.primaryGradient,
                borderRadius: BorderRadius.circular(8),
              ),
              child: Icon(
                Icons.auto_awesome_rounded,
                color: Colors.white,
                size: isMicro ? 12 : 16,
              ),
            ),
            SizedBox(width: isMicro ? 4 : 8),
            Text(
              'CapStudio',
              style: TextStyle(
                color: StudioTokens.textPrimary,
                fontWeight: FontWeight.w800,
                fontSize: isMicro ? 12 : 16,
                letterSpacing: -0.2,
              ),
            ),
            SizedBox(width: isMicro ? 8 : 16),
            _headerTab(
              label: isMicro ? 'Home' : 'Studio Home',
              icon: Icons.grid_view_rounded,
              selected: _mode == CapStudioShellMode.homeDashboard,
              isMicro: isMicro,
              onTap: () =>
                  setState(() => _mode = CapStudioShellMode.homeDashboard),
            ),
            const SizedBox(width: 6),
            _headerTab(
              label: isMicro ? 'Editor' : 'Pro Editor',
              icon: Icons.movie_edit,
              selected: _mode == CapStudioShellMode.proEditor,
              isMicro: isMicro,
              onTap: () => _openTool(_activeTool),
            ),
            if (!isMicro) ...<Widget>[
              const SizedBox(width: 14),
              const StudioBadgePill(
                label: 'AI Creator Launch Reel · 9:16',
                accent: StudioTokens.textSecondary,
              ),
              const SizedBox(width: 12),
              StudioGradientButton(
                label: 'Export Video',
                icon: Icons.rocket_launch_rounded,
                compact: true,
                onPressed: () => _openTool(ProStudioRailTool.exportStudio),
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _headerTab({
    required String label,
    required IconData icon,
    required bool selected,
    required bool isMicro,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: EdgeInsets.symmetric(
          horizontal: isMicro ? 6 : 10,
          vertical: isMicro ? 4 : 6,
        ),
        decoration: BoxDecoration(
          color: selected
              ? StudioTokens.accentOrange.withValues(alpha: 0.16)
              : Colors.transparent,
          borderRadius: BorderRadius.circular(8),
          border: Border.all(
            color: selected
                ? StudioTokens.accentOrange.withValues(alpha: 0.65)
                : StudioTokens.borderGlass,
          ),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Icon(
              icon,
              size: isMicro ? 12 : 14,
              color: selected
                  ? StudioTokens.accentOrange
                  : StudioTokens.textMuted,
            ),
            const SizedBox(width: 5),
            Text(
              label,
              style: TextStyle(
                color: selected
                    ? StudioTokens.textPrimary
                    : StudioTokens.textSecondary,
                fontSize: isMicro ? 10 : 12,
                fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
