// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Multi-Track Visual NLE Timeline Dock
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_timeline.dart
// Purpose:     Sleek Obsidian Glass 4-track NLE timeline (V1 Video, T1 Words,
//              B1 B-Roll, A1 SFX) with colored clip blocks and glowing playhead.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';

/// Multi-track visual NLE timeline dock for the 3-pane Pro Studio.
class ProStudioTimelineDock extends StatelessWidget {
  /// Creates the multi-track NLE timeline dock.
  const ProStudioTimelineDock({
    super.key,
    required this.controller,
  });

  final EditorStudioController controller;

  @override
  Widget build(BuildContext context) {
    final double ratio = (controller.playheadMs /
            controller.totalDurationMs.clamp(1, 600000))
        .clamp(0.0, 1.0);
    return StudioGlassPanel(
      padding: const EdgeInsets.all(10),
      radius: 14,
      color: StudioTokens.cardBg,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(
            children: <Widget>[
              const Icon(
                Icons.view_timeline_rounded,
                size: 16,
                color: StudioTokens.accentOrange,
              ),
              const SizedBox(width: 6),
              const Text(
                'MULTI-TRACK TIMELINE',
                style: TextStyle(
                  color: StudioTokens.textSecondary,
                  fontSize: 11,
                  fontWeight: FontWeight.w700,
                  letterSpacing: 0.8,
                ),
              ),
              const SizedBox(width: 12),
              const StudioBadgePill(
                label: '60 FPS · Rational64',
                accent: StudioTokens.accentEmerald,
              ),
              const Spacer(),
              Text(
                '${controller.words.length} caption tokens',
                style: const TextStyle(
                  color: StudioTokens.textMuted,
                  fontSize: 11,
                ),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Stack(
            children: <Widget>[
              Column(
                children: <Widget>[
                  _trackRow(
                    label: 'V1 Video',
                    color: StudioTokens.accentOrange,
                    segments: const <String>['Main_Cam_9x16.mp4 (1080p60)'],
                  ),
                  const SizedBox(height: 4),
                  _trackRow(
                    label: 'T1 Words',
                    color: StudioTokens.accentCyan,
                    segments: controller.words
                        .take(6)
                        .map((CaptionWord w) => w.text)
                        .toList(growable: false),
                  ),
                  const SizedBox(height: 4),
                  _trackRow(
                    label: 'B1 B-Roll',
                    color: StudioTokens.accentPink,
                    segments: const <String>[
                      'City_Drone_4K',
                      'Studio_Closeup',
                    ],
                  ),
                  const SizedBox(height: 4),
                  _trackRow(
                    label: 'A1 SFX',
                    color: StudioTokens.accentEmerald,
                    segments: const <String>[
                      'Impact Boom',
                      'Soft Pop',
                      'Whoosh Soft',
                      'Spark Chime',
                    ],
                  ),
                ],
              ),
              Positioned.fill(
                left: 82,
                child: FractionallySizedBox(
                  alignment: Alignment(-1.0 + (ratio * 2.0), 0),
                  widthFactor: 0.004,
                  child: Container(color: StudioTokens.accentOrange),
                ),
              ),
            ],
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
    return SizedBox(
      height: 22,
      child: Row(
        children: <Widget>[
          SizedBox(
            width: 76,
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(
                color: StudioTokens.textMuted,
                fontSize: 11,
                fontWeight: FontWeight.w600,
              ),
            ),
          ),
          const SizedBox(width: 6),
          Expanded(
            child: Row(
              children: segments.map((String seg) {
                return Expanded(
                  child: Container(
                    margin: const EdgeInsets.only(right: 3),
                    padding: const EdgeInsets.symmetric(horizontal: 6),
                    alignment: Alignment.centerLeft,
                    decoration: BoxDecoration(
                      color: color.withValues(alpha: 0.22),
                      borderRadius: BorderRadius.circular(5),
                      border: Border.all(color: color.withValues(alpha: 0.6)),
                    ),
                    child: Text(
                      seg,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(
                        color: StudioTokens.textPrimary,
                        fontSize: 10,
                        fontWeight: FontWeight.w600,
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
