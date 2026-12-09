// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/video/b_roll_models.dart';
import 'package:capstudio/features/editor/presentation/widgets/b_roll_overlay.dart';
import '../../../../test_environment.dart';

void main() {
  registerTestEnvironment(silenceLogs: true);

  group('BRollOverlay Widget Tests', () {
    const clipA = BRollClip(
      id: 'clip_a',
      mediaPath: 'test_cutaway.mp4',
      name: 'broll_cutaway.mp4',
      startTime: 2.0,
      endTime: 5.0,
    );

    const clipB = BRollClip(
      id: 'clip_b',
      mediaPath: 'test_office.mp4',
      name: 'office_footage.mp4',
      startTime: 6.0,
      endTime: 9.0,
    );

    testWidgets('renders empty when currentTime is outside clip bounds',
        (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: Stack(
              children: [
                BRollOverlay(
                  currentTime: 1.0,
                  bRollClips: [clipA, clipB],
                ),
              ],
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byIcon(Icons.movie_outlined), findsNothing);
      expect(find.text('broll_cutaway.mp4'), findsNothing);
    });

    testWidgets('renders Fullscreen Cutaway when within clip timestamp',
        (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: Stack(
              children: [
                BRollOverlay(
                  currentTime: 3.5,
                  bRollClips: [clipA, clipB],
                ),
              ],
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('broll_cutaway.mp4'), findsOneWidget);
      expect(find.byIcon(Icons.image_outlined), findsOneWidget);
    });
  });
}
