// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Desktop Three-Pane NLE Studio Layout
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_desktop_pane.dart
// Purpose:     Three-pane desktop workstation layout (icon rail, resizable
//              inspector pane, live preview stage, and collapsible timeline dock).
// Platforms:   Windows, macOS, Linux, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';
import 'pro_studio_timeline.dart';
import 'pro_studio_shell.dart';
import 'studio_split_pane.dart';

/// Desktop three-pane NLE layout extracted from [ProStudioWorkspace].
class ProStudioDesktopPane extends StatelessWidget {
  const ProStudioDesktopPane({
    super.key,
    required this.width,
    required this.height,
    required this.inspectorWidth,
    required this.timelineTrackHeight,
    required this.minTimelineTrackHeight,
    required this.isTimelineVisible,
    required this.timelineZoom,
    this.inPointMs,
    this.outPointMs,
    this.snapEnabled = true,
    this.onToggleSnap,
    this.onClearRangeMarkers,
    required this.activeTab,
    required this.visibleTabs,
    required this.controller,
    required this.engineService,
    required this.toolbar,
    required this.inspectorBody,
    required this.previewStage,
    required this.shortcutFooter,
    required this.onSelectTab,
    required this.onInspectorWidthChanged,
    required this.onTimelineTrackHeightChanged,
    required this.onTimelineZoomChanged,
  });

  final double width;
  final double height;
  final double? inspectorWidth;
  final double timelineTrackHeight;
  final double minTimelineTrackHeight;
  final bool isTimelineVisible;
  final double timelineZoom;
  final int? inPointMs;
  final int? outPointMs;
  final bool snapEnabled;
  final VoidCallback? onToggleSnap;
  final VoidCallback? onClearRangeMarkers;
  final ProInspectorTab activeTab;
  final List<ProInspectorTab> visibleTabs;
  final EditorStudioController controller;
  final CapStudioEngineService engineService;
  final Widget toolbar;
  final Widget inspectorBody;
  final Widget previewStage;
  final Widget shortcutFooter;
  final ValueChanged<ProInspectorTab> onSelectTab;
  final ValueChanged<double> onInspectorWidthChanged;
  final ValueChanged<double> onTimelineTrackHeightChanged;
  final ValueChanged<double> onTimelineZoomChanged;

  @override
  Widget build(BuildContext context) {
    final double defaultW = width >= 1440 ? 456.0 : 416.0;
    final double maxInspectorW = math.max(260.0, math.min(560.0, width - 460.0));
    final double inspectorW = (inspectorWidth ?? defaultW).clamp(240.0, maxInspectorW);
    final double maxTimelineTrackH = math.max(minTimelineTrackHeight, math.min(280.0, height * 0.42));
    final double timelineTrackH = timelineTrackHeight.clamp(minTimelineTrackHeight, maxTimelineTrackH);

    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 6, 12, 6),
      child: Column(
        children: <Widget>[
          Semantics(container: true, explicitChildNodes: true, label: 'Studio toolbar', child: toolbar),
          const SizedBox(height: 8),
          Expanded(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Semantics(
                  container: true,
                  explicitChildNodes: true,
                  label: 'Studio inspector navigation',
                  child: StudioIconRail<ProInspectorTab>(
                    selected: activeTab,
                    onSelect: onSelectTab,
                    items: visibleTabs
                        .map((ProInspectorTab t) => StudioRailItem<ProInspectorTab>(
                              value: t, icon: t.icon, label: t.label, tooltip: t.title,
                            ))
                        .toList(growable: false),
                  ),
                ),
                const SizedBox(width: 10),
                Semantics(
                  container: true,
                  explicitChildNodes: true,
                  label: 'Studio inspector panel',
                  child: SizedBox(
                    key: const ValueKey<String>('studio_inspector_pane'),
                    width: inspectorW,
                    child: StudioGlassPanel(
                      radius: 20,
                      padding: const EdgeInsets.all(14),
                      color: StudioTokens.bgWindow,
                      borderColor: StudioTokens.borderSpecular,
                      child: inspectorBody,
                    ),
                  ),
                ),
                StudioSplitDivider(
                  key: const ValueKey<String>('studio_vertical_splitter'),
                  axis: Axis.vertical,
                  onDragDelta: (double dx) => onInspectorWidthChanged((inspectorW + dx).clamp(240.0, maxInspectorW)),
                  onDoubleTap: () => onInspectorWidthChanged(defaultW),
                ),
                Expanded(
                  child: Semantics(
                    container: true,
                    explicitChildNodes: true,
                    label: 'Studio preview stage',
                    child: previewStage,
                  ),
                ),
              ],
            ),
          ),
          if (isTimelineVisible) ...<Widget>[
            StudioSplitDivider(
              key: const ValueKey<String>('studio_horizontal_splitter'),
              axis: Axis.horizontal,
              onDragDelta: (double dy) => onTimelineTrackHeightChanged(
                (timelineTrackH - dy).clamp(minTimelineTrackHeight, maxTimelineTrackH),
              ),
              onDoubleTap: () => onTimelineTrackHeightChanged(112.0),
            ),
            Semantics(
              container: true,
              explicitChildNodes: true,
              label: 'Studio timeline dock',
              child: ProStudioTimelineDock(
                key: const ValueKey<String>('studio_timeline_dock'),
                controller: controller,
                engineService: engineService,
                onScrub: controller.setPlayheadMs,
                trackAreaHeight: timelineTrackH,
                zoom: timelineZoom,
                onZoomChanged: onTimelineZoomChanged,
                inPointMs: inPointMs,
                outPointMs: outPointMs,
                snapEnabled: snapEnabled,
                onToggleSnap: onToggleSnap,
                onClearRangeMarkers: onClearRangeMarkers,
              ),
            ),
          ],
          const SizedBox(height: 6),
          shortcutFooter,
        ],
      ),
    );
  }
}
