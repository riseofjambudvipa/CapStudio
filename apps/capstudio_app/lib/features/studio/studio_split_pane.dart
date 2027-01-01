// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Resizable Liquid Glass Split Divider, Icon Rail & Transport Bar
// Module:      apps/capstudio_app/lib/features/studio/studio_split_pane.dart
// Purpose:     Draggable vertical & horizontal pane splitters with hover/drag
//              mouse cursor feedback (resizeColumn / resizeRow), 58px Liquid
//              Glass inspector icon rail, and stage transport bar widget.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Draggable splitter handle separating adjacent NLE panes.
class StudioSplitDivider extends StatefulWidget {
  const StudioSplitDivider({
    super.key,
    required this.axis,
    required this.onDragDelta,
    this.onDoubleTap,
    this.thickness = 10.0,
    this.semanticLabel,
  });

  final Axis axis;
  final ValueChanged<double> onDragDelta;
  final VoidCallback? onDoubleTap;
  final double thickness;
  final String? semanticLabel;

  @override
  State<StudioSplitDivider> createState() => _StudioSplitDividerState();
}

class _StudioSplitDividerState extends State<StudioSplitDivider> {
  bool _hovered = false;
  bool _dragging = false;

  bool get _isVerticalBar => widget.axis == Axis.vertical;

  MouseCursor get _cursor =>
      _isVerticalBar ? SystemMouseCursors.resizeColumn : SystemMouseCursors.resizeRow;

  @override
  Widget build(BuildContext context) {
    final bool active = _hovered || _dragging;
    final Color gripColor = active
        ? StudioTokens.accentCyan.withValues(alpha: _dragging ? 0.92 : 0.65)
        : StudioTokens.borderSpecular.withValues(alpha: 0.45);

    return Semantics(
      label: widget.semanticLabel ??
          (_isVerticalBar ? 'Resize inspector and stage' : 'Resize stage and timeline'),
      child: MouseRegion(
        cursor: _cursor,
        onEnter: (_) => setState(() => _hovered = true),
        onExit: (_) => setState(() => _hovered = false),
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onDoubleTap: widget.onDoubleTap,
          onHorizontalDragStart: _isVerticalBar ? (_) => setState(() => _dragging = true) : null,
          onHorizontalDragUpdate: _isVerticalBar
              ? (DragUpdateDetails d) => widget.onDragDelta(d.delta.dx)
              : null,
          onHorizontalDragEnd: _isVerticalBar ? (_) => setState(() => _dragging = false) : null,
          onHorizontalDragCancel: _isVerticalBar ? () => setState(() => _dragging = false) : null,
          onVerticalDragStart: !_isVerticalBar ? (_) => setState(() => _dragging = true) : null,
          onVerticalDragUpdate: !_isVerticalBar
              ? (DragUpdateDetails d) => widget.onDragDelta(d.delta.dy)
              : null,
          onVerticalDragEnd: !_isVerticalBar ? (_) => setState(() => _dragging = false) : null,
          onVerticalDragCancel: !_isVerticalBar ? () => setState(() => _dragging = false) : null,
          child: SizedBox(
            width: _isVerticalBar ? widget.thickness : double.infinity,
            height: _isVerticalBar ? double.infinity : widget.thickness,
            child: Center(
              child: AnimatedContainer(
                duration: const Duration(milliseconds: 140),
                width: _isVerticalBar ? (active ? 3.5 : 2.5) : (active ? 54 : 38),
                height: _isVerticalBar ? (active ? 54 : 38) : (active ? 3.5 : 2.5),
                decoration: BoxDecoration(
                  color: gripColor,
                  borderRadius: BorderRadius.circular(999),
                  boxShadow: active
                      ? const <BoxShadow>[BoxShadow(color: Color(0x6622D3EE), blurRadius: 8)]
                      : null,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Entry descriptor for [StudioIconRail].
class StudioRailItem<T> {
  const StudioRailItem({
    required this.value,
    required this.icon,
    required this.label,
    required this.tooltip,
  });

  final T value;
  final IconData icon;
  final String label;
  final String tooltip;
}

/// Frosted 58px vertical icon rail for switching Pro Studio inspector panels.
class StudioIconRail<T> extends StatelessWidget {
  const StudioIconRail({
    super.key,
    required this.items,
    required this.selected,
    required this.onSelect,
  });

  final List<StudioRailItem<T>> items;
  final T selected;
  final ValueChanged<T> onSelect;

  @override
  Widget build(BuildContext context) {
    return StudioGlassPanel(
      radius: 20,
      padding: const EdgeInsets.symmetric(vertical: 10, horizontal: 6),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderGlass,
      child: SizedBox(
        width: 48,
        child: SingleChildScrollView(
          child: Column(
            children: items.map((StudioRailItem<T> item) {
              final bool active = item.value == selected;
              return Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Semantics(button: true, selected: active, label: item.tooltip, child: Tooltip(
                  message: item.tooltip,
                  child: InkWell(
                    onTap: () => onSelect(item.value),
                    borderRadius: BorderRadius.circular(12),
                    child: AnimatedContainer(
                      duration: const Duration(milliseconds: 160),
                      width: 46,
                      padding: const EdgeInsets.symmetric(vertical: 8),
                      decoration: BoxDecoration(
                        color: active ? StudioTokens.accentIndigo.withValues(alpha: 0.24) : Colors.transparent,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(
                          color: active ? StudioTokens.accentCyan.withValues(alpha: 0.65) : Colors.transparent,
                          width: 0.9,
                        ),
                      ),
                      child: Column(mainAxisSize: MainAxisSize.min, children: <Widget>[
                        Icon(item.icon, size: 18, color: active ? StudioTokens.accentCyan : StudioTokens.textMuted),
                        const SizedBox(height: 3),
                        Text(item.label, maxLines: 1, overflow: TextOverflow.ellipsis,
                          style: TextStyle(fontSize: 9.5, fontWeight: active ? FontWeight.w600 : FontWeight.w500,
                            color: active ? StudioTokens.textPrimary : StudioTokens.textMuted)),
                      ]),
                    ),
                  ),
                )),
              );
            }).toList(growable: false),
          ),
        ),
      ),
    );
  }
}

/// Liquid Glass transport bar for the preview stage (play/pause, timecode, shuttle, scrub, undo/redo).
class StudioStageTransportBar extends StatelessWidget {
  const StudioStageTransportBar({
    super.key,
    required this.isPlaying,
    required this.shuttleRate,
    required this.curMs,
    required this.maxMs,
    required this.timecodeText,
    required this.canUndo,
    required this.canRedo,
    required this.onTogglePlay,
    required this.onScrubMs,
    required this.onUndo,
    required this.onRedo,
    this.isFullscreen = false,
    this.onToggleFullscreen,
    this.videoFit = BoxFit.cover,
    this.onVideoFitChanged,
    this.playbackRate = 1.0,
    this.onPlaybackRateChanged,
    this.isMuted = false,
    this.onToggleMute,
    this.onReplaceVideo,
    this.volume = 1.0,
    this.onVolumeChanged,
    this.isCaptionsVisible = true,
    this.onToggleCaptionsVisible,
  });

  final bool isPlaying;
  final double shuttleRate;
  final int curMs;
  final int maxMs;
  final String timecodeText;
  final bool canUndo;
  final bool canRedo;
  final VoidCallback onTogglePlay;
  final ValueChanged<int> onScrubMs;
  final VoidCallback? onUndo;
  final VoidCallback? onRedo;
  final bool isFullscreen;
  final VoidCallback? onToggleFullscreen;
  final BoxFit videoFit;
  final ValueChanged<BoxFit>? onVideoFitChanged;
  final double playbackRate;
  final ValueChanged<double>? onPlaybackRateChanged;
  final bool isMuted;
  final VoidCallback? onToggleMute;
  final VoidCallback? onReplaceVideo;
  final double volume;
  final ValueChanged<double>? onVolumeChanged;
  final bool isCaptionsVisible;
  final VoidCallback? onToggleCaptionsVisible;

  static const List<double> _speedOptions = <double>[0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0];

  PopupMenuItem<String> _qtItem(String val, IconData icon, String label, bool enabled) =>
      PopupMenuItem<String>(
        value: val,
        enabled: enabled,
        child: Row(children: <Widget>[Icon(icon, size: 16), const SizedBox(width: 8), Flexible(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis))]),
      );

  Widget _buildQuickTuneMenu(BuildContext context) => PopupMenuButton<String>(
        key: const ValueKey<String>('stage_quick_tune_menu'),
        tooltip: 'Quick Tune',
        onSelected: (String v) {
          if (v == 'captions') onToggleCaptionsVisible?.call();
          if (v == 'fit') onVideoFitChanged?.call(videoFit == BoxFit.cover ? BoxFit.contain : BoxFit.cover);
          if (v == 'replace') onReplaceVideo?.call();
        },
        itemBuilder: (BuildContext _) => <PopupMenuEntry<String>>[
          _qtItem('captions', isCaptionsVisible ? Icons.closed_caption_rounded : Icons.closed_caption_disabled_rounded, 'Toggle Captions', onToggleCaptionsVisible != null),
          _qtItem('fit', Icons.aspect_ratio_rounded, 'Toggle Crop/Fit', onVideoFitChanged != null),
          _qtItem('replace', Icons.sync_rounded, 'Replace Video', onReplaceVideo != null),
        ],
        child: Container(
          padding: const EdgeInsets.all(5),
          decoration: BoxDecoration(
            color: StudioGlassTheme.of(context).elevatedSurface,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: StudioGlassTheme.of(context).borderGlass, width: 0.8),
          ),
          child: Icon(Icons.tune_rounded, size: 15, color: StudioGlassTheme.of(context).textPrimary),
        ),
      );

  @override
  Widget build(BuildContext context) {
    final bool showShuttleBadge = isPlaying && shuttleRate != 1.0;
    final bool hasQuickTune =
        onToggleCaptionsVisible != null || onVideoFitChanged != null || onReplaceVideo != null;
    final SliderThemeData sliderTheme = SliderTheme.of(context).copyWith(
      trackHeight: 2.5,
      thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5),
      overlayShape: const RoundSliderOverlayShape(overlayRadius: 11),
    );
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final double w = constraints.maxWidth;
        return StudioGlassPanel(
          radius: 999,
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 5),
          color: StudioTokens.bgWindow,
          borderColor: StudioTokens.borderSpecular,
          blurSigma: 14,
          child: Row(
            children: <Widget>[
              Tooltip(
                message: isPlaying ? 'Pause (Space)' : 'Play (Space)',
                child: Semantics(
                  button: true,
                  label: isPlaying ? 'Pause' : 'Play',
                  child: Material(
                    color: Colors.transparent,
                    child: InkWell(
                      key: const ValueKey<String>('stage_play_pause_btn'),
                      onTap: onTogglePlay,
                      borderRadius: BorderRadius.circular(999),
                      child: Container(
                        width: 30,
                        height: 30,
                        decoration: const BoxDecoration(gradient: StudioTokens.primaryGradient, shape: BoxShape.circle),
                        child: Icon(isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded, size: 17, color: Colors.white),
                      ),
                    ),
                  ),
                ),
              ),
              SizedBox(width: w >= 220 ? 10 : 6),
              Flexible(
                flex: 0,
                child: Text(
                  timecodeText,
                  key: const ValueKey<String>('stage_timecode_text'),
                  overflow: TextOverflow.clip,
                  softWrap: false,
                  style: const TextStyle(
                    color: StudioTokens.textSecondary,
                    fontSize: 11,
                    fontWeight: FontWeight.w600,
                    fontFeatures: <FontFeature>[FontFeature.tabularFigures()],
                  ),
                ),
              ),
              if (showShuttleBadge && w >= 200) ...<Widget>[
                const SizedBox(width: 6),
                StudioBadgePill(
                  key: const ValueKey<String>('stage_shuttle_badge'),
                  label: '${shuttleRate.toStringAsFixed(0)}×',
                  accent: shuttleRate < 0 ? StudioTokens.accentAmber : StudioTokens.accentCyan,
                ),
              ],
              if (w >= 170) ...<Widget>[
                const SizedBox(width: 8),
                Expanded(
                  child: SliderTheme(
                    data: sliderTheme,
                    child: Semantics(label: 'Playback Timeline Scrubber', child: Slider(
                      value: curMs.toDouble(), min: 0, max: maxMs.toDouble(),
                      activeColor: adaptiveAccentInk(context), inactiveColor: StudioGlassTheme.of(context).borderGlass,
                      semanticFormatterCallback: (double v) => '${(v / 1000).toStringAsFixed(1)}s',
                      onChanged: (double v) => onScrubMs(v.round()),
                    )),
                  ),
                ),
              ],
              if (onReplaceVideo != null && w >= 1120) ...<Widget>[
                StudioGlassActionChip(key: const ValueKey<String>('stage_replace_video_btn'), icon: Icons.sync_rounded, label: 'Replace Video', tooltip: 'Replace Video', onTap: onReplaceVideo),
                const SizedBox(width: 4),
              ],
              if (onVideoFitChanged != null && w >= 560) ...<Widget>[
                StudioGlassActionChip(
                  key: ValueKey<String>(videoFit == BoxFit.cover ? 'stage_fit_crop' : 'stage_fit_contain'),
                  icon: videoFit == BoxFit.cover ? Icons.crop_rounded : Icons.fit_screen_rounded,
                  label: videoFit == BoxFit.cover ? 'Crop' : 'Fit',
                  tooltip: 'Toggle Crop / Fit',
                  active: videoFit == BoxFit.cover,
                  onTap: () => onVideoFitChanged!(videoFit == BoxFit.cover ? BoxFit.contain : BoxFit.cover),
                ),
                const SizedBox(width: 4),
              ],
              if (onToggleMute != null && w >= 220) ...<Widget>[
                StudioGlassActionChip(
                  key: const ValueKey<String>('stage_mute_btn'),
                  icon: isMuted ? Icons.volume_off_rounded : Icons.volume_up_rounded,
                  tooltip: isMuted ? 'Unmute Preview' : 'Mute Preview',
                  active: isMuted,
                  onTap: onToggleMute,
                ),
                const SizedBox(width: 4),
              ],
              if (onVolumeChanged != null && w >= 920) ...<Widget>[
                SizedBox(
                  width: 56,
                  child: SliderTheme(
                    data: sliderTheme,
                    child: Semantics(label: 'Preview Volume', child: Slider(
                      key: const ValueKey<String>('stage_volume_slider'),
                      value: isMuted ? 0.0 : volume.clamp(0.0, 1.0), min: 0.0, max: 1.0,
                      activeColor: adaptiveAccentInk(context), inactiveColor: StudioGlassTheme.of(context).borderGlass,
                      semanticFormatterCallback: (double v) => '${(v * 100).round()}%',
                      onChanged: onVolumeChanged,
                    )),
                  ),
                ),
                const SizedBox(width: 4),
              ],
              if (onPlaybackRateChanged != null && w >= 310) ...<Widget>[
                PopupMenuButton<double>(
                  key: const ValueKey<String>('stage_speed_menu'),
                  tooltip: 'Playback Speed',
                  onSelected: onPlaybackRateChanged,
                  itemBuilder: (BuildContext _) => _speedOptions
                      .map((double r) => PopupMenuItem<double>(value: r, child: Text('${r}x')))
                      .toList(growable: false),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 5),
                    decoration: BoxDecoration(
                      color: StudioGlassTheme.of(context).elevatedSurface,
                      borderRadius: BorderRadius.circular(999),
                      border: Border.all(color: StudioGlassTheme.of(context).borderGlass, width: 0.8),
                    ),
                    child: Text('${playbackRate}x', style: TextStyle(color: StudioGlassTheme.of(context).textPrimary, fontSize: 10.5, fontWeight: FontWeight.w700)),
                  ),
                ),
                const SizedBox(width: 4),
              ],
              if (hasQuickTune && w >= 360) ...<Widget>[_buildQuickTuneMenu(context), const SizedBox(width: 4)],
              if (w >= 380) ...<Widget>[
                StudioGlassActionChip(icon: Icons.undo_rounded, tooltip: 'Undo', enabled: canUndo, onTap: canUndo ? onUndo : null),
                const SizedBox(width: 4),
                StudioGlassActionChip(icon: Icons.redo_rounded, tooltip: 'Redo', enabled: canRedo, onTap: canRedo ? onRedo : null),
              ],
              if (onToggleFullscreen != null && w >= 150) ...<Widget>[
                const SizedBox(width: 4),
                StudioGlassActionChip(
                  key: const ValueKey<String>('stage_fullscreen_btn'),
                  icon: isFullscreen ? Icons.fullscreen_exit_rounded : Icons.fullscreen_rounded,
                  tooltip: isFullscreen ? 'Exit Fullscreen (Esc / F)' : 'Fullscreen Preview (F)',
                  active: isFullscreen,
                  onTap: onToggleFullscreen,
                ),
              ],
            ],
          ),
        );
      },
    );
  }
}
