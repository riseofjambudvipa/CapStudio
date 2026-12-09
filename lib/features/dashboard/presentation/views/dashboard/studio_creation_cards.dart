// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../../app/theme.dart';

/// Interactive creation cards powering CapStudio's unified project creation workflows:
/// - Generate Captions
/// - Localise MAX (AI Translation & Dubbing)
/// - Faceless Videos (Script + B-rolls + Captions)
/// - Talking Avatar (Portrait + TTS + Captions)
/// - Magic Clips (Podcast & Long Video Clipper)
/// - Studio toolbar: Brand Kits, AI Thumbnails, Demo Mode
class StudioCreationCards extends StatelessWidget {
  final VoidCallback onGenerateCaptions;
  final VoidCallback onLocaliseMax;
  final VoidCallback onFacelessVideos;
  final VoidCallback onTalkingAvatar;
  final VoidCallback onMagicClips;
  final VoidCallback onBrandKits;
  final VoidCallback onAiThumbnails;
  final VoidCallback onDemoMode;
  final VoidCallback? onOpenTools;
  final VoidCallback? onOpenIntegrations;

  const StudioCreationCards({
    super.key,
    required this.onGenerateCaptions,
    required this.onLocaliseMax,
    required this.onFacelessVideos,
    required this.onTalkingAvatar,
    required this.onMagicClips,
    required this.onBrandKits,
    required this.onAiThumbnails,
    required this.onDemoMode,
    this.onOpenTools,
    this.onOpenIntegrations,
  });

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        if (constraints.maxWidth < 280) {
          return FittedBox(
            fit: BoxFit.scaleDown,
            alignment: Alignment.centerLeft,
            child: SizedBox(
              width: 320,
              child: _buildContent(context, 320),
            ),
          );
        }
        return _buildContent(context, constraints.maxWidth);
      },
    );
  }

  Widget _buildContent(BuildContext context, double width) {
    final isNarrow = width < 750;
    final isMedium = width < 1100;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            SizedBox(
              width: double.infinity,
              child: Wrap(
                alignment: WrapAlignment.spaceBetween,
                crossAxisAlignment: WrapCrossAlignment.center,
                spacing: 8,
                runSpacing: 8,
                children: [
                  Text(
                    'CREATE NEW PROJECT',
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: FontWeight.w900,
                      letterSpacing: 1.2,
                      color: AppTheme.primaryText,
                    ),
                  ),
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    children: [
                      _buildPillAction(
                        icon: Icons.branding_watermark_outlined,
                        label: 'Brand Kits',
                        color: AppTheme.accentOrange,
                        onTap: onBrandKits,
                      ),
                      _buildPillAction(
                        icon: Icons.photo_filter_rounded,
                        label: 'AI Thumbnails',
                        color: AppTheme.accentLime,
                        onTap: onAiThumbnails,
                      ),
                      _buildPillAction(
                        icon: Icons.play_circle_outline_rounded,
                        label: 'Demo Mode',
                        color: AppTheme.accentCyan,
                        onTap: onDemoMode,
                      ),
                      if (onOpenTools != null)
                        _buildPillAction(
                          icon: Icons.auto_awesome_rounded,
                          label: '16 Tools',
                          color: AppTheme.accentOrange,
                          onTap: onOpenTools!,
                        ),
                      if (onOpenIntegrations != null)
                        _buildPillAction(
                          icon: Icons.hub_rounded,
                          label: 'API & MCP',
                          color: AppTheme.accentLime,
                          onTap: onOpenIntegrations!,
                        ),
                    ],
                  ),
                ],
              ),
            ),
            const SizedBox(height: 12),
            if (isNarrow)
              Column(
                children: [
                  _buildStudioCard(
                    title: 'Generate Captions',
                    subtitle: 'Transcribe and generate viral animated captions in one click',
                    icon: Icons.subtitles_rounded,
                    accentColor: AppTheme.accentOrange,
                    onTap: onGenerateCaptions,
                  ),
                  const SizedBox(height: 8),
                  _buildStudioCard(
                    title: 'Magic Clips',
                    subtitle: 'Automatically extract viral shorts from podcasts & long videos',
                    icon: Icons.auto_awesome_rounded,
                    accentColor: AppTheme.accentGreen,
                    badgeText: 'AI Clips',
                    onTap: onMagicClips,
                  ),
                  const SizedBox(height: 8),
                  _buildStudioCard(
                    title: 'Faceless Videos',
                    subtitle: 'Create engaging faceless videos from scripts & stock B-rolls',
                    icon: Icons.videocam_rounded,
                    accentColor: AppTheme.accentCyan,
                    badgeText: 'Beta',
                    onTap: onFacelessVideos,
                  ),
                  const SizedBox(height: 8),
                  _buildStudioCard(
                    title: 'Localise MAX',
                    subtitle: 'AI translation, natural voice & captions in 12+ languages',
                    icon: Icons.translate_rounded,
                    accentColor: AppTheme.accentOrange,
                    badgeText: 'Beta',
                    onTap: onLocaliseMax,
                  ),
                  const SizedBox(height: 8),
                  _buildStudioCard(
                    title: 'Talking Avatar',
                    subtitle: 'Animate portrait image with TTS and synced captions',
                    icon: Icons.record_voice_over_rounded,
                    accentColor: AppTheme.accentPink,
                    badgeText: 'Beta',
                    onTap: onTalkingAvatar,
                  ),
                ],
              )
            else if (isMedium)
              Column(
                children: [
                  Row(
                    children: [
                      Expanded(
                        child: _buildStudioCard(
                          title: 'Generate Captions',
                          subtitle: 'Transcribe & generate viral captions',
                          icon: Icons.subtitles_rounded,
                          accentColor: AppTheme.accentOrange,
                          onTap: onGenerateCaptions,
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: _buildStudioCard(
                          title: 'Magic Clips',
                          subtitle: 'Viral shorts from podcasts & videos',
                          icon: Icons.auto_awesome_rounded,
                          accentColor: AppTheme.accentGreen,
                          badgeText: 'AI Clips',
                          onTap: onMagicClips,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  Row(
                    children: [
                      Expanded(
                        child: _buildStudioCard(
                          title: 'Faceless Videos',
                          subtitle: 'Engaging videos from prompts & B-rolls',
                          icon: Icons.videocam_rounded,
                          accentColor: AppTheme.accentCyan,
                          badgeText: 'Beta',
                          onTap: onFacelessVideos,
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: _buildStudioCard(
                          title: 'Localise MAX',
                          subtitle: 'AI translation & dubbing in 12+ langs',
                          icon: Icons.translate_rounded,
                          accentColor: AppTheme.accentOrange,
                          badgeText: 'Beta',
                          onTap: onLocaliseMax,
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: _buildStudioCard(
                          title: 'Talking Avatar',
                          subtitle: 'Animate portrait with TTS voice',
                          icon: Icons.record_voice_over_rounded,
                          accentColor: AppTheme.accentPink,
                          badgeText: 'Beta',
                          onTap: onTalkingAvatar,
                        ),
                      ),
                    ],
                  ),
                ],
              )
            else
              Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(
                    child: _buildStudioCard(
                      title: 'Generate Captions',
                      subtitle: 'Auto transcribe & animated captions',
                      icon: Icons.subtitles_rounded,
                      accentColor: AppTheme.accentOrange,
                      onTap: onGenerateCaptions,
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: _buildStudioCard(
                      title: 'Magic Clips',
                      subtitle: 'Extract viral shorts from podcasts',
                      icon: Icons.auto_awesome_rounded,
                      accentColor: AppTheme.accentGreen,
                      badgeText: 'AI Clips',
                      onTap: onMagicClips,
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: _buildStudioCard(
                      title: 'Faceless Videos',
                      subtitle: 'AI prompts to B-roll videos',
                      icon: Icons.videocam_rounded,
                      accentColor: AppTheme.accentCyan,
                      badgeText: 'Beta',
                      onTap: onFacelessVideos,
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: _buildStudioCard(
                      title: 'Localise MAX',
                      subtitle: 'Multilingual dubbing & subtitles',
                      icon: Icons.translate_rounded,
                      accentColor: AppTheme.accentOrange,
                      badgeText: 'Beta',
                      onTap: onLocaliseMax,
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: _buildStudioCard(
                      title: 'Talking Avatar',
                      subtitle: 'Animate portrait image with TTS',
                      icon: Icons.record_voice_over_rounded,
                      accentColor: AppTheme.accentPink,
                      badgeText: 'Beta',
                      onTap: onTalkingAvatar,
                    ),
                  ),
                ],
              ),
          ],
        );
  }

  Widget _buildPillAction({
    required IconData icon,
    required String label,
    required Color color,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
        decoration: BoxDecoration(
          color: color.withValues(alpha: 0.1),
          borderRadius: BorderRadius.circular(6),
          border: Border.all(color: color.withValues(alpha: 0.3)),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(icon, size: 13, color: color),
            const SizedBox(width: 4),
            Text(
              label,
              style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.bold, color: color),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildStudioCard({
    required String title,
    required String subtitle,
    required IconData icon,
    required Color accentColor,
    String? badgeText,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(10),
      child: Container(
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(
          color: AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(10),
          border: Border.all(color: AppTheme.borderGlass),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisSize: MainAxisSize.min,
          children: [
            Row(
              children: [
                Container(
                  width: 32,
                  height: 32,
                  decoration: BoxDecoration(
                    color: accentColor.withValues(alpha: 0.15),
                    borderRadius: BorderRadius.circular(7),
                  ),
                  child: Center(
                    child: Icon(icon, size: 17, color: accentColor),
                  ),
                ),
                const Spacer(),
                if (badgeText != null)
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: accentColor.withValues(alpha: 0.2),
                      borderRadius: BorderRadius.circular(4),
                    ),
                    child: Text(
                      badgeText,
                      style: TextStyle(
                        fontSize: 9,
                        fontWeight: FontWeight.w900,
                        color: accentColor,
                      ),
                    ),
                  ),
                const SizedBox(width: 4),
                Icon(Icons.arrow_forward_rounded, size: 14, color: AppTheme.secondaryText),
              ],
            ),
            const SizedBox(height: 10),
            Text(
              title,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
            const SizedBox(height: 4),
            Text(
              subtitle,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11, color: AppTheme.secondaryText, height: 1.3),
            ),
          ],
        ),
      ),
    );
  }
}
