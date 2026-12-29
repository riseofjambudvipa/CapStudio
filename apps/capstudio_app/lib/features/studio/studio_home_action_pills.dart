// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'studio_home_dashboard.dart';

/// Clean-room v1.0 Home 5 Quick-Action Pills bar with optional legacy/tour chips.
class StudioHomeActionPills extends StatelessWidget {
  const StudioHomeActionPills({
    super.key,
    this.isMicro = false,
    this.onAction,
    this.onOpenBrandKits,
    this.onOpenAiThumbnails,
    this.onDemoMode,
    this.onOpen16Tools,
    this.onOpenApiMcp,
    this.onStartTour,
  });

  final bool isMicro;
  final ValueChanged<StudioHomeAction>? onAction;
  final VoidCallback? onOpenBrandKits;
  final VoidCallback? onOpenAiThumbnails;
  final VoidCallback? onDemoMode;
  final VoidCallback? onOpen16Tools;
  final VoidCallback? onOpenApiMcp;
  final VoidCallback? onStartTour;

  static const Color _emeraldAccent = Color(0xFF10B981);
  static const Color _orangeAccent = Color(0xFFF97316);
  static const Color _greenAccent = Color(0xFF22C55E);

  @override
  Widget build(BuildContext context) {
    final List<_QuickPillSpec> pills = <_QuickPillSpec>[
      _QuickPillSpec(const Key('home_pill_brand_kits'), isMicro ? 'Kits' : 'Brand Kits', Icons.palette_outlined, StudioTokens.accentAmber, onOpenBrandKits ?? () => onAction?.call(StudioHomeAction.openPacks)),
      _QuickPillSpec(const Key('home_pill_ai_thumbnails'), isMicro ? 'Thumbs' : 'AI Thumbnails', Icons.image_outlined, _emeraldAccent, onOpenAiThumbnails ?? () => onAction?.call(StudioHomeAction.openAiTools)),
      _QuickPillSpec(const Key('home_pill_demo_mode'), isMicro ? 'Demo' : 'Demo Mode', Icons.play_circle_outline_rounded, StudioTokens.accentCyan, onDemoMode ?? () => onAction?.call(StudioHomeAction.openEditor)),
      _QuickPillSpec(const Key('home_pill_16_tools'), '16 Tools', Icons.auto_awesome_rounded, _orangeAccent, onOpen16Tools ?? () => onAction?.call(StudioHomeAction.openAiTools)),
      _QuickPillSpec(const Key('home_pill_api_mcp'), isMicro ? 'API' : 'API & MCP', Icons.hub_outlined, _greenAccent, onOpenApiMcp ?? () => onAction?.call(StudioHomeAction.openPacks)),
      if (onAction != null) ...<_QuickPillSpec>[
        _QuickPillSpec(const ValueKey<String>('home_action_openPacks'), isMicro ? 'Packs' : 'Packs & Kits', Icons.widgets_outlined, StudioTokens.accentAmber, () => onAction!(StudioHomeAction.openPacks)),
        _QuickPillSpec(const ValueKey<String>('home_action_openExport'), isMicro ? 'Export' : 'Export 4K', Icons.ios_share_rounded, StudioTokens.accentMint, () => onAction!(StudioHomeAction.openExport)),
      ],
      if (onStartTour != null && !isMicro)
        _QuickPillSpec(const ValueKey<String>('home_onboarding_tour_btn'), 'Setup Tour', Icons.rocket_launch_outlined, StudioTokens.accentCyan, onStartTour!),
    ];

    final StudioGlassTheme g = StudioGlassTheme.of(context);
    return Wrap(
      spacing: 5,
      runSpacing: 5,
      children: pills.map((_QuickPillSpec spec) => _buildPill(g, spec)).toList(growable: false),
    );
  }

  Widget _buildPill(StudioGlassTheme g, _QuickPillSpec spec) {
    final Color fg = g.isLight ? ensureLightContrast(spec.accent, g.windowSurface) : spec.accent;
    return Semantics(
      button: true,
      label: spec.label,
      child: InkWell(
        key: spec.key,
        onTap: spec.onTap,
        borderRadius: BorderRadius.circular(7),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: isMicro ? 5 : 9, vertical: 4.5),
          decoration: BoxDecoration(
            color: fg.withValues(alpha: g.isLight ? 0.10 : 0.12),
            borderRadius: BorderRadius.circular(7),
            border: Border.all(color: fg.withValues(alpha: 0.38), width: 0.8),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Icon(spec.icon, size: isMicro ? 11 : 12.5, color: fg),
              SizedBox(width: isMicro ? 3 : 5),
              Flexible(
                child: Text(
                  spec.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: fg, fontSize: isMicro ? 9 : 10.5, fontWeight: FontWeight.w700),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _QuickPillSpec {
  const _QuickPillSpec(this.key, this.label, this.icon, this.accent, this.onTap);
  final Key key;
  final String label;
  final IconData icon;
  final Color accent;
  final VoidCallback onTap;
}
