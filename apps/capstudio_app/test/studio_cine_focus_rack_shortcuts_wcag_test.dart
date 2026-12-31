// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_vision_studio_card.dart';
import 'package:capstudio_app/features/studio/pro_m7_hdr_card.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage_overlay.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets(
    'NextGenCineFocusRackSection runs #170 evalCineFocusRack with presets, bypass & cut-reset',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.byId(StudioPaletteId.paperLight).toThemeData(),
          home: Scaffold(
            body: SingleChildScrollView(
              child: NextGenVisionStudioCard(
                engine: engine,
                l10n: CapStudioL10n('en'),
                palette: StudioPalettes.byId(StudioPaletteId.paperLight),
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byKey(const ValueKey<String>('nextgen_cine_focus_rack_section')), findsOneWidget);
      await tester.ensureVisible(find.byKey(const ValueKey<String>('rack_frames_24')));
      await tester.tap(find.byKey(const ValueKey<String>('rack_frames_24')));
      await tester.tap(find.byKey(const ValueKey<String>('rack_fstop_1.4')));
      await tester.tap(find.byKey(const ValueKey<String>('rack_scene_cut_chip')));
      await tester.tap(find.byKey(const ValueKey<String>('rack_bypass_chip')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('run_cine_focus_rack_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('run_cine_focus_rack_btn')));
      await tester.pumpAndSettle();

      expect(
        find.textContaining('CineFocus Rack (24f, f/1.4'),
        findsOneWidget,
      );
      expect(find.textContaining('cut-reset'), findsOneWidget);
      expect(find.textContaining('0-LSB bypass'), findsOneWidget);

      final Slider startSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('rack_start_depth_slider')),
      );
      expect(startSlider.semanticFormatterCallback, isNotNull);
      expect(startSlider.semanticFormatterCallback!(0.5), '50%');
    },
  );

  for (final Size sz in const <Size>[Size(120, 240), Size(3840, 2160)]) {
    testWidgets(
      'NextGenVisionStudioCard with CineFocus Rack zero-overflow at ${sz.width.toInt()}x${sz.height.toInt()} RTL',
      (WidgetTester tester) async {
        tester.view.physicalSize = sz;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        final CapStudioEngineService engine = CapStudioEngineService();
        await tester.pumpWidget(
          MaterialApp(
            theme: StudioPalettes.byId(StudioPaletteId.paperLight).toThemeData(),
            home: Directionality(
              textDirection: TextDirection.rtl,
              child: Scaffold(
                body: SingleChildScrollView(
                  child: NextGenVisionStudioCard(
                    engine: engine,
                    l10n: CapStudioL10n('ar'),
                    palette: StudioPalettes.byId(StudioPaletteId.paperLight),
                  ),
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
        expect(find.byKey(const ValueKey<String>('nextgen_cine_focus_rack_section')), findsOneWidget);
      },
    );
  }

  testWidgets(
    'StudioShortcutHost dispatches ,/. frame nudge & Shift+I/O jump and blocks inside TextField',
    (WidgetTester tester) async {
      int nudged = 0;
      int jumpedIn = 0;
      int jumpedOut = 0;
      final FocusNode hostFocus = FocusNode();
      final FocusNode textFocus = FocusNode();
      addTearDown(hostFocus.dispose);
      addTearDown(textFocus.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioShortcutHost(
              focusNode: hostFocus,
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
              isShortcutsOverlayOpen: false,
              onNudgeFrameBackward: () => nudged -= 17,
              onNudgeFrameForward: () => nudged += 17,
              onJumpToInPoint: () => jumpedIn++,
              onJumpToOutPoint: () => jumpedOut++,
              child: Column(
                children: <Widget>[
                  const Text('Stage'),
                  TextField(focusNode: textFocus),
                ],
              ),
            ),
          ),
        ),
      );

      hostFocus.requestFocus();
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.period);
      await tester.sendKeyEvent(LogicalKeyboardKey.comma);
      await tester.sendKeyEvent(LogicalKeyboardKey.period);
      expect(nudged, 17);

      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyI);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyO);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      expect(jumpedIn, 1);
      expect(jumpedOut, 1);

      // Negative: shortcuts must not fire when a TextField has focus.
      textFocus.requestFocus();
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.period);
      expect(nudged, 17);
    },
  );

  testWidgets(
    'ProM7HdrCard sliders expose semanticFormatterCallback & StageAmbientOrb uses PositionedDirectional',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.byId(StudioPaletteId.paperLight).toThemeData(),
          home: Directionality(
            textDirection: TextDirection.rtl,
            child: Scaffold(
              body: Stack(
                children: <Widget>[
                  const StageAmbientOrb(top: -10, right: -20, size: 80, color: Colors.blue),
                  SingleChildScrollView(child: ProM7HdrCard(engineService: engine)),
                ],
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byType(PositionedDirectional), findsOneWidget);
      final Iterable<Slider> sliders = tester.widgetList<Slider>(find.byType(Slider));
      expect(sliders.isNotEmpty, isTrue);
      for (final Slider s in sliders) {
        expect(s.semanticFormatterCallback, isNotNull);
      }
      expect(tester.takeException(), isNull);
    },
  );
}
