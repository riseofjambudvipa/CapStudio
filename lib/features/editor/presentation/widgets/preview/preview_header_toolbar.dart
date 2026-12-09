// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../../../../../app/theme.dart';
import '../../../../../core/database/schemas/project.dart';

/// Top Action Toolbar rendered directly above the video preview card.
/// Hosts quick access to AI Tools, Audio popover, Thumbnail menu, Timeline toggle,
/// and video color grading / brand tools.
class PreviewHeaderToolbar extends StatelessWidget {
  final Project? project;
  final VoidCallback? onOpenAiTools;
  final VoidCallback onOpenAudioStudio;
  final bool isCleanAudio;
  final ValueChanged<bool> onToggleCleanAudio;
  final double volume;
  final ValueChanged<double> onVolumeChanged;
  final bool isTimelineActive;
  final VoidCallback onToggleTimeline;
  final double brightness;
  final double contrast;
  final double saturation;
  final double temperature;
  final void Function(double b, double c, double s, double t) onColorsChanged;
  final VoidCallback onSelectThumbnailFromVideo;
  final VoidCallback onUploadThumbnail;
  final VoidCallback onCreateAiThumbnail;
  final VoidCallback onAddBrandLogo;
  final VoidCallback onAddBrandText;

  const PreviewHeaderToolbar({
    super.key,
    required this.project,
    this.onOpenAiTools,
    required this.onOpenAudioStudio,
    required this.isCleanAudio,
    required this.onToggleCleanAudio,
    required this.volume,
    required this.onVolumeChanged,
    required this.isTimelineActive,
    required this.onToggleTimeline,
    required this.brightness,
    required this.contrast,
    required this.saturation,
    required this.temperature,
    required this.onColorsChanged,
    required this.onSelectThumbnailFromVideo,
    required this.onUploadThumbnail,
    required this.onCreateAiThumbnail,
    required this.onAddBrandLogo,
    required this.onAddBrandText,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      height: 48,
      padding: const EdgeInsets.symmetric(horizontal: 10),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated.withValues(alpha: 0.25),
        border: Border(
          bottom: BorderSide(
            color: AppTheme.borderGlass,
            width: 1,
          ),
        ),
      ),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: [
            // 1. Timeline Drawer Toggle Pill (First item)
            _buildHeaderChip(
              icon: Icons.view_timeline_outlined,
              label: 'Timeline',
              isActive: isTimelineActive,
              onTap: onToggleTimeline,
            ),
            const SizedBox(width: 6),

            // 2. Audio Pill with popover
            Builder(
              builder: (ctx) => _buildHeaderChip(
                icon: Icons.music_note_rounded,
                label: 'Audio',
                onTap: () => _showAudioPopover(ctx),
              ),
            ),
            const SizedBox(width: 6),

            // 3. Thumbnail Pill with popup menu
            Builder(
              builder: (ctx) => _buildHeaderChip(
                icon: Icons.image_outlined,
                label: 'Thumbnail',
                onTap: () => _showThumbnailMenu(ctx),
              ),
            ),
            const SizedBox(width: 6),

            // 4. More Options (...) Menu
            Builder(
              builder: (ctx) => _buildMoreOptionsButton(ctx),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildHeaderChip({
    required IconData icon,
    required String label,
    VoidCallback? onTap,
    bool isAccent = false,
    bool isActive = false,
  }) {
    final peachBg = AppTheme.isDark
        ? AppTheme.accentOrange.withValues(alpha: 0.15)
        : const Color(0xFFFFF7ED);
    final peachBorder = AppTheme.isDark
        ? AppTheme.accentOrange.withValues(alpha: 0.3)
        : const Color(0xFFFFEDD5);
    final orangeText = AppTheme.isDark ? AppTheme.accentOrange : const Color(0xFFF97316);

    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(16),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
        decoration: BoxDecoration(
          color: isActive
              ? AppTheme.accentOrange.withValues(alpha: 0.2)
              : (isAccent ? peachBg : AppTheme.cardBgElevated),
          borderRadius: BorderRadius.circular(16),
          border: Border.all(
            color: isActive
                ? AppTheme.accentOrange
                : (isAccent ? peachBorder : AppTheme.borderGlass),
            width: isActive ? 1.5 : 1.0,
          ),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(
              icon,
              size: 13,
              color: isActive
                  ? AppTheme.accentOrange
                  : (isAccent ? orangeText : AppTheme.secondaryText),
            ),
            const SizedBox(width: 5),
            Text(
              label,
              style: TextStyle(
                fontSize: 11.5,
                fontWeight: (isActive || isAccent) ? FontWeight.w600 : FontWeight.w500,
                color: isActive
                    ? AppTheme.accentOrange
                    : (isAccent ? orangeText : AppTheme.secondaryText),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildMoreOptionsButton(BuildContext context) {
    return InkWell(
      onTap: () => _showMoreOptionsMenu(context),
      borderRadius: BorderRadius.circular(16),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
        decoration: BoxDecoration(
          color: AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(16),
          border: Border.all(color: AppTheme.borderGlass),
        ),
        child: Icon(Icons.more_horiz, size: 14, color: AppTheme.secondaryText),
      ),
    );
  }

  // --- AUDIO POPOVER ---
  void _showAudioPopover(BuildContext context) {
    final renderBox = context.findRenderObject() as RenderBox?;
    final offset = renderBox?.localToGlobal(Offset.zero) ?? const Offset(200, 100);
    bool curCleanAudio = isCleanAudio;
    double curVolume = volume.clamp(0.0, 1.0);

    showDialog<void>(
      context: context,
      barrierColor: Colors.transparent,
      builder: (dialogCtx) {
        return StatefulBuilder(
          builder: (builderCtx, setDialogState) {
            return Stack(
              children: [
                Positioned(
                  left: offset.dx.clamp(16.0, math.max(16.0, MediaQuery.of(context).size.width - 260.0)),
                  top: offset.dy + 36,
                  child: Material(
                    color: Colors.transparent,
                    child: Container(
                      width: 240,
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: AppTheme.cardBgElevated,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(color: AppTheme.borderGlass),
                        boxShadow: [
                          BoxShadow(
                            color: Colors.black.withValues(alpha: 0.35),
                            blurRadius: 16,
                            offset: const Offset(0, 4),
                          ),
                        ],
                      ),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          // 1. Clean Audio row
                          Row(
                            children: [
                              Icon(Icons.auto_awesome, size: 14, color: AppTheme.accentOrange),
                              const SizedBox(width: 6),
                              Expanded(
                                child: Text(
                                  'Clean Audio',
                                  style: TextStyle(
                                    fontSize: 12,
                                    fontWeight: FontWeight.w600,
                                    color: AppTheme.primaryText,
                                  ),
                                ),
                              ),
                              Transform.scale(
                                scale: 0.75,
                                child: Switch(
                                  value: curCleanAudio,
                                  activeTrackColor: AppTheme.accentOrange.withValues(alpha: 0.5),
                                  activeThumbColor: AppTheme.accentOrange,
                                  onChanged: (val) {
                                    setDialogState(() => curCleanAudio = val);
                                    onToggleCleanAudio(val);
                                  },
                                ),
                              ),
                            ],
                          ),
                          const Divider(height: 12),

                          // 2. Video Volume
                          Text(
                            'Video',
                            style: TextStyle(
                              fontSize: 10,
                              fontWeight: FontWeight.bold,
                              color: AppTheme.mutedText,
                              letterSpacing: 0.5,
                            ),
                          ),
                          const SizedBox(height: 4),
                          Row(
                            children: [
                              Icon(Icons.volume_up_outlined, size: 14, color: AppTheme.secondaryText),
                              const SizedBox(width: 6),
                              Text(
                                'Volume',
                                style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText),
                              ),
                              const Spacer(),
                              Text(
                                curVolume <= 0.0 ? '-∞ dB' : (curVolume == 1.0 ? '0 dB' : '${(20 * math.log(curVolume) / math.ln10).clamp(-40.0, 6.0).round()} dB'),
                                style: TextStyle(
                                  fontSize: 11,
                                  fontWeight: FontWeight.bold,
                                  color: AppTheme.secondaryText,
                                ),
                              ),
                            ],
                          ),
                          SliderTheme(
                            data: SliderTheme.of(context).copyWith(
                              trackHeight: 2,
                              thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5),
                              activeTrackColor: AppTheme.accentOrange,
                              inactiveTrackColor: AppTheme.surfaceDim,
                              thumbColor: AppTheme.accentOrange,
                              overlayShape: SliderComponentShape.noOverlay,
                            ),
                            child: Slider(
                              value: curVolume,
                              onChanged: (v) {
                                setDialogState(() => curVolume = v);
                                onVolumeChanged(v);
                              },
                            ),
                          ),
                          const Divider(height: 12),

                          // 3. Add Music Action
                          InkWell(
                            onTap: () {
                              Navigator.pop(dialogCtx);
                              onOpenAudioStudio();
                            },
                            borderRadius: BorderRadius.circular(8),
                            child: Padding(
                              padding: const EdgeInsets.symmetric(vertical: 6, horizontal: 4),
                              child: Row(
                                children: [
                                  Icon(Icons.add, size: 15, color: AppTheme.accentOrange),
                                  const SizedBox(width: 6),
                                  Text(
                                    'Add Music',
                                    style: TextStyle(
                                      fontSize: 12,
                                      fontWeight: FontWeight.w600,
                                      color: AppTheme.accentOrange,
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // --- THUMBNAIL MENU ---
  void _showThumbnailMenu(BuildContext context) {
    final renderBox = context.findRenderObject() as RenderBox?;
    final offset = renderBox?.localToGlobal(Offset.zero) ?? const Offset(260, 100);

    showMenu<String>(
      context: context,
      position: RelativeRect.fromLTRB(offset.dx, offset.dy + 36, offset.dx + 40, offset.dy + 76),
      color: AppTheme.cardBgElevated,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(10),
        side: BorderSide(color: AppTheme.borderGlass),
      ),
      items: [
        PopupMenuItem<String>(
          value: 'create',
          height: 36,
          child: Row(
            children: [
              Icon(Icons.auto_awesome, size: 14, color: AppTheme.accentOrange),
              const SizedBox(width: 8),
              Expanded(
                child: Text('Create Thumbnail', style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1.5),
                decoration: BoxDecoration(
                  color: const Color(0xFF18181B),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: const Text('new', style: TextStyle(fontSize: 9.5, color: Colors.white, fontWeight: FontWeight.bold)),
              ),
            ],
          ),
        ),
        PopupMenuItem<String>(
          value: 'upload',
          height: 36,
          child: Row(
            children: [
              Icon(Icons.image_outlined, size: 14, color: AppTheme.primaryText),
              const SizedBox(width: 8),
              Text('Upload Image', style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
            ],
          ),
        ),
        PopupMenuItem<String>(
          value: 'select',
          height: 36,
          child: Row(
            children: [
              Icon(Icons.movie_creation_outlined, size: 14, color: AppTheme.primaryText),
              const SizedBox(width: 8),
              Text('Select from Video', style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
            ],
          ),
        ),
      ],
    ).then((val) {
      if (val == 'create') onCreateAiThumbnail();
      if (val == 'upload') onUploadThumbnail();
      if (val == 'select') onSelectThumbnailFromVideo();
    });
  }

  // --- MORE OPTIONS MENU ---
  void _showMoreOptionsMenu(BuildContext context) {
    final renderBox = context.findRenderObject() as RenderBox?;
    final offset = renderBox?.localToGlobal(Offset.zero) ?? const Offset(320, 100);

    showMenu<String>(
      context: context,
      position: RelativeRect.fromLTRB(offset.dx, offset.dy + 36, offset.dx + 40, offset.dy + 76),
      color: AppTheme.cardBgElevated,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(10),
        side: BorderSide(color: AppTheme.borderGlass),
      ),
      items: [
        PopupMenuItem<String>(
          value: 'colors',
          height: 36,
          child: Row(
            children: [
              Icon(Icons.brightness_medium, size: 14, color: AppTheme.primaryText),
              const SizedBox(width: 8),
              Text('Colors', style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
            ],
          ),
        ),
        PopupMenuItem<String>(
          value: 'brand',
          height: 36,
          child: Row(
            children: [
              Icon(Icons.storefront_outlined, size: 14, color: AppTheme.accentOrange),
              const SizedBox(width: 8),
              Expanded(
                child: Text('Brand', style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
              ),
              Icon(Icons.chevron_right, size: 14, color: AppTheme.mutedText),
            ],
          ),
        ),
      ],
    ).then((val) {
      if (!context.mounted) return;
      if (val == 'colors') {
        _showColorsAdjustmentDialog(context);
      } else if (val == 'brand') {
        _showBrandSubmenu(context, offset);
      }
    });
  }

  // --- BRAND SUBMENU ---
  void _showBrandSubmenu(BuildContext context, Offset offset) {
    showMenu<String>(
      context: context,
      position: RelativeRect.fromLTRB(offset.dx + 60, offset.dy + 72, offset.dx + 100, offset.dy + 112),
      color: AppTheme.cardBgElevated,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(10),
        side: BorderSide(color: AppTheme.borderGlass),
      ),
      items: [
        PopupMenuItem<String>(
          value: 'add_image',
          height: 36,
          child: Row(
            children: [
              Icon(Icons.image_outlined, size: 14, color: AppTheme.primaryText),
              const SizedBox(width: 8),
              Text('Add Image', style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
            ],
          ),
        ),
        PopupMenuItem<String>(
          value: 'add_text',
          height: 36,
          child: Row(
            children: [
              Icon(Icons.text_fields, size: 14, color: AppTheme.primaryText),
              const SizedBox(width: 8),
              Text('Add Text', style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
            ],
          ),
        ),
      ],
    ).then((val) {
      if (val == 'add_image') onAddBrandLogo();
      if (val == 'add_text') onAddBrandText();
    });
  }

  // --- COLORS ADJUSTMENT DIALOG ---
  void _showColorsAdjustmentDialog(BuildContext context) {
    double curB = brightness;
    double curC = contrast;
    double curS = saturation;
    double curT = temperature;

    showDialog<void>(
      context: context,
      barrierColor: Colors.black26,
      builder: (dialogCtx) {
        return StatefulBuilder(
          builder: (builderCtx, setDialogState) {
            return Center(
              child: Material(
                color: Colors.transparent,
                child: Container(
                  width: 300,
                  padding: const EdgeInsets.all(16),
                  decoration: BoxDecoration(
                    color: AppTheme.cardBgElevated,
                    borderRadius: BorderRadius.circular(14),
                    border: Border.all(color: AppTheme.borderGlass),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withValues(alpha: 0.35),
                        blurRadius: 20,
                        offset: const Offset(0, 6),
                      ),
                    ],
                  ),
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      // Header
                      Row(
                        children: [
                          Text(
                            'Colors',
                            style: TextStyle(
                              fontSize: 14,
                              fontWeight: FontWeight.bold,
                              color: AppTheme.primaryText,
                            ),
                          ),
                          const Spacer(),
                          InkWell(
                            onTap: () => Navigator.pop(dialogCtx),
                            borderRadius: BorderRadius.circular(12),
                            child: Padding(
                              padding: const EdgeInsets.all(4.0),
                              child: Icon(Icons.close, size: 16, color: AppTheme.mutedText),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 14),

                      // Brightness
                      _buildColorSlider(
                        context: builderCtx,
                        icon: Icons.wb_sunny_outlined,
                        label: 'Brightness',
                        value: curB,
                        onChanged: (v) {
                          setDialogState(() => curB = v);
                          onColorsChanged(curB, curC, curS, curT);
                        },
                      ),
                      const SizedBox(height: 10),

                      // Contrast
                      _buildColorSlider(
                        context: builderCtx,
                        icon: Icons.brightness_medium,
                        label: 'Contrast',
                        value: curC,
                        onChanged: (v) {
                          setDialogState(() => curC = v);
                          onColorsChanged(curB, curC, curS, curT);
                        },
                      ),
                      const SizedBox(height: 10),

                      // Saturation
                      _buildColorSlider(
                        context: builderCtx,
                        icon: Icons.water_drop_outlined,
                        label: 'Saturation',
                        value: curS,
                        onChanged: (v) {
                          setDialogState(() => curS = v);
                          onColorsChanged(curB, curC, curS, curT);
                        },
                      ),
                      const SizedBox(height: 10),

                      // Temperature
                      _buildColorSlider(
                        context: builderCtx,
                        icon: Icons.thermostat_outlined,
                        label: 'Temperature',
                        value: curT,
                        onChanged: (v) {
                          setDialogState(() => curT = v);
                          onColorsChanged(curB, curC, curS, curT);
                        },
                      ),
                      const SizedBox(height: 16),

                      // Reset Button
                      Center(
                        child: OutlinedButton(
                          onPressed: () {
                            setDialogState(() {
                              curB = 1.0;
                              curC = 1.0;
                              curS = 1.0;
                              curT = 1.0;
                            });
                            onColorsChanged(1.0, 1.0, 1.0, 1.0);
                          },
                          style: OutlinedButton.styleFrom(
                            side: BorderSide(color: AppTheme.borderGlass),
                            padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 8),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                          ),
                          child: Text(
                            'Reset',
                            style: TextStyle(
                              fontSize: 12,
                              fontWeight: FontWeight.w600,
                              color: AppTheme.secondaryText,
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            );
          },
        );
      },
    );
  }

  Widget _buildColorSlider({
    required BuildContext context,
    required IconData icon,
    required String label,
    required double value,
    required ValueChanged<double> onChanged,
  }) {
    final pct = (value * 100).round();
    return Column(
      children: [
        Row(
          children: [
            Icon(icon, size: 14, color: AppTheme.secondaryText),
            const SizedBox(width: 8),
            Text(label, style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText)),
            const Spacer(),
            Text(
              '$pct %',
              style: TextStyle(
                fontSize: 11,
                fontWeight: FontWeight.bold,
                color: AppTheme.secondaryText,
              ),
            ),
          ],
        ),
        SliderTheme(
          data: SliderTheme.of(context).copyWith(
            trackHeight: 2,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5),
            overlayShape: SliderComponentShape.noOverlay,
            activeTrackColor: AppTheme.accentOrange,
            inactiveTrackColor: AppTheme.surfaceDim,
            thumbColor: AppTheme.accentOrange,
          ),
          child: Slider(
            value: value.clamp(0.0, 2.0),
            min: 0.0,
            max: 2.0,
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
