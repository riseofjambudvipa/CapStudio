// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Interactive Liquid Glass Preview Stage (9:16 / 16:9 / 1:1 / 4:5)
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_stage.dart
// Purpose:     Live playback ticker advancing playhead smoothly, real-time
//              karaoke caption word highlighting with animated emoji bounce,
//              4 aspect-ratio presets, and vertical drag caption positioning.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;

import 'package:flutter/scheduler.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_cards.dart';

/// Supported social & broadcast canvas aspect ratios for the preview stage.
enum StudioAspectRatio {
  ratio9x16('9:16', 9 / 16, '1080×1920'),
  ratio16x9('16:9', 16 / 9, '1920×1080'),
  ratio1x1('1:1', 1.0, '1080×1080'),
  ratio4x5('4:5', 4 / 5, '1080×1350');

  const StudioAspectRatio(this.label, this.value, this.resolution);

  final String label;
  final double value;
  final String resolution;
}

/// Interactive macOS Liquid Glass preview stage for the 3-pane Pro NLE.
class ProStudioPreviewStage extends StatefulWidget {
  const ProStudioPreviewStage({
    super.key,
    required this.controller,
    required this.selectedPreset,
    required this.aspectRatio,
    required this.showSafeZone,
    required this.isPlaying,
    required this.onSelectAspectRatio,
    required this.onToggleSafeZone,
    required this.onTogglePlay,
    this.captionVerticalPosition = 0.78,
    this.onCaptionPositionChanged,
  });

  final EditorStudioController controller;
  final ProCaptionStylePreset selectedPreset;
  final StudioAspectRatio aspectRatio;
  final bool showSafeZone;
  final bool isPlaying;
  final ValueChanged<StudioAspectRatio> onSelectAspectRatio;
  final VoidCallback onToggleSafeZone;
  final VoidCallback onTogglePlay;
  final double captionVerticalPosition;
  final ValueChanged<double>? onCaptionPositionChanged;

  @override
  State<ProStudioPreviewStage> createState() => _ProStudioPreviewStageState();
}

class _ProStudioPreviewStageState extends State<ProStudioPreviewStage>
    with SingleTickerProviderStateMixin {
  late final Ticker _ticker;
  Duration? _lastTick;
  late double _captionY;
  bool _isDraggingCaption = false;

  @override
  void initState() {
    super.initState();
    _captionY = widget.captionVerticalPosition.clamp(0.16, 0.88);
    _ticker = createTicker(_onTick);
    if (widget.isPlaying) _ticker.start();
  }

  @override
  void didUpdateWidget(covariant ProStudioPreviewStage oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.captionVerticalPosition != widget.captionVerticalPosition) {
      _captionY = widget.captionVerticalPosition.clamp(0.16, 0.88);
    }
    if (widget.isPlaying && !_ticker.isActive) {
      _lastTick = null;
      _ticker.start();
    } else if (!widget.isPlaying && _ticker.isActive) {
      _ticker.stop();
      _lastTick = null;
    }
  }

  void _onTick(Duration elapsed) {
    if (!widget.isPlaying) return;
    if (_lastTick == null) {
      _lastTick = elapsed;
      return;
    }
    final int dtMs = (elapsed - _lastTick!).inMilliseconds;
    _lastTick = elapsed;
    if (dtMs <= 0) return;

    final int maxMs = widget.controller.totalDurationMs.clamp(1, 600000);
    final int nextMs = widget.controller.playheadMs + dtMs;
    widget.controller.setPlayheadMs(nextMs >= maxMs ? 0 : nextMs);
  }

  @override
  void dispose() {
    _ticker.dispose();
    super.dispose();
  }

  void _handleCaptionDrag(DragUpdateDetails details, double canvasHeight) {
    if (canvasHeight <= 0) return;
    final double nextY = (_captionY + details.delta.dy / canvasHeight).clamp(0.16, 0.88);
    setState(() => _captionY = nextY);
    widget.onCaptionPositionChanged?.call(nextY);
  }

  String _formatTimecode(int ms) {
    final int safe = ms < 0 ? 0 : ms;
    final int secs = safe ~/ 1000;
    final int mins = secs ~/ 60;
    final int remSecs = secs % 60;
    final int centis = (safe % 1000) ~/ 10;
    return '${mins.toString().padLeft(2, '0')}:'
        '${remSecs.toString().padLeft(2, '0')}.'
        '${centis.toString().padLeft(2, '0')}';
  }

  @override
  Widget build(BuildContext context) {
    final int maxMs = widget.controller.totalDurationMs.clamp(1, 600000);
    final int curMs = widget.controller.playheadMs.clamp(0, maxMs);
    final List<CaptionWord> phrase = widget.controller.visiblePhraseWords;
    final CaptionWord? activeWord = widget.controller.activeWord;
    final int activeIdx = activeWord == null
        ? 0
        : phrase.indexWhere((CaptionWord w) => w.id == activeWord.id);
    final double wordProg = activeWord == null || activeWord.durationMs <= 0
        ? 0.0
        : ((curMs - activeWord.startMs) / activeWord.durationMs).clamp(0.0, 1.0);
    final double bounceWave = math.sin(wordProg * math.pi);

    return StudioGlassPanel(
      radius: 20,
      padding: const EdgeInsets.all(14),
      color: StudioTokens.bgStage,
      borderColor: StudioTokens.borderGlass,
      child: Column(
        children: <Widget>[
          _buildStageHeader(),
          const SizedBox(height: 10),
          Expanded(
            child: Center(
              child: AspectRatio(
                aspectRatio: widget.aspectRatio.value,
                child: _buildCanvasFrame(
                  progress: curMs / maxMs,
                  phrase: phrase,
                  activeEmoji: activeWord?.emoji ?? '',
                  activePhraseIdx: activeIdx < 0 ? 0 : activeIdx,
                  emojiScale: 1.0 + 0.24 * bounceWave,
                  emojiLift: -6.0 * bounceWave,
                ),
              ),
            ),
          ),
          const SizedBox(height: 10),
          _buildTransportBar(context, curMs: curMs, maxMs: maxMs),
        ],
      ),
    );
  }

  Widget _buildStageHeader() {
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints constraints) {
        final bool tight = constraints.maxWidth < 460;
        return Row(
          children: <Widget>[
            Flexible(
              child: StudioBadgePill(
                label: widget.selectedPreset.name,
                accent: StudioTokens.accentCyan,
                icon: Icons.subtitles_outlined,
              ),
            ),
            if (!tight && widget.selectedPreset.hasSfx) ...<Widget>[
              const SizedBox(width: 6),
              const StudioBadgePill(
                label: 'Auto-SFX',
                accent: StudioTokens.accentViolet,
                icon: Icons.graphic_eq_rounded,
              ),
            ],
            const Spacer(),
            StudioSegmentedControl<StudioAspectRatio>(
              compact: true,
              selected: widget.aspectRatio,
              onChanged: widget.onSelectAspectRatio,
              items: StudioAspectRatio.values
                  .map(
                    (StudioAspectRatio r) =>
                        StudioSegmentItem<StudioAspectRatio>(value: r, label: r.label),
                  )
                  .toList(growable: false),
            ),
            if (!tight) ...<Widget>[
              const SizedBox(width: 6),
              StudioGlassActionChip(
                icon: Icons.crop_free_rounded,
                label: 'Safe',
                active: widget.showSafeZone,
                onTap: widget.onToggleSafeZone,
                tooltip: 'Toggle Safe Zone Overlay',
              ),
            ],
          ],
        );
      },
    );
  }

  Widget _buildCanvasFrame({
    required double progress,
    required List<CaptionWord> phrase,
    required String activeEmoji,
    required int activePhraseIdx,
    required double emojiScale,
    required double emojiLift,
  }) {
    final List<String> displayWords = phrase.isEmpty
        ? const <String>['Build', 'viral', 'captions']
        : phrase.map((CaptionWord w) => w.text).toList(growable: false);

    return Container(
      decoration: BoxDecoration(
        gradient: StudioTokens.stageBackdrop,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: StudioTokens.borderSpecular, width: 1.1),
        boxShadow: const <BoxShadow>[
          BoxShadow(color: Color(0x52000000), blurRadius: 34, offset: Offset(0, 14)),
        ],
      ),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(21),
        child: LayoutBuilder(
          builder: (BuildContext _, BoxConstraints box) {
            final double h = box.maxHeight;
            final double overlayTop =
                (_captionY * h - 42).clamp(24.0, math.max(24.0, h - 78.0));
            return Stack(
              fit: StackFit.expand,
              children: <Widget>[
                _ambientOrb(top: -40, right: -30, size: 170, color: StudioTokens.accentIndigo.withValues(alpha: 0.26)),
                _ambientOrb(bottom: -50, left: -30, size: 190, color: StudioTokens.accentCyan.withValues(alpha: 0.18)),
                Positioned(
                  top: 0,
                  left: 0,
                  right: 0,
                  child: LinearProgressIndicator(
                    value: progress,
                    minHeight: 2.5,
                    backgroundColor: Colors.white12,
                    valueColor: const AlwaysStoppedAnimation<Color>(StudioTokens.accentCyan),
                  ),
                ),
                if (widget.showSafeZone)
                  Positioned.fill(
                    child: Padding(
                      padding: const EdgeInsets.fromLTRB(12, 26, 22, 48),
                      child: Container(
                        decoration: BoxDecoration(
                          borderRadius: BorderRadius.circular(12),
                          border: Border.all(color: StudioTokens.accentCyan.withValues(alpha: 0.22), width: 0.8),
                        ),
                      ),
                    ),
                  ),
                Positioned(
                  top: 12,
                  left: 12,
                  right: 12,
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: <Widget>[
                      _canvasHudPill(widget.aspectRatio.resolution),
                      if (_isDraggingCaption) _canvasHudPill('Y ${(_captionY * 100).round()}%'),
                    ],
                  ),
                ),
                Positioned(
                  left: 12,
                  right: 12,
                  top: overlayTop,
                  child: GestureDetector(
                    key: const ValueKey<String>('stage_caption_drag_target'),
                    behavior: HitTestBehavior.opaque,
                    onVerticalDragStart: (_) => setState(() => _isDraggingCaption = true),
                    onVerticalDragUpdate: (DragUpdateDetails d) => _handleCaptionDrag(d, h),
                    onVerticalDragEnd: (_) => setState(() => _isDraggingCaption = false),
                    onVerticalDragCancel: () => setState(() => _isDraggingCaption = false),
                    child: AnimatedContainer(
                      duration: const Duration(milliseconds: 120),
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                      decoration: BoxDecoration(
                        color: _isDraggingCaption ? Colors.white.withValues(alpha: 0.08) : Colors.transparent,
                        borderRadius: BorderRadius.circular(14),
                        border: Border.all(
                          color: _isDraggingCaption ? StudioTokens.accentCyan.withValues(alpha: 0.7) : Colors.transparent,
                          width: 0.9,
                        ),
                      ),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: <Widget>[
                          Transform.translate(
                            offset: Offset(0, emojiLift),
                            child: Transform.scale(
                              scale: emojiScale,
                              child: activeEmoji.isNotEmpty
                                  ? Text(
                                      activeEmoji,
                                      key: const ValueKey<String>('stage_active_emoji'),
                                      style: const TextStyle(fontSize: 22),
                                    )
                                  : Container(
                                      padding: const EdgeInsets.all(5),
                                      decoration: BoxDecoration(
                                        color: Colors.white.withValues(alpha: 0.1),
                                        shape: BoxShape.circle,
                                      ),
                                      child: const Icon(Icons.auto_awesome_rounded, size: 13, color: StudioTokens.accentAmber),
                                    ),
                            ),
                          ),
                          const SizedBox(height: 6),
                          LiveStyledCaptionText(
                            preset: widget.selectedPreset,
                            words: displayWords,
                            activeIndex: activePhraseIdx,
                            fontSize: 16,
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ],
            );
          },
        ),
      ),
    );
  }

  Widget _ambientOrb({double? top, double? right, double? bottom, double? left, required double size, required Color color}) {
    return Positioned(
      top: top,
      right: right,
      bottom: bottom,
      left: left,
      child: Container(
        width: size,
        height: size,
        decoration: BoxDecoration(
          shape: BoxShape.circle,
          gradient: RadialGradient(colors: <Color>[color, Colors.transparent]),
        ),
      ),
    );
  }

  Widget _canvasHudPill(String label) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
      decoration: BoxDecoration(
        color: Colors.black.withValues(alpha: 0.45),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: StudioTokens.borderGlass, width: 0.7),
      ),
      child: Text(
        label,
        style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 9.5, fontWeight: FontWeight.w600, letterSpacing: 0.4),
      ),
    );
  }

  Widget _buildTransportBar(BuildContext context, {required int curMs, required int maxMs}) {
    return StudioGlassPanel(
      radius: 999,
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 5),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderSpecular,
      blurSigma: 14,
      child: Row(
        children: <Widget>[
          Material(
            color: Colors.transparent,
            child: InkWell(
              key: const ValueKey<String>('stage_play_pause_btn'),
              onTap: widget.onTogglePlay,
              borderRadius: BorderRadius.circular(999),
              child: Container(
                width: 30,
                height: 30,
                decoration: const BoxDecoration(gradient: StudioTokens.primaryGradient, shape: BoxShape.circle),
                child: Icon(widget.isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded, size: 17, color: Colors.white),
              ),
            ),
          ),
          const SizedBox(width: 10),
          Text(
            '${_formatTimecode(curMs)} / ${_formatTimecode(maxMs)}',
            key: const ValueKey<String>('stage_timecode_text'),
            style: const TextStyle(
              color: StudioTokens.textSecondary,
              fontSize: 11,
              fontWeight: FontWeight.w600,
              fontFeatures: <FontFeature>[FontFeature.tabularFigures()],
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            child: SliderTheme(
              data: SliderTheme.of(context).copyWith(
                trackHeight: 2.5,
                thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5),
                overlayShape: const RoundSliderOverlayShape(overlayRadius: 11),
              ),
              child: Slider(
                value: curMs.toDouble(),
                min: 0,
                max: maxMs.toDouble(),
                activeColor: StudioTokens.accentCyan,
                inactiveColor: Colors.white12,
                onChanged: (double v) => widget.controller.setPlayheadMs(v.round()),
              ),
            ),
          ),
          StudioGlassActionChip(
            icon: Icons.undo_rounded,
            tooltip: 'Undo',
            enabled: widget.controller.canUndo,
            onTap: widget.controller.canUndo ? widget.controller.undo : null,
          ),
          const SizedBox(width: 4),
          StudioGlassActionChip(
            icon: Icons.redo_rounded,
            tooltip: 'Redo',
            enabled: widget.controller.canRedo,
            onTap: widget.controller.canRedo ? widget.controller.redo : null,
          ),
        ],
      ),
    );
  }
}
