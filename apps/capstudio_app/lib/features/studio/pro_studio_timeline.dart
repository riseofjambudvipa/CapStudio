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
import '../../core/theme/studio_glass_theme.dart';
import '../editor/editor_studio_controller.dart';
import 'pro_studio_timeline_painters.dart';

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
    this.inPointMs,
    this.outPointMs,
    this.snapEnabled = true,
    this.onToggleSnap,
    this.onClearRangeMarkers,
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
  final int? inPointMs;
  final int? outPointMs;
  final bool snapEnabled;
  final VoidCallback? onToggleSnap;
  final VoidCallback? onClearRangeMarkers;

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
    if (_selectedTrackClip != null) return null;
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
    if (trackWidth <= 0) return;
    int targetMs = ((dx / trackWidth).clamp(0.0, 1.0) * maxMs).round();
    if (widget.snapEnabled) {
      int bestDist = ((8.0 / trackWidth) * maxMs).round().clamp(40, 250) + 1;
      int snapped = targetMs;
      for (final int? c in <int?>[widget.inPointMs, widget.outPointMs, for (final CaptionWord w in widget.controller.words) ...<int>[w.startMs, w.endMs]]) {
        if (c != null && (c - targetMs).abs() < bestDist) { bestDist = (c - targetMs).abs(); snapped = c; }
      }
      targetMs = snapped;
    }
    widget.onScrub(targetMs);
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
                if (showLabels) const TimelineTrackLabelsColumn(labelWidth: _labelWidth),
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
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final bool canSplit = targetWord != null && targetWord.durationMs >= 100;
    final List<Widget> left = <Widget>[
      Icon(Icons.view_timeline_outlined, size: 14, color: adaptiveAccentInk(context, StudioTokens.accentCyan)),
      const SizedBox(width: 6),
      Text('Timeline', style: TextStyle(color: g.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w600)),
      const SizedBox(width: 8),
      StudioBadgePill(
        label: targetWord != null ? 'Clip: ${targetWord.text}' : '60 FPS · Rational64',
        accent: targetWord != null ? StudioTokens.accentCyan : StudioTokens.accentIndigo,
      ),
    ];
    final List<Widget> right = <Widget>[
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_split_btn'),
        icon: Icons.content_cut_rounded, label: 'Split', enabled: canSplit, onTap: _splitSelectedClip, tooltip: 'Split Selected Clip (S/B/C)',
      ),
      const SizedBox(width: 6),
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_delete_btn'),
        icon: Icons.delete_outline_rounded, label: 'Delete', accent: StudioTokens.accentRose,
        enabled: targetWord != null, onTap: _deleteSelectedClip, tooltip: 'Delete Selected Clip (X/Del)',
      ),
      const SizedBox(width: 10),
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_zoom_out_btn'),
        icon: Icons.remove_rounded, enabled: _zoom > 1.0, onTap: () => _adjustZoom(-0.5), tooltip: 'Zoom Out (-)',
      ),
      Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6),
        child: Text(
          '${_zoom.toStringAsFixed(1)}×', key: const ValueKey<String>('timeline_zoom_label'),
          style: TextStyle(color: g.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600),
        ),
      ),
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_zoom_in_btn'),
        icon: Icons.add_rounded, enabled: _zoom < 4.0, onTap: () => _adjustZoom(0.5), tooltip: 'Zoom In (=)',
      ),
      const SizedBox(width: 6),
      StudioGlassActionChip(
        key: const ValueKey<String>('timeline_zoom_fit_btn'),
        icon: Icons.fit_screen_rounded, label: 'Fit', enabled: _zoom > 1.0,
        onTap: () => _adjustZoom(1.0 - _zoom), tooltip: 'Zoom to Fit (0 / Shift+Z)',
      ),
      if (widget.onToggleSnap != null) ...<Widget>[
        const SizedBox(width: 6),
        StudioGlassActionChip(
          key: const ValueKey<String>('timeline_snap_toggle_btn'),
          icon: Icons.align_horizontal_center_rounded, label: 'Snap',
          active: widget.snapEnabled, onTap: widget.onToggleSnap, tooltip: 'Magnetic Snap (G / N)',
        ),
      ],
      if ((widget.inPointMs != null || widget.outPointMs != null) && widget.onClearRangeMarkers != null) ...<Widget>[
        const SizedBox(width: 6),
        StudioGlassActionChip(
          key: const ValueKey<String>('timeline_clear_io_btn'),
          icon: Icons.clear_rounded, label: 'I/O', active: true,
          accent: StudioTokens.accentAmber, onTap: widget.onClearRangeMarkers, tooltip: 'Clear In/Out Range (Alt+X / Shift+X)',
        ),
      ],
    ];

    return LayoutBuilder(builder: (BuildContext _, BoxConstraints c) {
      if (c.maxWidth < 720) {
        return SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[...left, const SizedBox(width: 10), ...right]),
        );
      }
      return Row(children: <Widget>[...left, const Spacer(), ...right]);
    });
  }

  Widget _buildTrackCanvas({required double trackWidth, required int maxMs, required double playheadRatio}) {
    final double playheadX = (trackWidth * playheadRatio).clamp(0.0, trackWidth - 2);
    return Stack(children: <Widget>[
      Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: <Widget>[
        Semantics(
          label: 'Timeline timecode ruler',
          hint: 'Tap or drag to scrub playhead',
          child: Tooltip(
            message: 'Scrub timeline',
            child: GestureDetector(
              key: const ValueKey<String>('timeline_scrub_ruler'),
              behavior: HitTestBehavior.opaque,
              onTapDown: (TapDownDetails d) => _scrubFromLocalDx(d.localPosition.dx, trackWidth, maxMs),
              onHorizontalDragUpdate: (DragUpdateDetails d) => _scrubFromLocalDx(d.localPosition.dx, trackWidth, maxMs),
              child: SizedBox(height: 18, child: RepaintBoundary(child: CustomPaint(painter: TimelineTimecodeRulerPainter(maxMs: maxMs, zoom: _zoom)))),
            ),
          ),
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
      if (widget.inPointMs != null || widget.outPointMs != null)
        Builder(builder: (BuildContext _) {
          final int startMs = (widget.inPointMs ?? 0).clamp(0, maxMs);
          final int endMs = (widget.outPointMs ?? maxMs).clamp(startMs, maxMs);
          final double leftX = (startMs / maxMs) * trackWidth;
          final double spanW = math.max(4.0, ((endMs - startMs) / maxMs) * trackWidth);
          return Positioned(
            key: const ValueKey<String>('timeline_io_range_overlay'),
            left: leftX.clamp(0.0, math.max(0.0, trackWidth - 4.0)),
            width: spanW.clamp(4.0, trackWidth),
            top: 0, bottom: 0,
            child: IgnorePointer(
              child: Container(
                decoration: BoxDecoration(
                  color: StudioTokens.accentAmber.withValues(alpha: 0.12),
                  border: const Border.symmetric(
                    vertical: BorderSide(color: StudioTokens.accentAmber, width: 1.5),
                  ),
                ),
              ),
            ),
          );
        }),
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
            child: Semantics(
              button: true,
              selected: selected,
              label: 'Caption word ${w.text}',
              child: Tooltip(
                message: 'Jump to "${w.text}"',
                child: GestureDetector(
                  key: ValueKey<String>('timeline_word_clip_${w.id}'),
                  onTap: () { setState(() { _selectedWordId = w.id; _selectedTrackClip = null; }); widget.onScrub(w.startMs); },
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 5), alignment: AlignmentDirectional.centerStart,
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
            ),
          ),
        );
        }).toList(growable: false),
      ),
    );
  }

  Widget _buildStaticTrack(String trackId, Color color, List<String> segments) {
    return TimelineStaticTrackRow(
      trackId: trackId,
      color: color,
      segments: segments,
      selectedTrackClip: _selectedTrackClip,
      onSelectClip: (String clipKey) => setState(() {
        _selectedTrackClip = clipKey;
        _selectedWordId = null;
      }),
    );
  }

  Widget _buildAudioWaveformTrack({required double playheadRatio, required double trackWidth, required int maxMs}) {
    final List<double>? peaks = _activeWaveformPeaks;
    final bool hasLivePeaks = peaks != null && peaks.isNotEmpty;
    return Semantics(
      label: 'Audio waveform scrubber',
      hint: 'Tap or drag to scrub audio',
      child: Tooltip(
        message: 'Scrub audio waveform',
        child: GestureDetector(
          onTapDown: (TapDownDetails d) => _scrubFromLocalDx(d.localPosition.dx, trackWidth, maxMs),
          onHorizontalDragUpdate: (DragUpdateDetails d) => _scrubFromLocalDx(d.localPosition.dx, trackWidth, maxMs),
          child: Container(
            key: const ValueKey<String>('timeline_audio_waveform'),
        height: 20,
        decoration: BoxDecoration(
          color: StudioTokens.accentMint.withValues(alpha: 0.11), borderRadius: BorderRadius.circular(6),
          border: Border.all(color: StudioTokens.accentMint.withValues(alpha: 0.38), width: 0.75),
        ),
        child: ClipRRect(
          borderRadius: BorderRadius.circular(5.5),
          child: RepaintBoundary(
            child: CustomPaint(
              key: ValueKey<String>(hasLivePeaks ? 'timeline_audio_waveform_live' : 'timeline_audio_waveform_fallback'),
              painter: TimelineAudioWaveformPainter(playheadRatio: playheadRatio, peaks: peaks),
            ),
          ),
        ),
      ),
    ),
    ),
    );
  }
}
