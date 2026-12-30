// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'compound_clips_card.dart';
import 'frame_cache_telemetry_card.dart';
import 'magnetic_trim_engine_card.dart';
import 'playhead_painter.dart';
import 'script_to_timeline_card.dart';
import 'smart_cache_plan_card.dart';
import 'timeline_controller.dart';

/// Adaptive zero-overflow CapStudio Timeline UI (`120x240dp` to `3840x2160dp`) with
/// a 120fps `RepaintBoundary` playhead overlay, live sound-synced caption style gallery,
/// and `<128 MiB` 6-platform GPU frame-cache ring telemetry.
class TimelineStudioScreen extends StatefulWidget {
  /// Creates the CapStudio Timeline Studio screen.
  const TimelineStudioScreen({
    super.key,
    this.controller,
    this.engineService,
  });

  /// Optional external controller for state inspection and testing.
  final TimelineUiController? controller;

  /// Optional live Rust FFI engine service for GPU frame-cache ring telemetry.
  final CapStudioEngineService? engineService;

  @override
  State<TimelineStudioScreen> createState() => _TimelineStudioScreenState();
}

class _TimelineStudioScreenState extends State<TimelineStudioScreen> {
  late final TimelineUiController _controller;
  late final bool _ownsController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? TimelineUiController();
  }

  @override
  void dispose() {
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;

    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, Widget? _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final double pad = isMicro ? 6 : 16;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(pad),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      _buildHeaderBar(context, isMicro: isMicro),
                      SizedBox(height: isMicro ? 6 : 12),
                      _buildTimelineViewport(context, colors, isMicro: isMicro),
                      SizedBox(height: isMicro ? 6 : 12),
                      _buildCaptionGallery(context, colors, isMicro: isMicro),
                      SizedBox(height: isMicro ? 6 : 12),
                      ValueListenableBuilder<double>(
                        valueListenable: _controller.playheadPosition,
                        builder: (BuildContext context, double pos, Widget? _) {
                          return FrameCacheTelemetryCard(
                            engineService: widget.engineService,
                            playheadFrame: (pos * 600).round(),
                          );
                        },
                      ),
                      SizedBox(height: isMicro ? 6 : 12),
                      SmartCachePlanCard(engineService: widget.engineService),
                      SizedBox(height: isMicro ? 6 : 12),
                      CompoundClipsCard(engineService: widget.engineService),
                      SizedBox(height: isMicro ? 6 : 12),
                      MagneticTrimEngineCard(engineService: widget.engineService),
                      SizedBox(height: isMicro ? 6 : 12),
                      ScriptToTimelineCard(engineService: widget.engineService),
                    ],
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }

  Widget _buildHeaderBar(BuildContext context, {required bool isMicro}) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'Timeline Studio',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: isMicro
              ? Theme.of(context).textTheme.titleSmall
              : Theme.of(context).textTheme.titleLarge,
        ),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            FilledButton.tonal(
              key: const Key('timeline_play_button'),
              onPressed: _controller.togglePlayback,
              child: Text(_controller.isPlaying ? 'Pause' : 'Play'),
            ),
            OutlinedButton(
              key: const Key('timeline_zoom_out_button'),
              onPressed: () => _controller.setZoom(_controller.zoom - 0.5),
              child: const Text('−'),
            ),
            OutlinedButton(
              key: const Key('timeline_zoom_in_button'),
              onPressed: () => _controller.setZoom(_controller.zoom + 0.5),
              child: const Text('+'),
            ),
            ValueListenableBuilder<double>(
              valueListenable: _controller.playheadPosition,
              builder: (BuildContext context, double pos, Widget? _) {
                final int pct = (pos * 100).round();
                return Text(
                  '$pct% · ${_controller.zoom.toStringAsFixed(1)}x',
                  key: const Key('timeline_position_label'),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.labelMedium,
                );
              },
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildTimelineViewport(
    BuildContext context,
    ColorScheme colors, {
    required bool isMicro,
  }) {
    final double trackHeight = isMicro ? 22 : 34;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Container(
          key: const Key('timeline_tracks_viewport'),
          padding: EdgeInsets.all(isMicro ? 4 : 8),
          decoration: BoxDecoration(
            color: colors.surfaceContainerHighest,
            borderRadius: BorderRadius.circular(8),
          ),
          child: Stack(
            children: <Widget>[
              Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  for (final TimelineTrackView track in _controller.tracks)
                    Padding(
                      padding: const EdgeInsets.symmetric(vertical: 3),
                      child: SizedBox(
                        height: trackHeight,
                        child: LayoutBuilder(
                          builder: (BuildContext context, BoxConstraints laneBox) {
                            return Stack(
                              children: <Widget>[
                                Container(
                                  decoration: BoxDecoration(
                                    color: colors.surface,
                                    borderRadius: BorderRadius.circular(4),
                                  ),
                                ),
                                for (final TimelineClipView clip in track.clips)
                                  PositionedDirectional(
                                    start: laneBox.maxWidth * clip.startFraction,
                                    width: (laneBox.maxWidth *
                                            (clip.endFraction - clip.startFraction))
                                        .clamp(8.0, laneBox.maxWidth),
                                    top: 2,
                                    bottom: 2,
                                    child: Container(
                                      padding: const EdgeInsets.symmetric(horizontal: 4),
                                      alignment: AlignmentDirectional.centerStart,
                                      decoration: BoxDecoration(
                                        color: Color(clip.colorValue),
                                        borderRadius: BorderRadius.circular(4),
                                      ),
                                      child: Text(
                                        clip.label,
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                        style: TextStyle(
                                          color: Colors.white,
                                          fontSize: isMicro ? 9 : 11,
                                        ),
                                      ),
                                    ),
                                  ),
                              ],
                            );
                          },
                        ),
                      ),
                    ),
                ],
              ),
              Positioned.fill(
                child: IgnorePointer(
                  child: RepaintBoundary(
                    key: const Key('timeline_playhead_repaint_boundary'),
                    child: CustomPaint(
                      painter: TimelinePlayheadPainter(
                        playheadListenable: _controller.playheadPosition,
                        color: colors.error,
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
        ValueListenableBuilder<double>(
          valueListenable: _controller.playheadPosition,
          builder: (BuildContext context, double pos, Widget? _) {
            return Semantics(
              slider: true,
              label: 'Timeline playhead position',
              value: '${(pos * 100).round()}%',
              child: Slider(
                key: const Key('timeline_scrub_slider'),
                min: 0.0,
                max: 1.0,
                value: pos,
                semanticFormatterCallback: (double v) => '${(v * 100).round()}%',
                onChanged: _controller.scrubPlayhead,
              ),
            );
          },
        ),
      ],
    );
  }

  Widget _buildCaptionGallery(
    BuildContext context,
    ColorScheme colors, {
    required bool isMicro,
  }) {
    final CaptionStyleOption active = _controller.activeCaptionStyle;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'Sound-Synced Caption Gallery',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: isMicro
              ? Theme.of(context).textTheme.labelLarge
              : Theme.of(context).textTheme.titleMedium,
        ),
        const SizedBox(height: 6),
        Container(
          key: const Key('timeline_caption_preview_card'),
          padding: EdgeInsets.all(isMicro ? 6 : 12),
          decoration: BoxDecoration(
            color: colors.surfaceContainerHigh,
            borderRadius: BorderRadius.circular(8),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(
                active.sampleLine,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: Color(active.highlightColorValue),
                  fontWeight: FontWeight.w700,
                  fontSize: isMicro ? 11 : 16,
                ),
              ),
              const SizedBox(height: 4),
              Text(
                '${active.name} · ${active.sfxBadge}',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: Theme.of(context).textTheme.labelSmall,
              ),
            ],
          ),
        ),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            for (final CaptionStyleOption opt in kCaptionStyleGallery)
              ChoiceChip(
                key: Key('caption_style_${opt.id}'),
                label: Text(opt.name),
                selected: _controller.selectedCaptionStyleId == opt.id,
                onSelected: (_) => _controller.selectCaptionStyle(opt.id),
              ),
          ],
        ),
      ],
    );
  }
}
