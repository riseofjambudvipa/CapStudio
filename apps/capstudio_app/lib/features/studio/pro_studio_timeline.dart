// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Minimal macOS Liquid Glass Multi-Track Timeline Dock
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_timeline.dart
// Purpose:     Refined curved glass 4-track NLE timeline dock (V1 Video,
//              T1 Captions, B1 B-Roll, A1 Audio) with timecode ticks and
//              precision cyan playhead needle.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';

/// Curved macOS glass multi-track NLE timeline dock.
class ProStudioTimelineDock extends StatelessWidget {
  /// Creates the multi-track timeline dock.
  const ProStudioTimelineDock({
    super.key,
    required this.controller,
    required this.onScrub,
  });

  final EditorStudioController controller;
  final ValueChanged<int> onScrub;

  @override
  Widget build(BuildContext context) {
    final int maxMs = controller.totalDurationMs.clamp(1, 600000);
    final double ratio = (controller.playheadMs / maxMs).clamp(0.0, 1.0);
    return StudioGlassPanel(
      radius: 18,
      padding: const EdgeInsets.fromLTRB(14, 10, 14, 10),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderGlass,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(
            children: <Widget>[
              const Icon(
                Icons.view_timeline_outlined,
                size: 14,
                color: StudioTokens.accentCyan,
              ),
              const SizedBox(width: 6),
              const Text(
                'Timeline',
                style: TextStyle(
                  color: StudioTokens.textPrimary,
                  fontSize: 11.5,
                  fontWeight: FontWeight.w600,
                ),
              ),
              const SizedBox(width: 8),
              const StudioBadgePill(
                label: '60 FPS · Rational64',
                accent: StudioTokens.accentIndigo,
              ),
              const Spacer(),
              Text(
                '00:00    00:01    00:02    00:03',
                style: TextStyle(
                  color: StudioTokens.textMuted.withValues(alpha: 0.75),
                  fontSize: 10,
                  fontWeight: FontWeight.w500,
                ),
              ),
            ],
          ),
          const SizedBox(height: 8),
          SizedBox(
            height: 92,
            child: LayoutBuilder(
              builder: (BuildContext _, BoxConstraints constraints) {
                const double labelW = 72;
                final double trackW =
                    (constraints.maxWidth - labelW).clamp(40, 4000);
                final double playheadX = labelW + trackW * ratio;
                return Stack(
                  children: <Widget>[
                    Column(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: <Widget>[
                        _trackRow(
                          label: 'V1 Video',
                          color: StudioTokens.accentIndigo,
                          segments: const <String>['Main_Cam_9x16.mp4'],
                        ),
                        _trackRow(
                          label: 'T1 Captions',
                          color: StudioTokens.accentCyan,
                          segments: controller.words
                              .take(6)
                              .map((w) => w.text)
                              .toList(growable: false),
                        ),
                        _trackRow(
                          label: 'B1 B-Roll',
                          color: StudioTokens.accentViolet,
                          segments: const <String>[
                            'City_Drone_4K',
                            'Studio_Closeup',
                          ],
                        ),
                        _trackRow(
                          label: 'A1 Audio',
                          color: StudioTokens.accentMint,
                          segments: const <String>[
                            'Impact Boom',
                            'Soft Pop',
                            'Whoosh',
                            'Chime',
                          ],
                        ),
                      ],
                    ),
                    Positioned(
                      left: playheadX.clamp(labelW, constraints.maxWidth - 2),
                      top: 0,
                      bottom: 0,
                      child: Column(
                        children: <Widget>[
                          Container(
                            width: 7,
                            height: 7,
                            decoration: const BoxDecoration(
                              color: StudioTokens.accentCyan,
                              shape: BoxShape.circle,
                            ),
                          ),
                          Expanded(
                            child: Container(
                              width: 1.6,
                              decoration: const BoxDecoration(
                                color: StudioTokens.accentCyan,
                                boxShadow: <BoxShadow>[
                                  BoxShadow(
                                    color: Color(0x8822D3EE),
                                    blurRadius: 6,
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                );
              },
            ),
          ),
        ],
      ),
    );
  }

  Widget _trackRow({
    required String label,
    required Color color,
    required List<String> segments,
  }) {
    final List<String> safe =
        segments.isEmpty ? const <String>['Clip'] : segments;
    return SizedBox(
      height: 19,
      child: Row(
        children: <Widget>[
          SizedBox(
            width: 72,
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(
                color: StudioTokens.textMuted,
                fontSize: 10,
                fontWeight: FontWeight.w600,
              ),
            ),
          ),
          Expanded(
            child: Row(
              children: safe.map((String seg) {
                return Expanded(
                  child: Container(
                    margin: const EdgeInsets.only(right: 4),
                    padding: const EdgeInsets.symmetric(horizontal: 7),
                    alignment: Alignment.centerLeft,
                    decoration: BoxDecoration(
                      color: color.withValues(alpha: 0.14),
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(
                        color: color.withValues(alpha: 0.42),
                        width: 0.7,
                      ),
                    ),
                    child: Text(
                      seg,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(
                        color: StudioTokens.textPrimary,
                        fontSize: 9.5,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
          ),
        ],
      ),
    );
  }
}
