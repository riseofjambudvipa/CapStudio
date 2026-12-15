// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Creator Home Dashboard (Submagic / ZapCap / CapCut Style)
// Module:      apps/capstudio_app/lib/features/studio/studio_home_dashboard.dart
// Purpose:     Premium dark obsidian glass welcome hero, drag-and-drop video
//              zone, 6 AI Studio Creation cards, and Recent Projects showcase.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Quick-launch studio action destinations from the Creator Home Dashboard.
enum StudioHomeAction {
  openEditor,
  openWords,
  openBRollFx,
  openAiTools,
  openExport,
  openPacks,
}

/// Submagic / ZapCap-inspired Creator Home Dashboard for CapStudio.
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
          padding: EdgeInsets.all(isMicro ? 6 : 20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              _buildWelcomeHero(context, isMicro: isMicro, isWide: isWide),
              SizedBox(height: isMicro ? 8 : 20),
              Text(
                isMicro ? 'Create' : 'AI Studio Creation Suite',
                style: TextStyle(
                  color: StudioTokens.textPrimary,
                  fontSize: isMicro ? 12 : 16,
                  fontWeight: FontWeight.w700,
                ),
              ),
              SizedBox(height: isMicro ? 6 : 12),
              _buildCreationGrid(isMicro: isMicro, maxWidth: constraints.maxWidth),
              SizedBox(height: isMicro ? 8 : 22),
              Text(
                isMicro ? 'Recent' : 'Recent Studio Projects',
                style: TextStyle(
                  color: StudioTokens.textPrimary,
                  fontSize: isMicro ? 12 : 16,
                  fontWeight: FontWeight.w700,
                ),
              ),
              SizedBox(height: isMicro ? 6 : 12),
              _buildRecentProjects(isMicro: isMicro, maxWidth: constraints.maxWidth),
            ],
          ),
        );
      },
    );
  }

  Widget _buildWelcomeHero(
    BuildContext context, {
    required bool isMicro,
    required bool isWide,
  }) {
    return Container(
      padding: EdgeInsets.all(isMicro ? 8 : 22),
      decoration: BoxDecoration(
        gradient: StudioTokens.heroGradient,
        borderRadius: BorderRadius.circular(isMicro ? 10 : 18),
        border: Border.all(color: StudioTokens.borderAccent, width: 1),
        boxShadow: const <BoxShadow>[
          BoxShadow(
            color: Color(0x26F97316),
            blurRadius: 28,
            offset: Offset(0, 8),
          ),
        ],
      ),
      child: Wrap(
        spacing: 20,
        runSpacing: 14,
        alignment: WrapAlignment.spaceBetween,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: <Widget>[
          ConstrainedBox(
            constraints: BoxConstraints(maxWidth: isWide ? 600 : 460),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  children: const <Widget>[
                    StudioBadgePill(
                      label: 'OFFLINE AI STUDIO',
                      accent: StudioTokens.accentOrange,
                      icon: Icons.auto_awesome,
                    ),
                    StudioBadgePill(
                      label: 'RUST + WGSL ENGINE',
                      accent: StudioTokens.accentCyan,
                      icon: Icons.bolt,
                    ),
                  ],
                ),
                SizedBox(height: isMicro ? 6 : 12),
                Text(
                  isMicro
                      ? 'CapStudio AI'
                      : 'Create Viral Shorts & Reels in Seconds',
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: isMicro ? 14 : 26,
                    fontWeight: FontWeight.w800,
                    height: 1.15,
                  ),
                ),
                if (!isMicro) ...<Widget>[
                  const SizedBox(height: 8),
                  const Text(
                    '120 kinetic caption styles, sound-synced auto-SFX, '
                    'multi-track B-Roll, WGSL color grading, and 16 creator AI '
                    'tools — running 100% locally with zero watermark.',
                    style: TextStyle(
                      color: StudioTokens.textSecondary,
                      fontSize: 13,
                      height: 1.45,
                    ),
                  ),
                ],
                SizedBox(height: isMicro ? 8 : 16),
                Wrap(
                  spacing: 10,
                  runSpacing: 8,
                  children: <Widget>[
                    StudioGradientButton(
                      label: isMicro ? 'Edit' : 'Open Pro Video Editor',
                      icon: Icons.play_arrow_rounded,
                      compact: isMicro,
                      onPressed: () => onAction(StudioHomeAction.openEditor),
                    ),
                    OutlinedButton.icon(
                      onPressed: () => onAction(StudioHomeAction.openAiTools),
                      icon: const Icon(Icons.auto_fix_high, size: 16),
                      label: Text(isMicro ? 'Tools' : '16 AI Tools'),
                    ),
                  ],
                ),
              ],
            ),
          ),
          if (isWide)
            Container(
              width: 240,
              padding: const EdgeInsets.all(14),
              decoration: StudioTokens.glassBox(
                radius: 14,
                color: const Color(0xAA09090B),
                borderColor: StudioTokens.borderGlass,
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: const <Widget>[
                  Row(
                    children: <Widget>[
                      Icon(
                        Icons.cloud_upload_outlined,
                        color: StudioTokens.accentOrange,
                        size: 20,
                      ),
                      SizedBox(width: 8),
                      Expanded(
                        child: Text(
                          'Drop Video or Audio',
                          style: TextStyle(
                            color: StudioTokens.textPrimary,
                            fontWeight: FontWeight.w700,
                            fontSize: 13,
                          ),
                        ),
                      ),
                    ],
                  ),
                  SizedBox(height: 6),
                  Text(
                    'MP4 · MOV · WAV · SRT · .capstudio',
                    style: TextStyle(
                      color: StudioTokens.textMuted,
                      fontSize: 11,
                    ),
                  ),
                  SizedBox(height: 10),
                  StudioBadgePill(
                    label: 'Apache-2.0 · Zero Telemetry',
                    accent: StudioTokens.accentEmerald,
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildCreationGrid({
    required bool isMicro,
    required double maxWidth,
  }) {
    final List<_CreationCardSpec> items = <_CreationCardSpec>[
      const _CreationCardSpec(
        title: 'Magic Captions',
        subtitle: '120 viral styles · Hormozi, Beast, Neon & Auto-SFX',
        icon: Icons.subtitles_rounded,
        accent: StudioTokens.accentOrange,
        action: StudioHomeAction.openEditor,
      ),
      const _CreationCardSpec(
        title: 'Word & Chapters',
        subtitle: 'Quality score, AI Custom Emoji & YouTube Chapters',
        icon: Icons.format_list_numbered_rounded,
        accent: StudioTokens.accentCyan,
        action: StudioHomeAction.openWords,
      ),
      const _CreationCardSpec(
        title: 'B-Roll & WGSL FX',
        subtitle: 'Multi-track B-Roll, 12 transitions, 8 zooms & LUTs',
        icon: Icons.movie_filter_rounded,
        accent: StudioTokens.accentPink,
        action: StudioHomeAction.openBRollFx,
      ),
      const _CreationCardSpec(
        title: '16 Viral AI Tools',
        subtitle: 'Hooks, faceless scripts, Shorts clipper & 12 languages',
        icon: Icons.auto_awesome_rounded,
        accent: StudioTokens.accentPurple,
        action: StudioHomeAction.openAiTools,
      ),
      const _CreationCardSpec(
        title: 'Export Studio',
        subtitle: '4K60, Auto-Reframe 9:16, -14 LUFS mastering & Batch',
        icon: Icons.rocket_launch_rounded,
        accent: StudioTokens.accentEmerald,
        action: StudioHomeAction.openExport,
      ),
      const _CreationCardSpec(
        title: 'Packs & .vskill Hub',
        subtitle: '5 UHD Emoji Packs, Whisper models & Ed25519 plugins',
        icon: Icons.extension_rounded,
        accent: StudioTokens.accentAmber,
        action: StudioHomeAction.openPacks,
      ),
    ];

    final double cardWidth = isMicro
        ? maxWidth - 12
        : (maxWidth >= 960
            ? (maxWidth - 64) / 3
            : (maxWidth >= 600 ? (maxWidth - 52) / 2 : maxWidth - 40));

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: items.map((_CreationCardSpec item) {
        return SizedBox(
          width: cardWidth.clamp(100, 380),
          child: InkWell(
            onTap: () => onAction(item.action),
            borderRadius: BorderRadius.circular(14),
            child: StudioGlassPanel(
              padding: EdgeInsets.all(isMicro ? 8 : 14),
              borderColor: item.accent.withValues(alpha: 0.3),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Container(
                    width: isMicro ? 26 : 38,
                    height: isMicro ? 26 : 38,
                    decoration: BoxDecoration(
                      color: item.accent.withValues(alpha: 0.16),
                      borderRadius: BorderRadius.circular(10),
                      border: Border.all(
                        color: item.accent.withValues(alpha: 0.45),
                      ),
                    ),
                    child: Icon(
                      item.icon,
                      color: item.accent,
                      size: isMicro ? 14 : 20,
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
                            fontWeight: FontWeight.w700,
                            fontSize: isMicro ? 11 : 14,
                          ),
                        ),
                        if (!isMicro) ...<Widget>[
                          const SizedBox(height: 3),
                          Text(
                            item.subtitle,
                            maxLines: 2,
                            overflow: TextOverflow.ellipsis,
                            style: const TextStyle(
                              color: StudioTokens.textMuted,
                              fontSize: 12,
                              height: 1.35,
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
    final List<_ProjectCardSpec> projects = const <_ProjectCardSpec>[
      _ProjectCardSpec(
        title: 'AI Creator Launch Reel',
        meta: '9:16 · 1080x1920 · 00:45',
        styleTag: 'Hormozi Gold',
        accent: StudioTokens.accentOrange,
      ),
      _ProjectCardSpec(
        title: 'Hindi Tech Breakdown Ep.12',
        meta: '16:9 · 4K30 · 08:20',
        styleTag: 'Neon Cyber',
        accent: StudioTokens.accentCyan,
      ),
      _ProjectCardSpec(
        title: 'Podcast Viral Hook Clip #4',
        meta: '9:16 · Auto-Reframe · 00:58',
        styleTag: 'Beast Impact',
        accent: StudioTokens.accentPink,
      ),
    ];

    final double cardWidth = isMicro
        ? maxWidth - 12
        : (maxWidth >= 960
            ? (maxWidth - 64) / 3
            : (maxWidth >= 600 ? (maxWidth - 52) / 2 : maxWidth - 40));

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: projects.map((_ProjectCardSpec p) {
        return SizedBox(
          width: cardWidth.clamp(100, 380),
          child: InkWell(
            onTap: () => onAction(StudioHomeAction.openEditor),
            borderRadius: BorderRadius.circular(14),
            child: StudioGlassPanel(
              padding: EdgeInsets.all(isMicro ? 8 : 12),
              child: Row(
                children: <Widget>[
                  Container(
                    width: isMicro ? 28 : 48,
                    height: isMicro ? 40 : 64,
                    decoration: BoxDecoration(
                      gradient: LinearGradient(
                        colors: <Color>[
                          p.accent.withValues(alpha: 0.45),
                          StudioTokens.cardElevated,
                        ],
                        begin: Alignment.topLeft,
                        end: Alignment.bottomRight,
                      ),
                      borderRadius: BorderRadius.circular(8),
                      border: Border.all(
                        color: p.accent.withValues(alpha: 0.5),
                      ),
                    ),
                    child: Icon(
                      Icons.play_circle_fill_rounded,
                      color: Colors.white.withValues(alpha: 0.9),
                      size: isMicro ? 16 : 24,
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
                            fontWeight: FontWeight.w700,
                            fontSize: isMicro ? 11 : 13,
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
                          StudioBadgePill(label: p.styleTag, accent: p.accent),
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

class _CreationCardSpec {
  const _CreationCardSpec({
    required this.title,
    required this.subtitle,
    required this.icon,
    required this.accent,
    required this.action,
  });

  final String title;
  final String subtitle;
  final IconData icon;
  final Color accent;
  final StudioHomeAction action;
}

class _ProjectCardSpec {
  const _ProjectCardSpec({
    required this.title,
    required this.meta,
    required this.styleTag,
    required this.accent,
  });

  final String title;
  final String meta;
  final String styleTag;
  final Color accent;
}
