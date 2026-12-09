// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/video/editor_extended_prefs_service.dart';
import 'package:capstudio/features/exporter/data/ffmpeg_filters.dart';

void main() {
  group('CameraZoomCue & FFmpeg Zoom Filter Tests', () {
    test('scaleAt returns 1.0 outside cues and accurate curve inside cues', () {
      const cues = [
        CameraZoomCue(id: 'z1', startTime: 1.0, endTime: 3.0, presetId: 'punch_in'),
        CameraZoomCue(id: 'z2', startTime: 4.0, endTime: 6.0, presetId: 'snap_zoom'),
        CameraZoomCue(id: 'z3', startTime: 7.0, endTime: 9.0, presetId: 'slow_push_in'),
        CameraZoomCue(id: 'z4', startTime: 10.0, endTime: 12.0, presetId: 'slow_drift_out'),
      ];

      expect(CameraZoomCue.scaleAt(cues, 0.5), 1.0);
      expect(CameraZoomCue.scaleAt(cues, 3.5), 1.0);
      expect(CameraZoomCue.scaleAt(cues, 2.0), closeTo(1.35, 0.001));
      expect(CameraZoomCue.scaleAt(cues, 5.0), closeTo(1.65, 0.001));
      expect(CameraZoomCue.scaleAt(cues, 8.0), closeTo(1.10, 0.001));
      expect(CameraZoomCue.scaleAt(cues, 11.0), closeTo(1.10, 0.001));
    });

    test('CameraZoomCue JSON roundtrip and EditorExtendedPrefs persistence', () {
      const cue = CameraZoomCue(
        id: 'zoom_0',
        startTime: 2.5,
        endTime: 5.5,
        presetId: 'keyword_pop',
      );
      const prefs = EditorExtendedPrefs(zoomCues: [cue]);
      final restored = EditorExtendedPrefs.fromJson(prefs.toJson());
      expect(restored.zoomCues.length, 1);
      expect(restored.zoomCues.first, cue);
    });

    test('buildCameraZoomFilter generates empty string for empty/none cues and valid crop expression otherwise', () {
      expect(
        FfmpegFilterBuilder.buildCameraZoomFilter(
          const [],
          targetWidth: 1080,
          targetHeight: 1920,
        ),
        isEmpty,
      );
      expect(
        FfmpegFilterBuilder.buildCameraZoomFilter(
          const [CameraZoomCue(id: 'n', startTime: 0.0, endTime: 2.0, presetId: 'none')],
          targetWidth: 1080,
          targetHeight: 1920,
        ),
        isEmpty,
      );

      final filter = FfmpegFilterBuilder.buildCameraZoomFilter(
        const [
          CameraZoomCue(id: 'z1', startTime: 1.0, endTime: 3.0, presetId: 'punch_in'),
          CameraZoomCue(id: 'z2', startTime: 4.0, endTime: 6.0, presetId: 'slow_push_in'),
        ],
        targetWidth: 1080,
        targetHeight: 1920,
      );

      expect(filter, contains('scale=1080:1920'));
      expect(filter, contains('between(t,1.000,3.000)'));
      expect(filter, contains('between(t,4.000,6.000)'));
      expect(filter, contains("crop=w='trunc(iw/("));
    });
  });
}
