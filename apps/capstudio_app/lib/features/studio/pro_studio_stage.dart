// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Interactive Liquid Glass Preview Stage (9:16 / 16:9 / 1:1 / 4:5)
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_stage.dart
// Purpose:     Live Rust RGBA preview frame layer (ui.decodeImageFromPixels ->
//              RawImage) with Rust GPU/Fallback badge, J/K/L playback ticker,
//              karaoke caption overlay, 5-platform safe zones, and center snap.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:async';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/scheduler.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_native_bridge.dart';
import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_cards.dart';
import 'safe_zone_overlay.dart';
import 'studio_split_pane.dart';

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
    this.showSafeZone = true,
    this.safeZonePlatform,
    required this.isPlaying,
    this.shuttleRate = 1.0,
    required this.onSelectAspectRatio,
    this.onToggleSafeZone,
    this.onSelectSafeZonePlatform,
    required this.onTogglePlay,
    this.captionVerticalPosition = 0.78,
    this.captionHorizontalPosition = 0.5,
    this.onCaptionPositionChanged,
    this.onCaptionHorizontalPositionChanged,
    this.engineService,
  });

  final EditorStudioController controller;
  final ProCaptionStylePreset selectedPreset;
  final StudioAspectRatio aspectRatio;
  final bool showSafeZone;
  final SafeZonePlatform? safeZonePlatform;
  final bool isPlaying;
  final double shuttleRate;
  final ValueChanged<StudioAspectRatio> onSelectAspectRatio;
  final VoidCallback? onToggleSafeZone;
  final ValueChanged<SafeZonePlatform>? onSelectSafeZonePlatform;
  final VoidCallback onTogglePlay;
  final double captionVerticalPosition;
  final double captionHorizontalPosition;
  final ValueChanged<double>? onCaptionPositionChanged;
  final ValueChanged<double>? onCaptionHorizontalPositionChanged;
  final CapStudioEngineService? engineService;

  @override
  State<ProStudioPreviewStage> createState() => _ProStudioPreviewStageState();
}

class _ProStudioPreviewStageState extends State<ProStudioPreviewStage> with SingleTickerProviderStateMixin {
  late final Ticker _ticker;
  late CapStudioEngineService _engineService;
  bool _ownsEngineService = false;
  ui.Image? _rustFrameImage;
  bool _rustFrameActive = false;
  bool _isRenderingFrame = false;
  bool _pendingRender = false;
  bool _disposed = false;
  int _frameRequestId = 0;
  int? _lastRenderedMs;
  StudioAspectRatio? _lastRenderedRatio;
  Duration? _lastTick;
  late double _captionX;
  late double _captionY;
  double _rawCaptionX = 0.5;
  double _rawCaptionY = 0.78;
  bool _isDraggingCaption = false;
  bool _snappedX = false;
  bool _snappedY = false;

  SafeZonePlatform get _activeSafeZone =>
      widget.safeZonePlatform ?? (widget.showSafeZone ? SafeZonePlatform.tiktok : SafeZonePlatform.none);

  @override
  void initState() {
    super.initState();
    _captionX = widget.captionHorizontalPosition.clamp(0.15, 0.85);
    _captionY = widget.captionVerticalPosition.clamp(0.16, 0.88);
    _rawCaptionX = _captionX;
    _rawCaptionY = _captionY;
    _attachEngineService(widget.engineService);
    widget.controller.addListener(_onControllerChanged);
    _ticker = createTicker(_onTick);
    if (widget.isPlaying) _ticker.start();
    _scheduleRustFrameIfNeeded(force: true);
  }

  void _attachEngineService(CapStudioEngineService? provided) {
    if (provided != null) {
      _engineService = provided;
      _ownsEngineService = false;
    } else {
      _engineService = CapStudioEngineService()..initialize();
      _ownsEngineService = true;
    }
    _engineService.addListener(_onEngineChanged);
  }

  void _detachEngineService() {
    _engineService.removeListener(_onEngineChanged);
    if (_ownsEngineService) { _engineService.dispose(); _ownsEngineService = false; }
  }
  void _onControllerChanged() => _scheduleRustFrameIfNeeded();
  void _onEngineChanged() => _scheduleRustFrameIfNeeded(force: true);

  (int, int) _previewSizeFor(StudioAspectRatio ratio) => switch (ratio) {
        StudioAspectRatio.ratio9x16 => (180, 320),
        StudioAspectRatio.ratio16x9 => (320, 180),
        StudioAspectRatio.ratio1x1 => (240, 240),
        StudioAspectRatio.ratio4x5 => (200, 250),
      };

  void _scheduleRustFrameIfNeeded({bool force = false}) {
    if (_disposed || !_engineService.isNativeLoaded) {
      if (_rustFrameImage != null || _rustFrameActive) {
        final ui.Image? stale = _rustFrameImage;
        if (mounted) { setState(() { _rustFrameImage = null; _rustFrameActive = false; }); }
        else { _rustFrameImage = null; _rustFrameActive = false; }
        stale?.dispose();
      }
      return;
    }
    final int playheadMs = widget.controller.playheadMs.clamp(0, 600000);
    if (!force && _lastRenderedMs == playheadMs && _lastRenderedRatio == widget.aspectRatio) return;
    if (_isRenderingFrame) { _pendingRender = true; return; }
    unawaited(_renderRustFrame(playheadMs, widget.aspectRatio));
  }

  Future<void> _renderRustFrame(int playheadMs, StudioAspectRatio ratio) async {
    _isRenderingFrame = true;
    _pendingRender = false;
    final int reqId = ++_frameRequestId;
    final (int w, int h) = _previewSizeFor(ratio);
    try {
      final RenderedRgbaFrame frame =
          await _engineService.renderPreviewFrameRgba(width: w, height: h, timestampMs: playheadMs);
      if (_disposed || !mounted || reqId != _frameRequestId) return;
      if (!frame.ok || frame.bytes.length != frame.width * frame.height * 4) return;
      final Completer<ui.Image> completer = Completer<ui.Image>();
      ui.decodeImageFromPixels(
        frame.bytes, frame.width, frame.height, ui.PixelFormat.rgba8888,
        (ui.Image img) { if (!completer.isCompleted) completer.complete(img); },
      );
      final ui.Image decoded = await completer.future;
      if (_disposed || !mounted || reqId != _frameRequestId) { decoded.dispose(); return; }
      final ui.Image? previous = _rustFrameImage;
      _lastRenderedMs = playheadMs;
      _lastRenderedRatio = ratio;
      setState(() { _rustFrameImage = decoded; _rustFrameActive = true; });
      previous?.dispose();
    } catch (_) {
      // Fall back cleanly to gradient backdrop if decode/bridge fails.
    } finally {
      _isRenderingFrame = false;
      if (_pendingRender && !_disposed && mounted) { _pendingRender = false; _scheduleRustFrameIfNeeded(); }
    }
  }

  @override
  void didUpdateWidget(covariant ProStudioPreviewStage oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller) {
      oldWidget.controller.removeListener(_onControllerChanged);
      widget.controller.addListener(_onControllerChanged);
      _scheduleRustFrameIfNeeded(force: true);
    }
    if (oldWidget.engineService != widget.engineService) {
      _detachEngineService();
      _attachEngineService(widget.engineService);
      _scheduleRustFrameIfNeeded(force: true);
    }
    if (oldWidget.aspectRatio != widget.aspectRatio) _scheduleRustFrameIfNeeded(force: true);
    if (oldWidget.captionVerticalPosition != widget.captionVerticalPosition && !_isDraggingCaption) {
      _captionY = widget.captionVerticalPosition.clamp(0.16, 0.88);
      _rawCaptionY = _captionY;
    }
    if (oldWidget.captionHorizontalPosition != widget.captionHorizontalPosition && !_isDraggingCaption) {
      _captionX = widget.captionHorizontalPosition.clamp(0.15, 0.85);
      _rawCaptionX = _captionX;
    }
    if (widget.isPlaying && !_ticker.isActive) { _lastTick = null; _ticker.start(); }
    else if (!widget.isPlaying && _ticker.isActive) { _ticker.stop(); _lastTick = null; }
  }

  void _onTick(Duration elapsed) {
    if (!widget.isPlaying) return;
    if (_lastTick == null) { _lastTick = elapsed; return; }
    final int dtMs = (elapsed - _lastTick!).inMilliseconds;
    _lastTick = elapsed;
    if (dtMs <= 0) return;
    final int maxMs = widget.controller.totalDurationMs.clamp(1, 600000);
    int nextMs = widget.controller.playheadMs + (dtMs * widget.shuttleRate).round();
    if (nextMs >= maxMs || nextMs < 0) nextMs = 0;
    widget.controller.setPlayheadMs(nextMs);
  }

  @override
  void dispose() {
    _disposed = true;
    _frameRequestId++;
    widget.controller.removeListener(_onControllerChanged);
    _detachEngineService();
    _rustFrameImage?.dispose();
    _rustFrameImage = null;
    _ticker.dispose();
    super.dispose();
  }

  void _startCaptionDrag() => setState(() {
        _isDraggingCaption = true;
        _rawCaptionX = _captionX;
        _rawCaptionY = _captionY;
        final MagneticSnapResult snap = applyMagneticCenterSnap(rawX: _rawCaptionX, rawY: _rawCaptionY);
        _snappedX = snap.snappedX;
        _snappedY = snap.snappedY;
      });

  void _handleCaptionDrag(DragUpdateDetails details, Size canvasSize) {
    if (canvasSize.width <= 0 || canvasSize.height <= 0) return;
    _rawCaptionX = (_rawCaptionX + details.delta.dx / canvasSize.width).clamp(0.15, 0.85);
    _rawCaptionY = (_rawCaptionY + details.delta.dy / canvasSize.height).clamp(0.16, 0.88);
    final MagneticSnapResult snap = applyMagneticCenterSnap(rawX: _rawCaptionX, rawY: _rawCaptionY);
    setState(() { _captionX = snap.x; _captionY = snap.y; _snappedX = snap.snappedX; _snappedY = snap.snappedY; });
    widget.onCaptionPositionChanged?.call(snap.y);
    widget.onCaptionHorizontalPositionChanged?.call(snap.x);
  }
  void _endCaptionDrag() => setState(() { _isDraggingCaption = false; _snappedX = false; _snappedY = false; });

  String _formatTimecode(int ms) {
    final int safe = ms < 0 ? 0 : ms;
    final int secs = safe ~/ 1000;
    return '${(secs ~/ 60).toString().padLeft(2, '0')}:${(secs % 60).toString().padLeft(2, '0')}.${((safe % 1000) ~/ 10).toString().padLeft(2, '0')}';
  }

  @override
  Widget build(BuildContext context) {
    final int maxMs = widget.controller.totalDurationMs.clamp(1, 600000);
    final int curMs = widget.controller.playheadMs.clamp(0, maxMs);
    final List<CaptionWord> phrase = widget.controller.visiblePhraseWords;
    final CaptionWord? activeWord = widget.controller.activeWord;
    final int activeIdx = activeWord == null ? 0 : phrase.indexWhere((CaptionWord w) => w.id == activeWord.id);
    final double wordProg = activeWord == null || activeWord.durationMs <= 0
        ? 0.0
        : ((curMs - activeWord.startMs) / activeWord.durationMs).clamp(0.0, 1.0);
    final double bounceWave = math.sin(wordProg * math.pi);

    return StudioGlassPanel(
      radius: 20, padding: const EdgeInsets.all(14), color: StudioTokens.bgStage, borderColor: StudioTokens.borderGlass,
      child: Column(children: <Widget>[
        _buildStageHeader(),
        const SizedBox(height: 10),
        Expanded(
          child: Center(
            child: AspectRatio(
              aspectRatio: widget.aspectRatio.value,
              child: _buildCanvasFrame(
                progress: curMs / maxMs, phrase: phrase, activeEmoji: activeWord?.emoji ?? '',
                activePhraseIdx: activeIdx < 0 ? 0 : activeIdx,
                emojiScale: 1.0 + 0.24 * bounceWave, emojiLift: -6.0 * bounceWave,
              ),
            ),
          ),
        ),
        const SizedBox(height: 10),
        LayoutBuilder(builder: (BuildContext _, BoxConstraints c) {
          final Widget bar = StudioStageTransportBar(
            isPlaying: widget.isPlaying, shuttleRate: widget.shuttleRate, curMs: curMs, maxMs: maxMs,
            timecodeText: '${_formatTimecode(curMs)} / ${_formatTimecode(maxMs)}',
            canUndo: widget.controller.canUndo, canRedo: widget.controller.canRedo,
            onTogglePlay: widget.onTogglePlay, onScrubMs: widget.controller.setPlayheadMs,
            onUndo: widget.controller.undo, onRedo: widget.controller.redo,
          );
          return c.maxWidth < 360
              ? SingleChildScrollView(scrollDirection: Axis.horizontal, child: SizedBox(width: 360, child: bar))
              : bar;
        }),
      ]),
    );
  }

  Widget _buildStageHeader() {
    return LayoutBuilder(builder: (BuildContext _, BoxConstraints c) {
      final bool tight = c.maxWidth < 460;
      final Widget segmented = StudioSegmentedControl<StudioAspectRatio>(
        compact: true, selected: widget.aspectRatio, onChanged: widget.onSelectAspectRatio,
        items: StudioAspectRatio.values
            .map((StudioAspectRatio r) => StudioSegmentItem<StudioAspectRatio>(value: r, label: r.label))
            .toList(growable: false),
      );
      if (c.maxWidth < 340) {
        return SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
            StudioBadgePill(label: widget.selectedPreset.name, accent: StudioTokens.accentCyan, icon: Icons.subtitles_outlined),
            const SizedBox(width: 6),
            segmented,
          ]),
        );
      }
      return Row(children: <Widget>[
        Flexible(child: StudioBadgePill(label: widget.selectedPreset.name, accent: StudioTokens.accentCyan, icon: Icons.subtitles_outlined)),
        if (!tight && widget.selectedPreset.hasSfx) ...<Widget>[
          const SizedBox(width: 6),
          const StudioBadgePill(label: 'Auto-SFX', accent: StudioTokens.accentViolet, icon: Icons.graphic_eq_rounded),
        ],
        const Spacer(),
        segmented,
        if (!tight) ...<Widget>[
          const SizedBox(width: 6),
          SafeZoneSelectorButton(
            activeZone: _activeSafeZone, onSelectPlatform: widget.onSelectSafeZonePlatform, onToggleFallback: widget.onToggleSafeZone,
          ),
        ],
      ]);
    });
  }

  Widget _buildCanvasFrame({
    required double progress, required List<CaptionWord> phrase, required String activeEmoji,
    required int activePhraseIdx, required double emojiScale, required double emojiLift,
  }) {
    final List<String> displayWords = phrase.isEmpty
        ? const <String>['Build', 'viral', 'captions']
        : phrase.map((CaptionWord w) => w.text).toList(growable: false);
    final bool isLiveRust = _rustFrameActive && _rustFrameImage != null;

    return Container(
      decoration: BoxDecoration(
        gradient: StudioTokens.stageBackdrop, borderRadius: BorderRadius.circular(22),
        border: Border.all(color: StudioTokens.borderSpecular, width: 1.1),
        boxShadow: const <BoxShadow>[BoxShadow(color: Color(0x52000000), blurRadius: 34, offset: Offset(0, 14))],
      ),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(21),
        child: LayoutBuilder(builder: (BuildContext _, BoxConstraints box) {
          final double w = box.maxWidth;
          final double h = box.maxHeight;
          final double overlayTop = (_captionY * h - 42).clamp(16.0, math.max(16.0, h - 78.0));
          final double horizShift = (_captionX - 0.5) * w * 0.65;
          final Widget modePill = _isDraggingCaption
              ? _canvasHudPill('X ${(_captionX * 100).round()}% · Y ${(_captionY * 100).round()}%${(_snappedX || _snappedY) ? ' · SNAP' : ''}')
              : _canvasHudPill(
                  isLiveRust ? 'Rust GPU' : 'Fallback',
                  key: const ValueKey<String>('stage_render_mode_badge'),
                  dotColor: isLiveRust ? StudioTokens.accentMint : StudioTokens.accentAmber,
                );
          return Stack(fit: StackFit.expand, children: <Widget>[
            if (isLiveRust)
              RawImage(key: const ValueKey<String>('stage_rust_preview_image'), image: _rustFrameImage, fit: BoxFit.cover, filterQuality: FilterQuality.medium)
            else ...<Widget>[
              _ambientOrb(top: -40, right: -30, size: 170, color: StudioTokens.accentIndigo.withValues(alpha: 0.26)),
              _ambientOrb(bottom: -50, left: -30, size: 190, color: StudioTokens.accentCyan.withValues(alpha: 0.18)),
            ],
            Positioned(
              top: 0, left: 0, right: 0,
              child: LinearProgressIndicator(
                value: progress, minHeight: 2.5, backgroundColor: Colors.white12,
                valueColor: const AlwaysStoppedAnimation<Color>(StudioTokens.accentCyan),
              ),
            ),
            SafeZoneOverlay(platform: _activeSafeZone),
            MagneticSnapGuidesOverlay(
              showVerticalCenter: _isDraggingCaption && _snappedX,
              showHorizontalCenter: _isDraggingCaption && _snappedY,
            ),
            Positioned(
              top: 10, left: 10, right: 10,
              child: w < 230
                  ? SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[_canvasHudPill(widget.aspectRatio.resolution), const SizedBox(width: 4), modePill]),
                    )
                  : Row(mainAxisAlignment: MainAxisAlignment.spaceBetween, children: <Widget>[_canvasHudPill(widget.aspectRatio.resolution), modePill]),
            ),
            Positioned(
              left: 10, right: 10, top: overlayTop,
              child: Transform.translate(
                offset: Offset(horizShift, 0),
                child: _buildCaptionDragOverlay(
                  canvasSize: Size(w, h), displayWords: displayWords, activeEmoji: activeEmoji,
                  activePhraseIdx: activePhraseIdx, emojiScale: emojiScale, emojiLift: emojiLift,
                ),
              ),
            ),
          ]);
        }),
      ),
    );
  }

  Widget _buildCaptionDragOverlay({
    required Size canvasSize, required List<String> displayWords, required String activeEmoji,
    required int activePhraseIdx, required double emojiScale, required double emojiLift,
  }) {
    return GestureDetector(
      key: const ValueKey<String>('stage_caption_drag_target'),
      behavior: HitTestBehavior.opaque,
      onPanStart: (_) => _startCaptionDrag(),
      onPanUpdate: (DragUpdateDetails d) => _handleCaptionDrag(d, canvasSize),
      onPanEnd: (_) => _endCaptionDrag(),
      onPanCancel: _endCaptionDrag,
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 120),
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
        decoration: BoxDecoration(
          color: _isDraggingCaption ? Colors.white.withValues(alpha: 0.08) : Colors.transparent,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(
            color: _isDraggingCaption ? StudioTokens.accentCyan.withValues(alpha: 0.7) : Colors.transparent, width: 0.9,
          ),
        ),
        child: Column(mainAxisSize: MainAxisSize.min, children: <Widget>[
          Transform.translate(
            offset: Offset(0, emojiLift),
            child: Transform.scale(
              scale: emojiScale,
              child: activeEmoji.isNotEmpty
                  ? Text(activeEmoji, key: const ValueKey<String>('stage_active_emoji'), style: const TextStyle(fontSize: 22))
                  : Container(
                      padding: const EdgeInsets.all(5),
                      decoration: BoxDecoration(color: Colors.white.withValues(alpha: 0.1), shape: BoxShape.circle),
                      child: const Icon(Icons.auto_awesome_rounded, size: 13, color: StudioTokens.accentAmber),
                    ),
            ),
          ),
          const SizedBox(height: 6),
          LiveStyledCaptionText(preset: widget.selectedPreset, words: displayWords, activeIndex: activePhraseIdx, fontSize: 16),
        ]),
      ),
    );
  }

  Widget _ambientOrb({double? top, double? right, double? bottom, double? left, required double size, required Color color}) =>
      Positioned(
        top: top, right: right, bottom: bottom, left: left,
        child: Container(
          width: size, height: size,
          decoration: BoxDecoration(shape: BoxShape.circle, gradient: RadialGradient(colors: <Color>[color, Colors.transparent])),
        ),
      );

  Widget _canvasHudPill(String label, {Key? key, Color? dotColor}) => Container(
        key: key,
        padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
        decoration: BoxDecoration(
          color: Colors.black.withValues(alpha: 0.52),
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: StudioTokens.borderGlass, width: 0.7),
        ),
        child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
          if (dotColor != null) ...<Widget>[
            Container(width: 5, height: 5, decoration: BoxDecoration(color: dotColor, shape: BoxShape.circle)),
            const SizedBox(width: 4),
          ],
          Text(
            label, maxLines: 1, overflow: TextOverflow.ellipsis,
            style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 9.5, fontWeight: FontWeight.w600, letterSpacing: 0.3),
          ),
        ]),
      );
}
