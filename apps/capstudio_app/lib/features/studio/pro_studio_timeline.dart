// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Interactive macOS Liquid Glass 4-Track NLE Timeline Dock
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_timeline.dart
// Purpose:     Interactive 4-track NLE timeline (V1 Video, T1 Captions,
//              B1 B-Roll, A1 Audio) with horizontal zoom, interactive playhead
//              scrubbing ruler, live Rust FFI audio waveform peaks, and clip
//              Split/Delete wired to EditorStudioController & FFI.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:async';
import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_native_bridge.dart';
import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';

/// Curved macOS Liquid Glass multi-track NLE timeline dock.
class ProStudioTimelineDock extends StatefulWidget {
  const ProStudioTimelineDock({
    super.key,
    required this.controller,
    required this.onScrub,
    this.nativeSession,
    this.trackAreaHeight = 112.0,
    this.zoom,
    this.onZoomChanged,
    this.liveWaveformPeaks,
    this.audioPath,
    this.engineService,
  });

  final EditorStudioController controller;
  final ValueChanged<int> onScrub;
  final CapStudioEngineSession? nativeSession;
  final double trackAreaHeight;
  final double? zoom;
  final ValueChanged<double>? onZoomChanged;
  final List<double>? liveWaveformPeaks;
  final String? audioPath;
  final CapStudioEngineService? engineService;

  @override
  State<ProStudioTimelineDock> createState() => _ProStudioTimelineDockState();
}

class _ProStudioTimelineDockState extends State<ProStudioTimelineDock> {
  double _localZoom = 1.0;
  String? _selectedWordId;
  String? _selectedTrackClip;
  List<double>? _fetchedWaveformPeaks;
  int _waveformRequestId = 0;

  static const double _labelWidth = 74;

  double get _zoom => (widget.zoom ?? _localZoom).clamp(1.0, 4.0);

  List<double>? get _activeWaveformPeaks =>
      (widget.liveWaveformPeaks != null && widget.liveWaveformPeaks!.isNotEmpty)
          ? widget.liveWaveformPeaks
          : _fetchedWaveformPeaks;

  @override
  void initState() {
    super.initState();
    widget.engineService?.addListener(_onEngineChanged);
    _syncWaveformFromAudio();
  }

  @override
  void didUpdateWidget(covariant ProStudioTimelineDock oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.engineService != widget.engineService) {
      oldWidget.engineService?.removeListener(_onEngineChanged);
      widget.engineService?.addListener(_onEngineChanged);
    }
    if (oldWidget.audioPath != widget.audioPath ||
        oldWidget.engineService != widget.engineService ||
        oldWidget.liveWaveformPeaks != widget.liveWaveformPeaks) {
      _syncWaveformFromAudio();
    }
  }

  @override
  void dispose() {
    _waveformRequestId++;
    widget.engineService?.removeListener(_onEngineChanged);
    super.dispose();
  }

  void _onEngineChanged() => _syncWaveformFromAudio();

  void _syncWaveformFromAudio() {
    if (widget.liveWaveformPeaks != null && widget.liveWaveformPeaks!.isNotEmpty) return;
    final String? path = widget.audioPath;
    final CapStudioEngineService? service = widget.engineService;
    if (path == null || path.isEmpty || service == null || !service.isNativeLoaded) {
      if (_fetchedWaveformPeaks != null && mounted) setState(() => _fetchedWaveformPeaks = null);
      return;
    }
    unawaited(_fetchWaveformPeaks(path, service));
  }

  Future<void> _fetchWaveformPeaks(String path, CapStudioEngineService service) async {
    final int reqId = ++_waveformRequestId;
    try {
      final WaveformPeaksResult result = await service.extractWaveformPeaks(path, bucketCount: 64);
      if (!mounted || reqId != _waveformRequestId || !result.ok || result.peaks.isEmpty) return;
      final List<double> normalized = result.peaks.map((WaveformPeakBucket b) {
        final double peak = math.max(b.max.abs(), b.min.abs());
        return (peak > 0.0 ? peak : b.rms).clamp(0.0, 1.0);
      }).toList(growable: false);
      setState(() => _fetchedWaveformPeaks = normalized);
    } catch (_) {
      // Retain stylized fallback waveform if native extraction fails.
    }
  }

  void _adjustZoom(double delta) {
    final double next = (_zoom + delta).clamp(1.0, 4.0);
    if (widget.onZoomChanged != null) { widget.onZoomChanged!(next); }
    else { setState(() => _localZoom = next); }
  }

  CaptionWord? _resolveTargetWord() {
    if (_selectedWordId != null) {
      for (final CaptionWord w in widget.controller.words) {
        if (w.id == _selectedWordId) return w;
      }
    }
    return widget.controller.activeWord;
  }

  void _splitSelectedClip() {
    final CaptionWord? target = _resolveTargetWord();
    if (target != null && widget.controller.splitWord(target.id)) {
      _dispatchNativeTimelineCommand('split_clip', target.id);
      setState(() => _selectedWordId = target.id);
    }
  }

  void _deleteSelectedClip() {
    final CaptionWord? target = _resolveTargetWord();
    if (target != null && widget.controller.deleteWord(target.id)) {
      _dispatchNativeTimelineCommand('delete_clip', target.id);
      setState(() => _selectedWordId = null);
    }
  }

  void _dispatchNativeTimelineCommand(String action, String clipId) {
    final CapStudioEngineSession? session = widget.nativeSession;
    if (session == null || session.isDisposed) return;
    try {
      session.executeCommand(<String, Object?>{
        'command': action, 'clip_id': clipId, 'playhead_ms': widget.controller.playheadMs,
      });
    } catch (_) {
      // Best-effort bridge sync alongside Flutter controller state.
    }
  }

  void _scrubFromLocalDx(double dx, double trackWidth, int maxMs) {
    if (trackWidth > 0) widget.onScrub(((dx / trackWidth).clamp(0.0, 1.0) * maxMs).round());
  }

  @override
  Widget build(BuildContext context) {
    final int maxMs = widget.controller.totalDurationMs.clamp(1, 600000);
    final double ratio = (widget.controller.playheadMs / maxMs).clamp(0.0, 1.0);
    final CaptionWord? targetWord = _resolveTargetWord();
    final double safeTrackHeight = widget.trackAreaHeight.clamp(104.0, 320.0);

    return StudioGlassPanel(
      radius: 20, padding: const EdgeInsets.fromLTRB(14, 10, 14, 10),
      color: StudioTokens.bgWindow, borderColor: StudioTokens.borderGlass,
      child: Column(
        mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          _buildTimelineToolbar(targetWord: targetWord),
          const SizedBox(height: 8),
          SizedBox(
            height: safeTrackHeight,
            child: LayoutBuilder(builder: (BuildContext _, BoxConstraints c) {
              final bool showLabels = c.maxWidth >= 140;
              final double baseW = (c.maxWidth - (showLabels ? _labelWidth : 0)).clamp(60, 4000);
              final double zoomedW = baseW * _zoom;
              return Row(crossAxisAlignment: CrossAxisAlignment.stretch, children: <Widget>[
                if (showLabels) _buildTrackLabelsColumn(),
                Expanded(
                  child: SingleChildScrollView(
                    scrollDirection: Axis.horizontal,
                    child: SizedBox(
                      width: zoomedW,
                      child: _buildTrackCanvas(trackWidth: zoomedW, maxMs: maxMs, playheadRatio: ratio),
                    ),
                  ),
                ),
              ]);
            }),
          ),
        ],
      ),
    );
  }

  Widget _buildTimelineToolbar({required CaptionWord? targetWord}) {
    final bool canSplit = targetWord != null && targetWord.durationMs >= 100;
    final List<Widget> left = <Widget>[
      const Icon(Icons.view_timeline_outlined, size: 14, color: StudioTokens.accentCyan),
      const SizedBox(width: 6),
      const Text('Timeline', style: TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w600)),
      const SizedBox(width: 8),
      StudioBadgePill(
        label: targetWord != null ? 'Clip: ${targetWord.text}' : '60 FPS · Rational64',
        accent: targetWord != null ? StudioTokens.accentCyan : StudioTokens.accentIndigo,
      ),
    ];
    final List<Widget> right = <Widget>[
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_split_btn'),
        icon: Icons.content_cut_rounded, label: 'Split', enabled: canSplit, onTap: _splitSelectedClip, tooltip: 'Split Selected Clip',
      ),
      const SizedBox(width: 6),
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_delete_btn'),
        icon: Icons.delete_outline_rounded, label: 'Delete', accent: StudioTokens.accentRose,
        enabled: targetWord != null, onTap: _deleteSelectedClip, tooltip: 'Delete Selected Clip',
      ),
      const SizedBox(width: 10),
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_zoom_out_btn'),
        icon: Icons.remove_rounded, enabled: _zoom > 1.0, onTap: () => _adjustZoom(-0.5), tooltip: 'Zoom Out',
      ),
      Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6),
        child: Text(
          '${_zoom.toStringAsFixed(1)}×', key: const ValueKey<String>('timeline_zoom_label'),
          style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600),
        ),
      ),
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_zoom_in_btn'),
        icon: Icons.add_rounded, enabled: _zoom < 4.0, onTap: () => _adjustZoom(0.5), tooltip: 'Zoom In',
      ),
    ];

    return LayoutBuilder(builder: (BuildContext _, BoxConstraints c) {
      if (c.maxWidth < 460) {
        return SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[...left, const SizedBox(width: 10), ...right]),
        );
      }
      return Row(children: <Widget>[...left, const Spacer(), ...right]);
    });
  }

  Widget _buildTrackLabelsColumn() {
    const List<({String name, Color dot})> lanes = <({String name, Color dot})>[
      (name: 'V1 Video', dot: StudioTokens.accentIndigo),
      (name: 'T1 Captions', dot: StudioTokens.accentCyan),
      (name: 'B1 B-Roll', dot: StudioTokens.accentViolet),
      (name: 'A1 Audio', dot: StudioTokens.accentMint),
    ];
    return SizedBox(
      width: _labelWidth,
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: <Widget>[
        const SizedBox(height: 18),
        Expanded(
          child: Column(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: lanes.map((({String name, Color dot}) lane) => SizedBox(
              height: 20,
              child: Row(children: <Widget>[
                Container(width: 5, height: 5, decoration: BoxDecoration(color: lane.dot, shape: BoxShape.circle)),
                const SizedBox(width: 5),
                Expanded(
                  child: Text(
                    lane.name, maxLines: 1, overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9.5, fontWeight: FontWeight.w600),
                  ),
                ),
              ]),
            )).toList(growable: false),
          ),
        ),
      ]),
    );
  }

  Widget _buildTrackCanvas({required double trackWidth, required int maxMs, required double playheadRatio}) {
    final double playheadX = (trackWidth * playheadRatio).clamp(0.0, trackWidth - 2);
    return Stack(children: <Widget>[
      Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: <Widget>[
        GestureDetector(
          key: const ValueKey<String>('timeline_scrub_ruler'),
          behavior: HitTestBehavior.opaque,
          onTapDown: (TapDownDetails d) => _scrubFromLocalDx(d.localPosition.dx, trackWidth, maxMs),
          onHorizontalDragUpdate: (DragUpdateDetails d) => _scrubFromLocalDx(d.localPosition.dx, trackWidth, maxMs),
          child: SizedBox(height: 18, child: CustomPaint(painter: _TimecodeRulerPainter(maxMs: maxMs, zoom: _zoom))),
        ),
        Expanded(
          child: Column(mainAxisAlignment: MainAxisAlignment.spaceBetween, children: <Widget>[
            _buildStaticTrack('v1', StudioTokens.accentIndigo, const <String>['Main_Cam_4K_ProRes.mov']),
            _buildCaptionWordsTrack(trackWidth: trackWidth, maxMs: maxMs),
            _buildStaticTrack('b1', StudioTokens.accentViolet, const <String>['City_Drone_4K', 'Studio_Macro']),
            _buildAudioWaveformTrack(playheadRatio: playheadRatio, trackWidth: trackWidth, maxMs: maxMs),
          ]),
        ),
      ]),
      Positioned(
        left: playheadX, top: 0, bottom: 0,
        child: IgnorePointer(
          child: Column(children: <Widget>[
            Container(
              width: 8, height: 8,
              decoration: const BoxDecoration(
                color: StudioTokens.accentCyan, shape: BoxShape.circle,
                boxShadow: <BoxShadow>[BoxShadow(color: Color(0xAA22D3EE), blurRadius: 6)],
              ),
            ),
            Expanded(child: Container(width: 1.6, color: StudioTokens.accentCyan)),
          ]),
        ),
      ),
    ]);
  }

  Widget _buildCaptionWordsTrack({required double trackWidth, required int maxMs}) {
    final List<CaptionWord> words = widget.controller.words;
    if (words.isEmpty) return _buildStaticTrack('t1_empty', StudioTokens.accentCyan, const <String>['No Captions']);
    return SizedBox(
      height: 20,
      child: Stack(
        children: words.map((CaptionWord w) {
          final double left = (w.startMs / maxMs) * trackWidth;
          final double width = math.max(22.0, ((w.endMs - w.startMs) / maxMs) * trackWidth - 2);
          final bool selected = w.id == _selectedWordId;
          final bool active = widget.controller.activeWord?.id == w.id;
          return Positioned(
            left: left.clamp(0.0, math.max(0.0, trackWidth - 22)),
            width: width.clamp(22.0, trackWidth), top: 0, bottom: 0,
            child: GestureDetector(
              key: ValueKey<String>('timeline_word_clip_${w.id}'),
              onTap: () { setState(() { _selectedWordId = w.id; _selectedTrackClip = null; }); widget.onScrub(w.startMs); },
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 5), alignment: Alignment.centerLeft,
                decoration: BoxDecoration(
                  color: StudioTokens.accentCyan.withValues(alpha: selected ? 0.30 : (active ? 0.22 : 0.13)),
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(
                    color: selected ? StudioTokens.accentCyan : StudioTokens.accentCyan.withValues(alpha: active ? 0.72 : 0.38),
                    width: selected ? 1.2 : 0.75,
                  ),
                ),
                child: Text(
                  w.text, maxLines: 1, overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 9.5, fontWeight: FontWeight.w600),
                ),
              ),
            ),
          );
        }).toList(growable: false),
      ),
    );
  }

  Widget _buildStaticTrack(String trackId, Color color, List<String> segments) {
    return SizedBox(
      height: 20,
      child: Row(
        children: segments.asMap().entries.map((MapEntry<int, String> e) {
          final String clipKey = '${trackId}_${e.key}';
          final bool selected = _selectedTrackClip == clipKey;
          return Expanded(
            child: GestureDetector(
              onTap: () => setState(() { _selectedTrackClip = clipKey; _selectedWordId = null; }),
              child: Container(
                margin: const EdgeInsets.only(right: 4), padding: const EdgeInsets.symmetric(horizontal: 7),
                alignment: Alignment.centerLeft,
                decoration: BoxDecoration(
                  color: color.withValues(alpha: selected ? 0.28 : 0.14), borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: color.withValues(alpha: selected ? 0.9 : 0.42), width: selected ? 1.15 : 0.75),
                ),
                child: Text(
                  e.value, maxLines: 1, overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 9.5, fontWeight: FontWeight.w500),
                ),
              ),
            ),
          );
        }).toList(growable: false),
      ),
    );
  }

  Widget _buildAudioWaveformTrack({required double playheadRatio, required double trackWidth, required int maxMs}) {
    final List<double>? peaks = _activeWaveformPeaks;
    final bool hasLivePeaks = peaks != null && peaks.isNotEmpty;
    return GestureDetector(
      onTapDown: (TapDownDetails d) => _scrubFromLocalDx(d.localPosition.dx, trackWidth, maxMs),
      child: Container(
        key: const ValueKey<String>('timeline_audio_waveform'),
        height: 20,
        decoration: BoxDecoration(
          color: StudioTokens.accentMint.withValues(alpha: 0.11), borderRadius: BorderRadius.circular(6),
          border: Border.all(color: StudioTokens.accentMint.withValues(alpha: 0.38), width: 0.75),
        ),
        child: ClipRRect(
          borderRadius: BorderRadius.circular(5.5),
          child: CustomPaint(
            key: ValueKey<String>(hasLivePeaks ? 'timeline_audio_waveform_live' : 'timeline_audio_waveform_fallback'),
            painter: _AudioWaveformPainter(playheadRatio: playheadRatio, peaks: peaks),
          ),
        ),
      ),
    );
  }
}

class _TimecodeRulerPainter extends CustomPainter {
  const _TimecodeRulerPainter({required this.maxMs, required this.zoom});
  final int maxMs;
  final double zoom;

  @override
  void paint(Canvas canvas, Size size) {
    final int ticks = (6 * zoom).round().clamp(4, 24);
    final Paint majorP = Paint()..color = StudioTokens.borderSpecular..strokeWidth = 0.8;
    final Paint minorP = Paint()..color = StudioTokens.borderGlass..strokeWidth = 0.6;
    for (int i = 0; i <= ticks; i++) {
      final double x = (i / ticks) * size.width;
      final bool major = i % 2 == 0;
      canvas.drawLine(Offset(x, major ? 6 : 11), Offset(x, size.height - 1), major ? majorP : minorP);
      if (major && i < ticks) {
        final double sec = ((i / ticks) * maxMs) / 1000.0;
        final TextPainter tp = TextPainter(
          text: TextSpan(
            text: '${sec.toStringAsFixed(1)}s',
            style: const TextStyle(color: StudioTokens.textMuted, fontSize: 8.5, fontWeight: FontWeight.w500),
          ),
          textDirection: TextDirection.ltr,
        )..layout();
        tp.paint(canvas, Offset(x + 3, 1));
      }
    }
  }

  @override
  bool shouldRepaint(covariant _TimecodeRulerPainter old) => old.maxMs != maxMs || old.zoom != zoom;
}

class _AudioWaveformPainter extends CustomPainter {
  const _AudioWaveformPainter({required this.playheadRatio, this.peaks});
  final double playheadRatio;
  final List<double>? peaks;

  @override
  void paint(Canvas canvas, Size size) {
    final int bars = (size.width / 4.2).floor().clamp(16, 180);
    final double step = size.width / bars;
    final double midY = size.height / 2;
    final List<double>? live = peaks;
    final bool useLive = live != null && live.isNotEmpty;
    for (int i = 0; i < bars; i++) {
      final double env = useLive
          ? live[((i / bars) * live.length).floor().clamp(0, live.length - 1)].clamp(0.08, 1.0)
          : (math.sin(i * 0.68).abs() * 0.65) + (math.cos(i * 1.37).abs() * 0.35);
      final double barH = (size.height * 0.78 * env).clamp(3.0, size.height - 4);
      final Paint p = Paint()
        ..color = (i / bars) <= playheadRatio ? StudioTokens.accentMint : StudioTokens.accentMint.withValues(alpha: 0.42)
        ..strokeWidth = 2.0
        ..strokeCap = StrokeCap.round;
      final double x = i * step + step * 0.5;
      canvas.drawLine(Offset(x, midY - barH / 2), Offset(x, midY + barH / 2), p);
    }
  }

  @override
  bool shouldRepaint(covariant _AudioWaveformPainter old) =>
      (old.playheadRatio - playheadRatio).abs() > 0.004 || !identical(old.peaks, peaks);
}
