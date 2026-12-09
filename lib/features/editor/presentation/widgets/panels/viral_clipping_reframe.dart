part of 'viral_clipping_panel.dart';

// ─────────────────────────────────────────────────────────────────────────────
// Reframe Section (Extension on _ViralClippingPanelState)
// ─────────────────────────────────────────────────────────────────────────────

extension _ViralClippingReframe on _ViralClippingPanelState {
  Widget _buildReframingSection(AppLocalizations? l10n, Project project, bool isVertical) {
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBg.withValues(alpha: 0.4),
        borderRadius: 12,
        borderOpacity: 0.08,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Flexible(
                child: Text(
                  l10n?.viralReframeTitle ?? '1. VERTICAL 9:16 REFRAME',
                  style: TextStyle(
                    fontSize: 12,
                    fontWeight: FontWeight.w900,
                    letterSpacing: 0.5,
                    color: AppTheme.accentOrange,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: 8),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(
                  color: isVertical
                      ? AppTheme.accentGreen.withValues(alpha: 0.2)
                      : AppTheme.accentOrange.withValues(alpha: 0.2),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text(
                  isVertical
                      ? (l10n?.badge916Vertical ?? '9:16 VERTICAL')
                      : (l10n?.badge169Landscape ?? '16:9 LANDSCAPE'),
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.bold,
                    color: isVertical ? AppTheme.accentGreen : AppTheme.accentOrange,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Text(
            l10n?.reframeTargetCanvas ??
                'Target canvas: 1080 × 1920 (TikTok, YouTube Shorts, Instagram Reels)',
            style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 12),
          Text(
            l10n?.reframeModeLabel ?? 'Reframe Mode:',
            style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
          ),
          const SizedBox(height: 8),
          _buildModeTile(
            mode: AspectConversionMode.blurPillarbox,
            title: l10n?.reframeModeBlurPillarbox ?? 'Blur Pillarbox (Recommended)',
            description: l10n?.reframeModeBlurPillarboxDesc ??
                'Scales & blurs video in the background to fill 9:16, keeping the centered video crisp.',
            icon: Icons.blur_on,
          ),
          const SizedBox(height: 6),
          _buildModeTile(
            mode: AspectConversionMode.centerCrop,
            title: l10n?.reframeModeCenterCrop ?? 'Center Smart Crop',
            description: l10n?.reframeModeCenterCropDesc ??
                'Fills the full 9:16 screen by cropping the left and right edges.',
            icon: Icons.crop_portrait,
          ),
          const SizedBox(height: 6),
          _buildModeTile(
            mode: AspectConversionMode.splitScreen,
            title: l10n?.reframeModeSplitScreen ?? 'Split Screen / Dual Layer',
            description: l10n?.reframeModeSplitScreenDesc ??
                'Stacks two video windows vertically (ideal for reactions and podcast dialogue).',
            icon: Icons.view_agenda_outlined,
          ),
          const SizedBox(height: 6),
          _buildModeTile(
            mode: AspectConversionMode.smartFaceTrack,
            title: 'AI Smart Face Track',
            description:
                'Intelligent rule-of-thirds upper-body focal framing. Keeps the speaker face and eyes perfectly framed in 9:16.',
            icon: Icons.face_retouching_natural_rounded,
          ),
          const SizedBox(height: 12),
          SizedBox(
            width: double.infinity,
            child: ElevatedButton.icon(
              icon: const Icon(Icons.aspect_ratio, size: 16),
              label: Text(
                isVertical
                    ? (l10n?.btnResetTo169 ?? 'CURRENTLY 9:16 (RESET TO 16:9)')
                    : (l10n?.btnSetCanvas916 ?? 'SET PROJECT CANVAS TO 9:16'),
                style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold),
              ),
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.accentOrange,
                foregroundColor: AppTheme.onAccentText,
                padding: const EdgeInsets.symmetric(vertical: 10),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
              ),
              onPressed: () {
                if (isVertical) {
                  ref.read(editorProvider.notifier).updateDimensions(1920, 1080);
                } else {
                  ref.read(editorProvider.notifier).updateDimensions(1080, 1920);
                }
              },
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildModeTile({
    required AspectConversionMode mode,
    required String title,
    required String description,
    required IconData icon,
  }) {
    final isSelected = _conversionMode == mode;
    return InkWell(
      onTap: () => _setConversionMode(mode),
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.all(10),
        decoration: BoxDecoration(
          color: isSelected
              ? AppTheme.accentOrange.withValues(alpha: 0.12)
              : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(8),
          border: Border.all(
            color: isSelected
                ? AppTheme.accentOrange.withValues(alpha: 0.5)
                : AppTheme.borderGlass,
            width: 1,
          ),
        ),
        child: Row(
          children: [
            Icon(icon, size: 20, color: isSelected ? AppTheme.accentOrange : AppTheme.mutedText),
            const SizedBox(width: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    style: TextStyle(
                      fontSize: 12,
                      fontWeight: FontWeight.bold,
                      color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(description, style: TextStyle(fontSize: 10, color: AppTheme.secondaryText)),
                ],
              ),
            ),
            if (isSelected) Icon(Icons.check_circle, size: 16, color: AppTheme.accentOrange),
          ],
        ),
      ),
    );
  }
}
