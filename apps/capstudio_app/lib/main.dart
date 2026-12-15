// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — 6-Platform Thin Flutter Shell (Apple / macOS Liquid Glass)
// Module:      apps/capstudio_app/lib/main.dart
// Purpose:     Bootstraps CapStudio with 50 MiB ImageCache cap, clamped OS
//              text scaling, official CapStudio brand mark, macOS curved glass
//              top bar, Creator Home, and 3-Pane Pro NLE Studio.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero hardcoded OS paths.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import 'core/theme/studio_glass.dart';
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

/// Root 6-platform CapStudio Flutter application.
class CapStudioApp extends StatelessWidget {
  /// Creates the root CapStudio application widget.
  const CapStudioApp({super.key});

  @override
  Widget build(BuildContext context) {
    final ThemeData baseDark = ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      scaffoldBackgroundColor: StudioTokens.bgCanvas,
      colorScheme: ColorScheme.fromSeed(
        seedColor: StudioTokens.accentIndigo,
        brightness: Brightness.dark,
        surface: StudioTokens.bgWindow,
        primary: StudioTokens.accentIndigo,
        secondary: StudioTokens.accentCyan,
      ),
      cardTheme: CardThemeData(
        color: StudioTokens.cardBg,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(16),
          side: const BorderSide(color: StudioTokens.borderGlass, width: 0.9),
        ),
      ),
      dividerColor: StudioTokens.divider,
    );

    return MaterialApp(
      title: 'CapStudio',
      debugShowCheckedModeBanner: false,
      theme: baseDark,
      builder: (BuildContext context, Widget? child) {
        return MediaQuery.withClampedTextScaling(
          minScaleFactor: 0.85,
          maxScaleFactor: 1.35,
          child: child ?? const SizedBox.shrink(),
        );
      },
      home: const CapStudioHomeShell(),
    );
  }
}

/// Top-level macOS Liquid Glass Studio Shell switching between Home & Editor.
class CapStudioHomeShell extends StatefulWidget {
  /// Creates the top-level Studio Shell.
  const CapStudioHomeShell({super.key});

  @override
  State<CapStudioHomeShell> createState() => _CapStudioHomeShellState();
}

class _CapStudioHomeShellState extends State<CapStudioHomeShell> {
  bool _inEditor = false;
  ProInspectorTab _inspectorTab = ProInspectorTab.styles;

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

  @override
  Widget build(BuildContext context) {
    return PopScope(
      canPop: !_inEditor,
      onPopInvokedWithResult: (bool didPop, Object? _) {
        if (!didPop && _inEditor) {
          setState(() => _inEditor = false);
        }
      },
      child: Scaffold(
        backgroundColor: StudioTokens.bgCanvas,
        body: SafeArea(
          child: Column(
            children: <Widget>[
              _buildMacGlassTopBar(),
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

  Widget _buildMacGlassTopBar() {
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 260;
        final bool showMeta = constraints.maxWidth >= 680;
        return Container(
          height: isMicro ? 40 : 52,
          margin: EdgeInsets.fromLTRB(
            isMicro ? 4 : 12,
            isMicro ? 4 : 8,
            isMicro ? 4 : 12,
            0,
          ),
          padding: EdgeInsets.symmetric(horizontal: isMicro ? 8 : 14),
          decoration: StudioTokens.glassBox(
            radius: isMicro ? 10 : 16,
            color: StudioTokens.bgWindow,
            borderColor: StudioTokens.borderSpecular,
          ),
          child: Row(
            children: <Widget>[
              if (showMeta) ...<Widget>[
                _macDot(const Color(0xFFFF5F57)),
                const SizedBox(width: 6),
                _macDot(const Color(0xFFFEBC2E)),
                const SizedBox(width: 6),
                _macDot(const Color(0xFF28C840)),
                const SizedBox(width: 14),
              ],
              CapStudioBrandMark(size: isMicro ? 20 : 26, radius: 7),
              const SizedBox(width: 8),
              Flexible(
                child: Text(
                  'CapStudio',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontWeight: FontWeight.w700,
                    fontSize: isMicro ? 12 : 14,
                    letterSpacing: -0.2,
                  ),
                ),
              ),
              if (!isMicro) ...<Widget>[
                const Spacer(),
                Container(
                  padding: const EdgeInsets.all(3),
                  decoration: BoxDecoration(
                    color: Colors.white.withValues(alpha: 0.04),
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(
                      color: StudioTokens.borderGlass,
                      width: 0.8,
                    ),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: <Widget>[
                      _segmentButton(
                        label: 'Home',
                        icon: Icons.grid_view_rounded,
                        active: !_inEditor,
                        onTap: () => setState(() => _inEditor = false),
                      ),
                      _segmentButton(
                        label: 'Editor',
                        icon: Icons.movie_creation_outlined,
                        active: _inEditor,
                        onTap: () => setState(() => _inEditor = true),
                      ),
                    ],
                  ),
                ),
                const Spacer(),
              ],
              if (showMeta) ...<Widget>[
                const StudioBadgePill(
                  label: 'Launch_Reel_9x16.capstudio',
                  accent: StudioTokens.textSecondary,
                ),
                const SizedBox(width: 10),
                StudioGradientButton(
                  label: 'Export',
                  icon: Icons.ios_share_rounded,
                  compact: true,
                  onPressed: () {
                    setState(() {
                      _inEditor = true;
                      _inspectorTab = ProInspectorTab.export;
                    });
                  },
                ),
              ],
            ],
          ),
        );
      },
    );
  }

  Widget _macDot(Color color) {
    return Container(
      width: 10,
      height: 10,
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.85),
        shape: BoxShape.circle,
      ),
    );
  }

  Widget _segmentButton({
    required String label,
    required IconData icon,
    required bool active,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(999),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 5),
        decoration: BoxDecoration(
          color: active
              ? Colors.white.withValues(alpha: 0.12)
              : Colors.transparent,
          borderRadius: BorderRadius.circular(999),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Icon(
              icon,
              size: 13,
              color: active ? StudioTokens.textPrimary : StudioTokens.textMuted,
            ),
            const SizedBox(width: 5),
            Text(
              label,
              style: TextStyle(
                color: active
                    ? StudioTokens.textPrimary
                    : StudioTokens.textMuted,
                fontSize: 11.5,
                fontWeight: active ? FontWeight.w600 : FontWeight.w500,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
