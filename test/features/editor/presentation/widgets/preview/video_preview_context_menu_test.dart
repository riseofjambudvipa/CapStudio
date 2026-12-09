// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/preview/video_preview_context_menu.dart';

void main() {
  testWidgets('VideoPreviewContextMenu renders Crop, Replace, Video Fit, and Playback Speed', (tester) async {
    bool cropCalled = false;

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: Builder(
            builder: (context) {
              return ElevatedButton(
                onPressed: () {
                  VideoPreviewContextMenu.show(
                    context,
                    position: const Offset(100, 100),
                    currentFit: BoxFit.cover,
                    currentSpeed: 1.0,
                    onCropVideo: () => cropCalled = true,
                    onReplaceVideo: () {},
                    onVideoFitChanged: (_) {},
                    onPlaybackSpeedChanged: (_) {},
                  );
                },
                child: const Text('Open Menu'),
              );
            },
          ),
        ),
      ),
    );

    // Open context menu
    await tester.tap(find.text('Open Menu'));
    await tester.pumpAndSettle();

    // Verify all menu items
    expect(find.text('Crop Video'), findsOneWidget);
    expect(find.text('Replace Video'), findsOneWidget);
    expect(find.text('Video Fit'), findsOneWidget);
    expect(find.text('Playback Speed'), findsOneWidget);
    expect(find.text('Cover'), findsOneWidget);
    expect(find.text('1.0x'), findsOneWidget);

    // Test tapping Crop Video
    await tester.tap(find.text('Crop Video'));
    await tester.pumpAndSettle();
    expect(cropCalled, isTrue);
  });
}
