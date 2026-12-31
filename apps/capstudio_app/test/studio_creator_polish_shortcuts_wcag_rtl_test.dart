// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/creator_polish_studio_card.dart';
import 'package:capstudio_app/features/content_tools/pro_studio_labs_sheet.dart';
import 'package:capstudio_app/features/editor/retention_progress_bar.dart';
import 'package:capstudio_app/features/studio/retention_voice_panel.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Widget _wrapStudio({
  required Widget child,
  StudioPalette? palette,
  TextDirection direction = TextDirection.ltr,
}) {
  final StudioPalette p = palette ?? StudioPalettes.paperLight;
  return MaterialApp(
    theme: p.toThemeData(),
    home: Directionality(
      textDirection: direction,
      child: Scaffold(body: SingleChildScrollView(child: child)),
    ),
  );
}

void main() {
  group('CreatorPolishStudioCard & ProStudioLabsSheet live FFI wiring', () {
    testWidgets('mounts chip #13, runs Eye-Contact/Dialogue/Viral actions, and has slider semantics',
        (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        _wrapStudio(
          child: ProStudioLabsSheet(
            engine: engine,
            l10n: CapStudioL10n('en'),
            palette: StudioPalettes.paperLight,
          ),
        ),
      );

      final Finder chip = find.byKey(const ValueKey<String>('pro_studio_lab_chip_13'));
      expect(chip, findsOneWidget);
      await tester.ensureVisible(chip);
      await tester.tap(chip);
      await tester.pumpAndSettle();

      expect(find.byType(CreatorPolishStudioCard), findsOneWidget);

      for (final String sliderKey in const <String>[
        'creator_polish_gaze_strength_slider',
        'creator_polish_gaze_shift_slider',
        'creator_polish_lufs_slider',
        'creator_polish_click_slider',
      ]) {
        final Slider slider = tester.widget<Slider>(find.byKey(ValueKey<String>(sliderKey)));
        expect(slider.semanticFormatterCallback, isNotNull);
      }

      await tester.tap(find.byKey(const ValueKey<String>('creator_polish_run_gaze_btn')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey<String>('creator_polish_run_dialogue_btn')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey<String>('creator_polish_run_viral_btn')));
      await tester.pump();

      expect(find.byKey(const ValueKey<String>('creator_polish_telemetry_box')), findsOneWidget);
      expect(find.textContaining('Gaze:'), findsOneWidget);
      expect(find.textContaining('Dialogue:'), findsOneWidget);
      expect(find.textContaining('Viral Cut:'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('zero overflow at 120x240 Arabic RTL and 3840x2160 PaperLight',
        (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      tester.view.physicalSize = const Size(120, 240);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        _wrapStudio(
          direction: TextDirection.rtl,
          child: CreatorPolishStudioCard(
            engine: engine,
            l10n: CapStudioL10n('ar'),
            palette: StudioPalettes.paperLight,
          ),
        ),
      );
      await tester.pump();
      expect(tester.takeException(), isNull);

      tester.view.physicalSize = const Size(3840, 2160);
      await tester.pump();
      expect(tester.takeException(), isNull);
    });
  });

  group('Pro NLE Shortcuts (Shift+,/. , Shift+V/T, Alt+Shift+Space) & Focus Guards', () {
    testWidgets('fires new shortcuts when focused and blocks them inside TextField or overlay',
        (WidgetTester tester) async {
      final FocusNode hostFocus = FocusNode();
      final FocusNode textFocus = FocusNode();
      addTearDown(hostFocus.dispose);
      addTearDown(textFocus.dispose);

      int largeNudgeSum = 0;
      int playInToOutCount = 0;
      int toggleCaptionsCount = 0;
      int toggleTimelineCount = 0;
      bool overlayOpen = false;

      Widget buildHost() => MaterialApp(
            theme: StudioPalettes.paperLight.toThemeData(),
            home: Scaffold(
              body: StudioShortcutHost(
                focusNode: hostFocus,
                isShortcutsOverlayOpen: overlayOpen,
                onTogglePlayPause: () {},
                onShuttleReverse: () {},
                onShuttlePause: () {},
                onShuttleForward: () {},
                onStepBackward: () {},
                onStepForward: () {},
                onUndo: () {},
                onRedo: () {},
                onZoomTimelineToFit: () {},
                onToggleShortcutsOverlay: () {},
                onDismissShortcutsOverlay: () {},
                onNudgeFrameLarge: (int dir) => largeNudgeSum += dir,
                onPlayInToOut: () => playInToOutCount += 1,
                onToggleCaptionsVisible: () => toggleCaptionsCount += 1,
                onToggleTimeline: () => toggleTimelineCount += 1,
                child: Column(
                  children: <Widget>[
                    TextField(focusNode: textFocus),
                    if (overlayOpen)
                      SizedBox(
                        height: 400,
                        width: 480,
                        child: Stack(
                          children: <Widget>[
                            StudioShortcutsOverlay(onClose: () {}),
                          ],
                        ),
                      ),
                  ],
                ),
              ),
            ),
          );

      await tester.pumpWidget(buildHost());
      hostFocus.requestFocus();
      await tester.pump();

      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.period);
      await tester.sendKeyEvent(LogicalKeyboardKey.comma);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyV);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyT);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.altLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.altLeft);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();

      expect(largeNudgeSum, 0);
      expect(toggleCaptionsCount, 1);
      expect(toggleTimelineCount, 1);
      expect(playInToOutCount, 1);

      // Negative guard 1: TextField focused must suppress shortcuts.
      textFocus.requestFocus();
      await tester.pump();
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyV);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyT);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();
      expect(toggleCaptionsCount, 1);
      expect(toggleTimelineCount, 1);

      // Negative guard 2: Overlay open must suppress shortcuts and display synced labels.
      overlayOpen = true;
      await tester.pumpWidget(buildHost());
      hostFocus.requestFocus();
      await tester.pump();
      expect(find.textContaining('Alt+X'), findsOneWidget);
      expect(find.textContaining('Play In-to-Out Range'), findsOneWidget);
      expect(find.textContaining('Toggle Captions / Timeline Dock'), findsOneWidget);

      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyV);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();
      expect(toggleCaptionsCount, 1);
    });
  });

  group('WCAG-AA PaperLight Slider Semantics & RTL Progress Bar', () {
    testWidgets('RetentionVoicePanel sliders have semanticFormatterCallback & RTL bar renders cleanly',
        (WidgetTester tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.paperLight.toThemeData(),
          home: const Directionality(
            textDirection: TextDirection.rtl,
            child: Scaffold(
              body: Column(
                children: <Widget>[
                  SizedBox(
                    height: 24,
                    width: 240,
                    child: RetentionProgressBarOverlay(
                      progress: 0.5,
                      config: RetentionProgressBarConfig(),
                    ),
                  ),
                  Expanded(child: RetentionVoicePanel()),
                ],
              ),
            ),
          ),
        ),
      );
      await tester.pump();

      await tester.tap(find.text(RetentionVoiceTab.voiceEnhance.label));
      await tester.pumpAndSettle();

      final Slider noiseSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('rv_noise_reduction_slider')),
      );
      final Slider presenceSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('rv_presence_boost_slider')),
      );
      expect(noiseSlider.semanticFormatterCallback, isNotNull);
      expect(presenceSlider.semanticFormatterCallback, isNotNull);
      expect(tester.takeException(), isNull);
    });
  });
}
