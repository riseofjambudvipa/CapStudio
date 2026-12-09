// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/video/hook_title_models.dart';
import 'package:capstudio/features/editor/presentation/widgets/hook_title_overlay.dart';

void main() {
  group('HookTitle Models & Service Tests', () {
    test('HookTitleConfig defaults and copyWith', () {
      const config = HookTitleConfig();
      expect(config.hasText, isFalse);
      expect(config.isVisible, isFalse);
      expect(config.text, isEmpty);
      expect(config.themeId, 'tiktok');
      expect(config.sizePct, 30.0);
      expect(config.positionYPct, 13.0);
      expect(config.durationSeconds, 2.5);

      final updated = config.copyWith(
        text: 'Custom Hook',
        themeId: 'neo',
        positionYPct: 20.0,
        isVisible: true,
      );

      expect(updated.text, 'Custom Hook');
      expect(updated.themeId, 'neo');
      expect(updated.positionYPct, 20.0);
      expect(updated.hasText, isTrue);
    });

    test('HookTitleConfig defaults to empty text and is not visible', () {
      const config = HookTitleConfig();
      expect(config.text, isEmpty);
      expect(config.isVisible, isFalse);
      expect(config.hasText, isFalse);
    });

    test('HookTitleConfig JSON serialization roundtrip', () {
      const original = HookTitleConfig(
        text: 'Viral Intro Hook 🚀',
        themeId: 'bold_impact',
        fontFamily: 'Montserrat',
        fontWeight: 'extrabold',
        fontColorHex: '#FACC15',
        backgroundColorHex: '#000000',
        sizePct: 35.0,
        positionYPct: 15.0,
        durationSeconds: 3.0,
        showForFullVideo: true,
        enableAnimation: false,
        isVisible: true,
      );

      final json = original.toJson();
      final restored = HookTitleConfig.fromJson(json);

      expect(restored.text, original.text);
      expect(restored.themeId, original.themeId);
      expect(restored.fontFamily, original.fontFamily);
      expect(restored.fontWeight, original.fontWeight);
      expect(restored.fontColorHex, original.fontColorHex);
      expect(restored.backgroundColorHex, original.backgroundColorHex);
      expect(restored.sizePct, original.sizePct);
      expect(restored.positionYPct, original.positionYPct);
      expect(restored.durationSeconds, original.durationSeconds);
      expect(restored.showForFullVideo, original.showForFullVideo);
      expect(restored.enableAnimation, original.enableAnimation);
      expect(restored.isVisible, original.isVisible);
    });

    test('All 17 creator themes are defined in catalog', () {
      expect(kHookTitleThemes.length, 17);
      final themeIds = kHookTitleThemes.map((t) => t.id).toSet();
      expect(
        themeIds.containsAll([
          'tiktok', 'pierre', 'neo', 'sam', 'molly', 'tina', 'steph',
          'kevin', 'kelly', 'mark', 'logan', 'enrico', 'mike', 'devin',
          'bold_impact', 'masi', 'ali',
        ]),
        isTrue,
      );
    });
  });

  group('HookTitleOverlay Widget Tests', () {
    testWidgets('Renders nothing when isVisible is false', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: Stack(
              children: [
                HookTitleOverlay(
                  currentTime: 1.0,
                  config: HookTitleConfig(text: 'Intro Hook', isVisible: false),
                  videoWidth: 360,
                  videoHeight: 640,
                ),
              ],
            ),
          ),
        ),
      );

      expect(find.text('Intro Hook'), findsNothing);
    });

    testWidgets('Renders nothing when currentTime exceeds duration and not showForFullVideo', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: Stack(
              children: [
                HookTitleOverlay(
                  currentTime: 5.0,
                  config: HookTitleConfig(text: 'Intro Hook', isVisible: true, durationSeconds: 2.5, showForFullVideo: false),
                  videoWidth: 360,
                  videoHeight: 640,
                ),
              ],
            ),
          ),
        ),
      );

      expect(find.text('Intro Hook'), findsNothing);
    });

    testWidgets('Renders Hook Title text when currentTime is within duration', (tester) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: Stack(
              children: [
                HookTitleOverlay(
                  currentTime: 1.0,
                  config: HookTitleConfig(
                    text: 'Live Hook Card Title',
                    isVisible: true,
                    durationSeconds: 3.0,
                    enableAnimation: false,
                  ),
                  videoWidth: 360,
                  videoHeight: 640,
                ),
              ],
            ),
          ),
        ),
      );

      expect(find.text('Live Hook Card Title'), findsOneWidget);
    });
  });
}
