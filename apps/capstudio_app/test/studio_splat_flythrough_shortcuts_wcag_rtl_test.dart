// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_3d_lipsync_studio_card.dart';
import 'package:capstudio_app/features/editor/editor_studio_screen.dart';
import 'package:capstudio_app/features/studio/studio_home_dashboard.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:capstudio_app/features/timeline/timeline_screen.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets(
    'NextGenSplatFlythroughSection mounts in 3DGS card, runs #168 dry-run & stays overflow-free in 120x240 RTL',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
      final FlutterExceptionHandler? prevOnError = FlutterError.onError;
      FlutterError.onError = (FlutterErrorDetails d) => errors.add(d);
      addTearDown(() => FlutterError.onError = prevOnError);

      for (final ({Size size, TextDirection dir, StudioPalette palette}) cfg in <({
        Size size,
        TextDirection dir,
        StudioPalette palette,
      })>[
        (size: const Size(120, 240), dir: TextDirection.rtl, palette: StudioPalettes.obsidianPro),
        (size: const Size(1920, 1080), dir: TextDirection.ltr, palette: StudioPalettes.paperLight),
      ]) {
        tester.view.physicalSize = cfg.size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          MaterialApp(
            theme: cfg.palette.toThemeData(),
            home: Directionality(
              textDirection: cfg.dir,
              child: Scaffold(
                body: SingleChildScrollView(
                  child: NextGen3dLipSyncStudioCard(
                    engine: engine,
                    l10n: CapStudioL10n(cfg.dir == TextDirection.rtl ? 'ar' : 'en'),
                    palette: cfg.palette,
                  ),
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const ValueKey<String>('nextgen_splat_flythrough_section')), findsOneWidget);
        expect(errors, isEmpty);
      }

      // Interactive positive flow on desktop viewport.
      await tester.ensureVisible(find.byKey(const ValueKey<String>('splat_flythrough_frames_24')));
      await tester.tap(find.byKey(const ValueKey<String>('splat_flythrough_frames_24')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey<String>('splat_flythrough_splats_256')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey<String>('splat_flythrough_bypass_chip')));
      await tester.pump();
      await tester.ensureVisible(find.byKey(const ValueKey<String>('run_splat_flythrough_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('run_splat_flythrough_btn')));
      await tester.pumpAndSettle();

      final Text statusText = tester.widget<Text>(
        find.descendant(
          of: find.byKey(const ValueKey<String>('nextgen_3d_lipsync_status')),
          matching: find.byType(Text),
        ),
      );
      expect(statusText.data, contains('3DGS Fly-Through'));
      expect(statusText.data, contains('24 frames'));
      expect(statusText.data, contains('256 splats'));
      expect(statusText.data, contains('0-LSB bypass'));
      expect(statusText.data, contains('Apache-2.0'));
    },
  );

  testWidgets(
    'StudioShortcutHost handles Esc fullscreen exit & Shift+= Zoom In, and blocks when TextField focused',
    (WidgetTester tester) async {
      int dismissCount = 0;
      int zoomInCount = 0;
      final FocusNode hostFocus = FocusNode();
      final FocusNode inputFocus = FocusNode();
      addTearDown(hostFocus.dispose);
      addTearDown(inputFocus.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioShortcutHost(
              focusNode: hostFocus,
              isShortcutsOverlayOpen: false,
              onTogglePlayPause: () {},
              onShuttleReverse: () {},
              onShuttlePause: () {},
              onShuttleForward: () {},
              onStepBackward: () {},
              onStepForward: () {},
              onUndo: () {},
              onRedo: () {},
              onZoomTimelineToFit: () {},
              onZoomTimelineIn: () => zoomInCount++,
              onToggleShortcutsOverlay: () {},
              onDismissShortcutsOverlay: () => dismissCount++,
              child: Column(
                children: <Widget>[
                  const Text('Canvas'),
                  TextField(
                    key: const ValueKey<String>('shortcut_guard_input'),
                    focusNode: inputFocus,
                  ),
                ],
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Positive: Esc fires even when overlay is closed (allows exiting Fullscreen Preview).
      hostFocus.requestFocus();
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.escape);
      await tester.pump();
      expect(dismissCount, 1);

      // Positive: Shift+= zooms in on US keyboards.
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.equal);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();
      expect(zoomInCount, 1);

      // Negative: When TextField is focused, Esc and Shift+= do not fire studio handlers.
      inputFocus.requestFocus();
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.escape);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.equal);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();
      expect(dismissCount, 1);
      expect(zoomInCount, 1);
    },
  );

  testWidgets(
    'PaperLight StudioHomeDashboard enforces WCAG-AA >= 4.5:1 & EditorStudioScreen sliders format semantics',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 800);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.paperLight.toThemeData().copyWith(
            extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(StudioPalettes.paperLight)],
          ),
          home: Scaffold(
            body: StudioHomeDashboard(
              onAction: (_) {},
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      final Text projectTitle = tester.widget<Text>(find.text('Creator Launch Reel'));
      final Color titleColor = projectTitle.style!.color!;
      expect(
        contrastRatio(titleColor, StudioPalettes.paperLight.surface),
        greaterThanOrEqualTo(4.5),
      );

      final Text countBadge = tester.widget<Text>(find.textContaining('Local Unlimited Studio'));
      expect(
        contrastRatio(
          countBadge.style!.color!,
          StudioPalettes.paperLight.surface,
        ),
        greaterThanOrEqualTo(4.5),
      );

      // Verify EditorStudioScreen sliders expose semanticFormatterCallback.
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.paperLight.toThemeData(),
          home: const EditorStudioScreen(),
        ),
      );
      await tester.pumpAndSettle();

      final Slider playSlider = tester.widget<Slider>(find.byKey(const Key('editor_playhead_slider')));
      final Slider scaleSlider = tester.widget<Slider>(find.byKey(const Key('editor_font_scale_slider')));
      final Slider strokeSlider = tester.widget<Slider>(find.byKey(const Key('editor_stroke_width_slider')));
      expect(playSlider.semanticFormatterCallback?.call(500.0), '500 ms');
      expect(scaleSlider.semanticFormatterCallback?.call(1.25), '1.25x');
      expect(strokeSlider.semanticFormatterCallback?.call(2.5), '2.5 px');

      // Verify TimelineScreen uses PositionedDirectional for Arabic RTL.
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.obsidianPro.toThemeData(),
          home: const Directionality(
            textDirection: TextDirection.rtl,
            child: TimelineStudioScreen(),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byType(PositionedDirectional), findsWidgets);
    },
  );
}
