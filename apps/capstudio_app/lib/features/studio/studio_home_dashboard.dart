// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Minimal Apple / macOS Liquid Glass Creator Home
// Module:      apps/capstudio_app/lib/features/studio/studio_home_dashboard.dart
// Purpose:     Airy macOS curved liquid-glass studio landing with official
//              CapStudio logo, frosted dropzone, monochrome-tinted tool dock,
//              and recent project showcase.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Quick-launch studio action destinations from the Creator Home.
enum StudioHomeAction {
  openEditor,
  openWords,
  openBRollFx,
  openAiTools,
  openExport,
  openPacks,
}

/// Minimalist macOS Liquid Glass Creator Home for CapStudio.
class StudioHomeDashboard extends StatelessWidget {
  /// Creates the Creator Home Dashboard.
  const StudioHomeDashboard({
    super.key,
    required this.onAction,
  });

  final ValueChanged<StudioHomeAction> onAction;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 260;
        final bool isWide = constraints.maxWidth >= 820;
        return SingleChildScrollView(
          padding: EdgeInsets.symmetric(
            horizontal: isMicro ? 6 : 28,
            vertical: isMicro ? 8 : 22,
          ),
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 1120),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildGlassHero(isMicro: isMicro, isWide: isWide),
                  SizedBox(height: isMicro ? 10 : 24),
                  Text(
                    isMicro ? 'Tools' : 'Studio Workspace',
                    style: TextStyle(
                      color: StudioTokens.textPrimary,
                      fontSize: isMicro ? 12 : 14.5,
                      fontWeight: FontWeight.w600,
                      letterSpacing: -0.1,
                    ),
                  ),
                  SizedBox(height: isMicro ? 6 : 12),
                  _buildMinimalToolDock(
                    isMicro: isMicro,
                    maxWidth: constraints.maxWidth.clamp(100, 1120),
                  ),
                  SizedBox(height: isMicro ? 10 : 24),
                  Text(
                    isMicro ? 'Recent' : 'Recent Projects',
                    style: TextStyle(
                      color: StudioTokens.textPrimary,
                      fontSize: isMicro ? 12 : 14.5,
                      fontWeight: FontWeight.w600,
                      letterSpacing: -0.1,
                    ),
                  ),
                  SizedBox(height: isMicro ? 6 : 12),
                  _buildRecentProjects(
                    isMicro: isMicro,
                    maxWidth: constraints.maxWidth.clamp(100, 1120),
                  ),
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildGlassHero({required bool isMicro, required bool isWide}) {
    return StudioGlassPanel(
      radius: isMicro ? 12 : 22,
      padding: EdgeInsets.all(isMicro ? 10 : 24),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderSpecular,
      glow: true,
      child: Wrap(
        spacing: 24,
        runSpacing: 16,
        alignment: WrapAlignment.spaceBetween,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: <Widget>[
          ConstrainedBox(
            constraints: BoxConstraints(maxWidth: isWide ? 560 : 440),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    CapStudioBrandMark(size: isMicro ? 22 : 34, radius: 10),
                    const SizedBox(width: 10),
                    Flexible(
                      child: StudioBadgePill(
                        label: isMicro ? 'Local AI' : 'Local Rust + WGSL Engine',
                        accent: StudioTokens.accentCyan,
                        icon: Icons.verified_rounded,
                      ),
                    ),
                  ],
                ),
                SizedBox(height: isMicro ? 8 : 14),
                Text(
                  isMicro
                      ? 'AI Video'
                      : 'Cinema-grade captions,\ncrafted effortlessly.',
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: isMicro ? 14 : 26,
                    fontWeight: FontWeight.w700,
                    letterSpacing: -0.6,
                    height: 1.15,
                  ),
                ),
                if (!isMicro) ...<Widget>[
                  const SizedBox(height: 8),
                  const Text(
                    '120 authentic kinetic caption styles, word-accurate audio '
                    'sync, multi-track B-Roll, and 4K60 mastering — 100% offline.',
                    style: TextStyle(
                      color: StudioTokens.textSecondary,
                      fontSize: 13,
                      height: 1.45,
                    ),
                  ),
                ],
                SizedBox(height: isMicro ? 10 : 18),
                Wrap(
                  spacing: 10,
                  runSpacing: 8,
                  children: <Widget>[
                    StudioGradientButton(
                      label: isMicro ? 'Editor' : 'Open Pro Video Editor',
                      icon: Icons.play_arrow_rounded,
                      compact: isMicro,
                      onPressed: () => onAction(StudioHomeAction.openEditor),
                    ),
                    OutlinedButton.icon(
                      onPressed: () => onAction(StudioHomeAction.openAiTools),
                      style: OutlinedButton.styleFrom(
                        foregroundColor: StudioTokens.textPrimary,
                        side: const BorderSide(
                          color: StudioTokens.borderSpecular,
                          width: 0.8,
                        ),
                        shape: const StadiumBorder(),
                      ),
                      icon: const Icon(Icons.auto_awesome_outlined, size: 15),
                      label: Text(isMicro ? 'AI' : '16 AI Tools'),
                    ),
                  ],
                ),
              ],
            ),
          ),
          if (isWide)
            InkWell(
              onTap: () => onAction(StudioHomeAction.openEditor),
              borderRadius: BorderRadius.circular(18),
              child: Container(
                width: 260,
                padding: const EdgeInsets.all(18),
                decoration: BoxDecoration(
                  color: Colors.white.withValues(alpha: 0.03),
                  borderRadius: BorderRadius.circular(18),
                  border: Border.all(
                    color: StudioTokens.borderSpecular,
                    width: 0.9,
                  ),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: const <Widget>[
                    Icon(
                      Icons.add_circle_outline_rounded,
                      color: StudioTokens.accentCyan,
                      size: 30,
                    ),
                    SizedBox(height: 10),
                    Text(
                      'Import Video or Audio',
                      style: TextStyle(
                        color: StudioTokens.textPrimary,
                        fontWeight: FontWeight.w600,
                        fontSize: 13,
                      ),
                    ),
                    SizedBox(height: 4),
                    Text(
                      'MP4 · MOV · WAV · SRT · .capstudio',
                      style: TextStyle(
                        color: StudioTokens.textMuted,
                        fontSize: 11,
                      ),
                    ),
                  ],
                ),
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildMinimalToolDock({
    required bool isMicro,
    required double maxWidth,
  }) {
    final List<_ToolSpec> items = const <_ToolSpec>[
      _ToolSpec(
        title: 'Caption Styles',
        subtitle: '120 kinetic presets · Popular, Glow, Music & SFX',
        icon: Icons.subtitles_outlined,
        action: StudioHomeAction.openEditor,
      ),
      _ToolSpec(
        title: 'Words & Chapters',
        subtitle: 'Transcript quality, AI emoji & YouTube chapters',
        icon: Icons.notes_rounded,
        action: StudioHomeAction.openWords,
      ),
      _ToolSpec(
        title: 'B-Roll & Color FX',
        subtitle: 'Multi-track B-Roll, 12 transitions & WGSL LUTs',
        icon: Icons.layers_outlined,
        action: StudioHomeAction.openBRollFx,
      ),
      _ToolSpec(
        title: '16 Creator AI Tools',
        subtitle: 'Hooks, faceless scripts, clipper & 12 languages',
        icon: Icons.auto_awesome_outlined,
        action: StudioHomeAction.openAiTools,
      ),
      _ToolSpec(
        title: 'Export Studio',
        subtitle: '4K60, Auto-Reframe 9:16 & -14 LUFS mastering',
        icon: Icons.ios_share_rounded,
        action: StudioHomeAction.openExport,
      ),
      _ToolSpec(
        title: 'Packs & Plugins',
        subtitle: '5 UHD Emoji Packs, Whisper & .vskill plugins',
        icon: Icons.widgets_outlined,
        action: StudioHomeAction.openPacks,
      ),
    ];

    final double cardWidth = isMicro
        ? maxWidth - 12
        : (maxWidth >= 860
            ? (maxWidth - 80) / 3
            : (maxWidth >= 560 ? (maxWidth - 68) / 2 : maxWidth - 56));

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: items.map((_ToolSpec item) {
        return SizedBox(
          width: cardWidth.clamp(100, 355),
          child: InkWell(
            onTap: () => onAction(item.action),
            borderRadius: BorderRadius.circular(16),
            child: StudioGlassPanel(
              radius: 16,
              padding: EdgeInsets.all(isMicro ? 8 : 14),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Container(
                    width: isMicro ? 26 : 36,
                    height: isMicro ? 26 : 36,
                    decoration: BoxDecoration(
                      color: Colors.white.withValues(alpha: 0.06),
                      borderRadius: BorderRadius.circular(10),
                      border: Border.all(
                        color: StudioTokens.borderGlass,
                        width: 0.8,
                      ),
                    ),
                    child: Icon(
                      item.icon,
                      color: StudioTokens.accentCyan,
                      size: isMicro ? 14 : 18,
                    ),
                  ),
                  SizedBox(width: isMicro ? 6 : 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Text(
                          item.title,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: StudioTokens.textPrimary,
                            fontWeight: FontWeight.w600,
                            fontSize: isMicro ? 11 : 13,
                          ),
                        ),
                        if (!isMicro) ...<Widget>[
                          const SizedBox(height: 2),
                          Text(
                            item.subtitle,
                            maxLines: 2,
                            overflow: TextOverflow.ellipsis,
                            style: const TextStyle(
                              color: StudioTokens.textMuted,
                              fontSize: 11.5,
                              height: 1.3,
                            ),
                          ),
                        ],
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        );
      }).toList(growable: false),
    );
  }

  Widget _buildRecentProjects({
    required bool isMicro,
    required double maxWidth,
  }) {
    final List<_ProjectSpec> projects = const <_ProjectSpec>[
      _ProjectSpec(
        title: 'AI Creator Launch Reel',
        meta: '9:16 · 1080x1920 · 00:45',
        styleTag: 'Popular 1',
      ),
      _ProjectSpec(
        title: 'Hindi Tech Breakdown Ep.12',
        meta: '16:9 · 4K30 · 08:20',
        styleTag: 'Frost Halo',
      ),
      _ProjectSpec(
        title: 'Podcast Viral Hook Clip #4',
        meta: '9:16 · Auto-Reframe · 00:58',
        styleTag: 'Colored Move',
      ),
    ];

    final double cardWidth = isMicro
        ? maxWidth - 12
        : (maxWidth >= 860
            ? (maxWidth - 80) / 3
            : (maxWidth >= 560 ? (maxWidth - 68) / 2 : maxWidth - 56));

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: projects.map((_ProjectSpec p) {
        return SizedBox(
          width: cardWidth.clamp(100, 355),
          child: InkWell(
            onTap: () => onAction(StudioHomeAction.openEditor),
            borderRadius: BorderRadius.circular(16),
            child: StudioGlassPanel(
              radius: 16,
              padding: EdgeInsets.all(isMicro ? 8 : 12),
              child: Row(
                children: <Widget>[
                  Container(
                    width: isMicro ? 28 : 44,
                    height: isMicro ? 38 : 58,
                    decoration: BoxDecoration(
                      gradient: const LinearGradient(
                        colors: <Color>[Color(0xFF232942), Color(0xFF131724)],
                        begin: Alignment.topLeft,
                        end: Alignment.bottomRight,
                      ),
                      borderRadius: BorderRadius.circular(10),
                      border: Border.all(
                        color: StudioTokens.borderSpecular,
                        width: 0.8,
                      ),
                    ),
                    child: Icon(
                      Icons.play_arrow_rounded,
                      color: StudioTokens.textPrimary,
                      size: isMicro ? 16 : 22,
                    ),
                  ),
                  SizedBox(width: isMicro ? 6 : 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Text(
                          p.title,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: StudioTokens.textPrimary,
                            fontWeight: FontWeight.w600,
                            fontSize: isMicro ? 11 : 12.5,
                          ),
                        ),
                        const SizedBox(height: 3),
                        Text(
                          p.meta,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: const TextStyle(
                            color: StudioTokens.textMuted,
                            fontSize: 11,
                          ),
                        ),
                        if (!isMicro) ...<Widget>[
                          const SizedBox(height: 6),
                          StudioBadgePill(
                            label: p.styleTag,
                            accent: StudioTokens.accentViolet,
                          ),
                        ],
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        );
      }).toList(growable: false),
    );
  }
}

class _ToolSpec {
  const _ToolSpec({
    required this.title,
    required this.subtitle,
    required this.icon,
    required this.action,
  });

  final String title;
  final String subtitle;
  final IconData icon;
  final StudioHomeAction action;
}

class _ProjectSpec {
  const _ProjectSpec({
    required this.title,
    required this.meta,
    required this.styleTag,
  });

  final String title;
  final String meta;
  final String styleTag;
}
