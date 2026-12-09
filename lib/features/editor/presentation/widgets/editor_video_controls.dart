import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import '../../../../app/theme.dart';
import '../../../../core/utils/time_format_utils.dart';
import '../../../../core/database/schemas/project.dart';
import '../../../../core/utils/platform_utils.dart';
import 'safe_zone_overlay.dart';

class EditorVideoControls extends StatelessWidget {
  final Project project;
  final double currentTime;
  final bool isPlaying;
  final double volume;
  final bool isMuted;
  final double playbackRate;
  final bool isFullscreen;
  final SafeZonePlatform safeZoneGuide;
  final double? currentAspectRatio;
  final ValueChanged<double>? onAspectRatioChanged;
  final VoidCallback onTogglePlayback;
  final ValueChanged<double> onSeek;
  final ValueChanged<double> onSeekEnd;
  final VoidCallback onToggleMute;
  final ValueChanged<double> onSetVolume;
  final ValueChanged<double> onPlaybackRateChanged;
  final VoidCallback onToggleFullscreen;
  final ValueChanged<SafeZonePlatform>? onSafeZoneChanged;
  final bool isProxyActive;
  final bool isGeneratingProxy;
  final double proxyProgress;
  final VoidCallback? onToggleProxy;
  final bool isCaptionsVisible;
  final VoidCallback? onToggleCaptionsVisible;
  final BoxFit videoFit;
  final ValueChanged<BoxFit>? onVideoFitChanged;
  final VoidCallback? onReplaceVideo;
  final VoidCallback? onCropVideo;

  const EditorVideoControls({
    super.key,
    required this.project,
    required this.currentTime,
    required this.isPlaying,
    required this.volume,
    required this.isMuted,
    required this.playbackRate,
    required this.isFullscreen,
    this.safeZoneGuide = SafeZonePlatform.none,
    this.currentAspectRatio,
    this.onAspectRatioChanged,
    this.isProxyActive = false,
    this.isGeneratingProxy = false,
    this.proxyProgress = 0.0,
    this.onToggleProxy,
    this.isCaptionsVisible = true,
    this.onToggleCaptionsVisible,
    this.videoFit = BoxFit.cover,
    this.onVideoFitChanged,
    this.onReplaceVideo,
    this.onCropVideo,
    required this.onTogglePlayback,
    required this.onSeek,
    required this.onSeekEnd,
    required this.onToggleMute,
    required this.onSetVolume,
    required this.onPlaybackRateChanged,
    required this.onToggleFullscreen,
    this.onSafeZoneChanged,
  });

  String _formatAspectRatioLabel(double ratio) {
    if ((ratio - 9 / 16).abs() < 0.05) return '9:16';
    if ((ratio - 16 / 9).abs() < 0.05) return '16:9';
    if ((ratio - 1.0).abs() < 0.05) return '1:1';
    if ((ratio - 4 / 5).abs() < 0.05) return '4:5';
    return ratio.toStringAsFixed(2);
  }

  void _showDisplayDialog(BuildContext context) {
    bool localCaptionsVisible = isCaptionsVisible;
    SafeZonePlatform localSafeZone = safeZoneGuide;
    showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.2),
      builder: (ctx) {
        return StatefulBuilder(
          builder: (ctx, setDialogState) {
            return Dialog(
              backgroundColor: Colors.transparent,
              elevation: 0,
              alignment: Alignment.bottomCenter,
              insetPadding: const EdgeInsets.only(bottom: 56, right: 24),
              child: Container(
                width: 260,
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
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
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(
                          'Display Options',
                          style: TextStyle(
                            fontSize: 12,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.primaryText,
                          ),
                        ),
                        InkWell(
                          onTap: () => Navigator.of(ctx).pop(),
                          borderRadius: BorderRadius.circular(12),
                          child: Icon(Icons.close, size: 16, color: AppTheme.secondaryText),
                        ),
                      ],
                    ),
                    const SizedBox(height: 10),
                    Divider(color: AppTheme.dividerColor, height: 1),
                    const SizedBox(height: 10),

                    // 1. Captions Toggle
                    Row(
                      children: [
                        Icon(Icons.subtitles_outlined, size: 15, color: AppTheme.secondaryText),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            'Subtitles / Captions',
                            style: TextStyle(
                              fontSize: 12,
                              color: AppTheme.primaryText,
                            ),
                          ),
                        ),
                        SizedBox(
                          height: 24,
                          child: Transform.scale(
                            scale: 0.75,
                            child: Switch(
                              value: localCaptionsVisible,
                              activeTrackColor: AppTheme.accentOrange.withValues(alpha: 0.5),
                              activeThumbColor: AppTheme.accentOrange,
                              onChanged: (val) {
                                onToggleCaptionsVisible?.call();
                                setDialogState(() => localCaptionsVisible = val);
                              },
                            ),
                          ),
                        ),
                      ],
                    ),

                    const SizedBox(height: 8),
                    Divider(color: AppTheme.dividerColor, height: 1),
                    const SizedBox(height: 8),

                    // 2. Safe Zone Guides Selection
                    Text(
                      'Safe Zone Guides',
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w600,
                        color: AppTheme.secondaryText,
                      ),
                    ),
                    const SizedBox(height: 6),
                    ...SafeZonePlatform.values.map((p) {
                      final isSelected = localSafeZone == p;
                      return InkWell(
                        onTap: () {
                          onSafeZoneChanged?.call(p);
                          setDialogState(() => localSafeZone = p);
                        },
                        borderRadius: BorderRadius.circular(6),
                        child: Padding(
                          padding: const EdgeInsets.symmetric(vertical: 4, horizontal: 2),
                          child: Row(
                            children: [
                              Icon(
                                isSelected ? Icons.radio_button_checked : Icons.radio_button_off,
                                size: 14,
                                color: isSelected ? AppTheme.accentCyan : AppTheme.secondaryText,
                              ),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  p.label,
                                  style: TextStyle(
                                    fontSize: 11.5,
                                    fontWeight: isSelected ? FontWeight.bold : FontWeight.normal,
                                    color: isSelected ? AppTheme.accentCyan : AppTheme.primaryText,
                                  ),
                                ),
                              ),
                            ],
                          ),
                        ),
                      );
                    }),
                  ],
                ),
              ),
            );
          },
        );
      },
    );
  }

  @override
  Widget build(BuildContext context) {
    final isTesting = !kIsWeb && Platform.environment.containsKey('FLUTTER_TEST');

    final mainContent = Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
      decoration: AppTheme.glassDecoration(
        color: isTesting ? AppTheme.cardBg : AppTheme.cardBg.withValues(alpha: 0.55),
        borderRadius: 12,
        borderOpacity: 0.08,
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          // Video playback seek bar (always visible across editor and fullscreen modes)
          SizedBox(
            height: 20,
            child: SliderTheme(
              data: AppTheme.premiumSliderTheme(context).copyWith(
                trackHeight: 3.0,
                thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5.5),
                overlayShape: const RoundSliderOverlayShape(overlayRadius: 10.0),
              ),
              child: Slider(
                value: currentTime.clamp(0.0, project.duration > 0 ? project.duration : 1.0),
                min: 0,
                max: project.duration > 0 ? project.duration : 1.0,
                onChanged: onSeek,
                onChangeEnd: onSeekEnd,
              ),
            ),
          ),
          // Controls row
          LayoutBuilder(
            builder: (context, constraints) {
              final showAspectRatio = onAspectRatioChanged != null;
              final showCropFit = onVideoFitChanged != null;
              final showReplaceVideo = onReplaceVideo != null;
              final showVolumeSlider = !isMobile && constraints.maxWidth >= 680;
              const showRateButton = true;
              const showTimeIndicator = true;

              return Row(
                children: [
                  IconButton(
                    visualDensity: VisualDensity.compact,
                    constraints: const BoxConstraints(minWidth: 34, minHeight: 34),
                    padding: const EdgeInsets.all(4),
                    tooltip: isPlaying ? 'Pause (Space)' : 'Play (Space)',
                    icon: Icon(
                      isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded,
                      size: 22,
                      color: AppTheme.primaryText,
                    ),
                    onPressed: onTogglePlayback,
                  ),
                  const SizedBox(width: 2),
                  Expanded(
                    child: SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      physics: const BouncingScrollPhysics(),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                  if (showAspectRatio) ...[
                    PopupMenuButton<double>(
                      tooltip: 'Aspect Ratio',
                      color: AppTheme.cardBgElevated,
                      shape: RoundedRectangleBorder(
                        borderRadius: BorderRadius.circular(8),
                        side: BorderSide(color: AppTheme.borderGlass),
                      ),
                      itemBuilder: (context) => const [
                        PopupMenuItem(value: 9 / 16, child: Text('9:16 (Shorts, TikTok, Reels)', style: TextStyle(fontSize: 12))),
                        PopupMenuItem(value: 16 / 9, child: Text('16:9 (Landscape Desktop)', style: TextStyle(fontSize: 12))),
                        PopupMenuItem(value: 1.0, child: Text('1:1 (Square Feed)', style: TextStyle(fontSize: 12))),
                        PopupMenuItem(value: 4 / 5, child: Text('4:5 (Social Portrait)', style: TextStyle(fontSize: 12))),
                      ],
                      onSelected: onAspectRatioChanged,
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                        decoration: BoxDecoration(
                          color: AppTheme.surfaceDim,
                          borderRadius: BorderRadius.circular(6),
                          border: Border.all(color: AppTheme.borderGlass, width: 1),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Text(
                              _formatAspectRatioLabel(currentAspectRatio ?? (project.width > 0 && project.height > 0 ? project.width / project.height : 9 / 16)),
                              style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                            ),
                            const SizedBox(width: 4),
                            Icon(Icons.keyboard_arrow_down, size: 14, color: AppTheme.secondaryText),
                          ],
                        ),
                      ),
                    ),
                    const SizedBox(width: 4),
                  ],
                  if (showCropFit) ...[
                    // Viral Studio Segmented Video Fit: [ Crop | Fit ]
                    Container(
                      height: 26,
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceDim,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: AppTheme.borderGlass, width: 1),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          InkWell(
                            onTap: () => onVideoFitChanged?.call(BoxFit.cover),
                            borderRadius: const BorderRadius.horizontal(left: Radius.circular(5)),
                            child: Container(
                              padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                              decoration: BoxDecoration(
                                color: videoFit == BoxFit.cover
                                    ? AppTheme.accentOrange
                                    : Colors.transparent,
                                borderRadius: const BorderRadius.horizontal(left: Radius.circular(5)),
                              ),
                              child: Text(
                                'Crop',
                                style: TextStyle(
                                  fontSize: 10.5,
                                  fontWeight: FontWeight.bold,
                                  color: videoFit == BoxFit.cover ? AppTheme.onAccentText : AppTheme.secondaryText,
                                ),
                              ),
                            ),
                          ),
                          InkWell(
                            onTap: () => onVideoFitChanged?.call(BoxFit.contain),
                            borderRadius: const BorderRadius.horizontal(right: Radius.circular(5)),
                            child: Container(
                              padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                              decoration: BoxDecoration(
                                color: videoFit == BoxFit.contain
                                    ? AppTheme.accentOrange
                                    : Colors.transparent,
                                borderRadius: const BorderRadius.horizontal(right: Radius.circular(5)),
                              ),
                              child: Text(
                                'Fit',
                                style: TextStyle(
                                  fontSize: 10.5,
                                  fontWeight: FontWeight.bold,
                                  color: videoFit == BoxFit.contain ? AppTheme.onAccentText : AppTheme.secondaryText,
                                ),
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(width: 4),
                  ],
                  if (showReplaceVideo) ...[
                    InkWell(
                      onTap: onReplaceVideo,
                      borderRadius: BorderRadius.circular(6),
                      child: Container(
                        height: 26,
                        padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                        decoration: BoxDecoration(
                          color: AppTheme.surfaceDim,
                          borderRadius: BorderRadius.circular(6),
                          border: Border.all(color: AppTheme.borderGlass, width: 1),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(Icons.sync, size: 12, color: AppTheme.secondaryText),
                            const SizedBox(width: 3),
                            Text(
                              'Replace Video',
                              style: TextStyle(
                                fontSize: 10.5,
                                fontWeight: FontWeight.w600,
                                color: AppTheme.secondaryText,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                    const SizedBox(width: 4),
                  ],
                    PopupMenuButton<String>(
                      tooltip: 'Video Settings',
                      icon: Icon(Icons.tune_rounded, size: 17, color: AppTheme.secondaryText),
                      color: AppTheme.cardBgElevated,
                      shape: RoundedRectangleBorder(
                        borderRadius: BorderRadius.circular(10),
                        side: BorderSide(color: AppTheme.borderGlass),
                      ),
                      onSelected: (val) {
                        if (val == 'crop') {
                          onCropVideo?.call();
                        } else if (val == 'replace') {
                          onReplaceVideo?.call();
                        } else if (val == 'fit_cover') {
                          onVideoFitChanged?.call(BoxFit.cover);
                        } else if (val == 'fit_contain') {
                          onVideoFitChanged?.call(BoxFit.contain);
                        } else if (val == 'toggle_proxy') {
                          onToggleProxy?.call();
                        }
                      },
                      itemBuilder: (context) => [
                        PopupMenuItem(
                          value: 'crop',
                          height: 34,
                          child: Row(
                            children: [
                              Icon(Icons.crop, size: 14, color: AppTheme.primaryText),
                              const SizedBox(width: 8),
                              Text('Crop Video', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                            ],
                          ),
                        ),
                        PopupMenuItem(
                          value: 'replace',
                          height: 34,
                          child: Row(
                            children: [
                              Icon(Icons.sync, size: 14, color: AppTheme.primaryText),
                              const SizedBox(width: 8),
                              Text('Replace Video', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                            ],
                          ),
                        ),
                        const PopupMenuDivider(),
                        PopupMenuItem(
                          value: videoFit == BoxFit.cover ? 'fit_contain' : 'fit_cover',
                          height: 34,
                          child: Row(
                            children: [
                              Icon(
                                videoFit == BoxFit.cover ? Icons.fit_screen : Icons.fullscreen,
                                size: 14,
                                color: AppTheme.primaryText,
                              ),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  'Video Fit',
                                  style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                                ),
                              ),
                              Text(
                                videoFit == BoxFit.cover ? 'Cover' : 'Fit',
                                style: TextStyle(fontSize: 11, color: AppTheme.accentOrange, fontWeight: FontWeight.bold),
                              ),
                            ],
                          ),
                        ),
                        if (onToggleProxy != null && !kIsWeb) ...[
                          const PopupMenuDivider(),
                          PopupMenuItem(
                            value: 'toggle_proxy',
                            height: 38,
                            child: Row(
                              children: [
                                if (isGeneratingProxy)
                                  SizedBox(
                                    width: 14,
                                    height: 14,
                                    child: CircularProgressIndicator(
                                      value: proxyProgress > 0 ? proxyProgress : null,
                                      strokeWidth: 2,
                                      color: AppTheme.accentLime,
                                    ),
                                  )
                                else
                                  Icon(
                                    isProxyActive ? Icons.flash_on_rounded : Icons.flash_off_rounded,
                                    size: 15,
                                    color: isProxyActive ? AppTheme.accentLime : AppTheme.secondaryText,
                                  ),
                                const SizedBox(width: 8),
                                Expanded(
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    mainAxisSize: MainAxisSize.min,
                                    children: [
                                      Text(
                                        isProxyActive ? '720p Proxy Media' : 'Original Media',
                                        style: TextStyle(
                                          fontSize: 12,
                                          fontWeight: FontWeight.w600,
                                          color: AppTheme.primaryText,
                                        ),
                                      ),
                                      Text(
                                        isGeneratingProxy
                                            ? 'Generating proxy...'
                                            : (isProxyActive ? 'Fluid 60fps editing' : 'Switch to 720p proxy'),
                                        style: TextStyle(
                                          fontSize: 9.5,
                                          color: isProxyActive ? AppTheme.accentLime : AppTheme.secondaryText,
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                                Container(
                                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                                  decoration: BoxDecoration(
                                    color: (isProxyActive ? AppTheme.accentLime : AppTheme.cardBg)
                                        .withValues(alpha: 0.15),
                                    borderRadius: BorderRadius.circular(4),
                                    border: Border.all(
                                      color: (isProxyActive ? AppTheme.accentLime : AppTheme.borderGlass)
                                          .withValues(alpha: 0.4),
                                    ),
                                  ),
                                  child: Text(
                                    isProxyActive ? 'Active' : 'Full Res',
                                    style: TextStyle(
                                      fontSize: 10,
                                      fontWeight: FontWeight.bold,
                                      color: isProxyActive ? AppTheme.accentLime : AppTheme.secondaryText,
                                    ),
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ],
                      ],
                    ),
                    const SizedBox(width: 2),
                    IconButton(
                      visualDensity: VisualDensity.compact,
                      constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                      padding: const EdgeInsets.all(4),
                      tooltip: 'Display Options (Interface, Captions)',
                      icon: Icon(
                        Icons.adjust_outlined,
                        size: 19,
                        color: (safeZoneGuide != SafeZonePlatform.none)
                            ? AppTheme.accentOrange
                            : AppTheme.secondaryText,
                      ),
                      onPressed: () => _showDisplayDialog(context),
                    ),
                    const SizedBox(width: 4),
                  if (showTimeIndicator) ...[
                    Text(
                      '${TimeFormatUtils.formatSmartTime(currentTime)} / ${TimeFormatUtils.formatSmartTime(project.duration)}',
                      style: TextStyle(
                        fontFamily: 'monospace',
                        fontSize: 10.5,
                        fontWeight: FontWeight.bold,
                        color: AppTheme.secondaryText,
                      ),
                    ),
                    const SizedBox(width: 4),
                  ],
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(width: 4),
                  // Volume control
                  IconButton(
                    visualDensity: VisualDensity.compact,
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    padding: const EdgeInsets.all(4),
                    tooltip: isMuted ? 'Unmute' : 'Mute',
                    icon: Icon(
                      isMuted ? Icons.volume_off : (volume > 0.5 ? Icons.volume_up : Icons.volume_down),
                      size: 19,
                      color: AppTheme.secondaryText,
                    ),
                    onPressed: onToggleMute,
                  ),
                  if (showVolumeSlider)
                    SizedBox(
                      width: 75,
                      child: SliderTheme(
                        data: AppTheme.premiumSliderTheme(context).copyWith(
                          activeTrackColor: AppTheme.secondaryText,
                          thumbColor: AppTheme.primaryText,
                        ),
                        child: Slider(
                          value: isMuted ? 0.0 : volume,
                          onChanged: onSetVolume,
                        ),
                      ),
                    ),
                  if (showRateButton) ...[
                    const SizedBox(width: 2),
                    PopupMenuButton<double>(
                      icon: Text(
                        '${playbackRate}x',
                        style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
                      ),
                      tooltip: 'Playback Speed',
                      color: AppTheme.cardBg,
                      itemBuilder: (context) => [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0]
                          .map((rate) => PopupMenuItem(
                                value: rate,
                                child: Text('${rate}x', style: TextStyle(fontSize: 12, color: AppTheme.primaryText)),
                              ))
                          .toList(),
                      onSelected: onPlaybackRateChanged,
                    ),
                  ],
                  IconButton(
                    visualDensity: VisualDensity.compact,
                    constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                    padding: const EdgeInsets.all(4),
                    icon: Icon(
                      isFullscreen ? Icons.fullscreen_exit_rounded : Icons.fullscreen_rounded,
                      size: 21,
                      color: AppTheme.secondaryText,
                    ),
                    tooltip: isFullscreen ? 'Exit Fullscreen' : 'Fullscreen Mode',
                    onPressed: onToggleFullscreen,
                  ),
                ],
              );
            },
          ),
        ],
      ),
    );

    if (isTesting) {
      return mainContent;
    }

    return ClipRRect(
      borderRadius: BorderRadius.circular(12),
      child: mainContent,
    );
  }
}
