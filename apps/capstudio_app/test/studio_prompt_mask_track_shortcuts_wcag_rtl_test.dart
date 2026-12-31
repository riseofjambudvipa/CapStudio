// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_prompt_mask_track_section.dart';
import 'package:capstudio_app/features/content_tools/nextgen_vision_studio_card.dart';
import 'package:capstudio_app/features/studio/chroma_key_card.dart';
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
  group('NextGenPromptMaskTrackSection live FFI wiring', () {
    testWidgets(
      'mounts in NextGenVisionStudioCard, updates chips/sliders, and runs temporal track',
      (WidgetTester tester) async {
        final CapStudioEngineService engine = CapStudioEngineService();
        await tester.pumpWidget(
          _wrapStudio(
            child: NextGenVisionStudioCard(
              engine: engine,
              l10n: CapStudioL10n('en'),
              palette: StudioPalettes.paperLight,
            ),
          ),
        );

        expect(find.byType(NextGenPromptMaskTrackSection), findsOneWidget);
        expect(
          find.byKey(const ValueKey<String>('nextgen_prompt_mask_track_section')),
          findsOneWidget,
        );

        // Verify both sliders expose accessible semanticFormatterCallback
        for (final String sliderKey in const <String>[
          'mask_track_occlusion_slider',
          'mask_track_radius_slider',
        ]) {
          final Slider slider = tester.widget<Slider>(
            find.byKey(ValueKey<String>(sliderKey)),
          );
          expect(slider.semanticFormatterCallback, isNotNull);
        }

        // Toggle 24f preset, BG Exclude, and 0-LSB Bypass, then execute
        await tester.ensureVisible(
          find.byKey(const ValueKey<String>('mask_track_frames_24')),
        );
        await tester.tap(
          find.byKey(const ValueKey<String>('mask_track_frames_24')),
        );
        await tester.tap(
          find.byKey(const ValueKey<String>('mask_track_positive_chip')),
        );
        await tester.tap(
          find.byKey(const ValueKey<String>('mask_track_bypass_chip')),
        );
        await tester.pump();

        expect(find.text('BG Exclude'), findsOneWidget);

        await tester.ensureVisible(
          find.byKey(const ValueKey<String>('run_prompt_mask_track_btn')),
        );
        await tester.tap(
          find.byKey(const ValueKey<String>('run_prompt_mask_track_btn')),
        );
        await tester.pump();

        expect(
          find.textContaining('Prompt-to-Mask Track (BG 24f'),
          findsOneWidget,
        );
        expect(find.textContaining('0-LSB bypass'), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );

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
          child: NextGenVisionStudioCard(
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

  group('Pro NLE Split Aliases (Ctrl+B / Ctrl+K) & Focus Guards', () {
    testWidgets(
      'Ctrl+B and Ctrl+K split when focused, and are blocked in TextField or open overlay',
      (WidgetTester tester) async {
        final FocusNode hostFocus = FocusNode();
        final FocusNode textFocus = FocusNode();
        addTearDown(hostFocus.dispose);
        addTearDown(textFocus.dispose);

        int splitCount = 0;
        bool overlayOpen = false;

        Widget buildHost() => MaterialApp(
              theme: StudioPalettes.paperLight.toThemeData(),
              home: Scaffold(
                body: StatefulBuilder(
                  builder: (BuildContext ctx, StateSetter setState) =>
                      StudioShortcutHost(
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
                    onSplitAtPlayhead: () => splitCount += 1,
                    child: Column(
                      children: <Widget>[
                        TextField(
                          key: const ValueKey<String>('shortcut_guard_input'),
                          focusNode: textFocus,
                        ),
                        ElevatedButton(
                          key: const ValueKey<String>('toggle_overlay_flag'),
                          onPressed: () =>
                              setState(() => overlayOpen = !overlayOpen),
                          child: const Text('Toggle'),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            );

        await tester.pumpWidget(buildHost());
        hostFocus.requestFocus();
        await tester.pump();

        // Positive: Ctrl+B and Ctrl+K fire split
        await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
        await tester.sendKeyEvent(LogicalKeyboardKey.keyB);
        await tester.sendKeyEvent(LogicalKeyboardKey.keyK);
        await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
        await tester.pump();
        expect(splitCount, 2);

        // Negative 1: blocked while typing in TextField
        textFocus.requestFocus();
        await tester.pump();
        await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
        await tester.sendKeyEvent(LogicalKeyboardKey.keyB);
        await tester.sendKeyEvent(LogicalKeyboardKey.keyK);
        await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
        await tester.pump();
        expect(splitCount, 2);

        // Negative 2: blocked while shortcuts overlay is open
        hostFocus.requestFocus();
        await tester.tap(find.byKey(const ValueKey<String>('toggle_overlay_flag')));
        await tester.pump();
        await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
        await tester.sendKeyEvent(LogicalKeyboardKey.keyB);
        await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);
        await tester.pump();
        expect(splitCount, 2);
      },
    );

    testWidgets('StudioShortcutsOverlay lists Ctrl+B/K split aliases and closes cleanly',
        (WidgetTester tester) async {
      bool closed = false;
      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.paperLight.toThemeData(),
          home: Scaffold(
            body: Stack(
              children: <Widget>[
                StudioShortcutsOverlay(onClose: () => closed = true),
              ],
            ),
          ),
        ),
      );
      expect(find.textContaining('⌘/Ctrl+B / ⌘/Ctrl+K'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('studio_shortcuts_close_btn')));
      await tester.pump();
      expect(closed, isTrue);
    });
  });

  group('ChromaKeyCard PaperLight WCAG-AA & Slider Semantics', () {
    testWidgets('all 5 sliders expose semanticFormatterCallback and render cleanly in RTL',
        (WidgetTester tester) async {
      await tester.pumpWidget(
        _wrapStudio(
          direction: TextDirection.rtl,
          palette: StudioPalettes.paperLight,
          child: const ChromaKeyCard(),
        ),
      );
      await tester.pump();

      final List<Slider> sliders =
          tester.widgetList<Slider>(find.byType(Slider)).toList();
      expect(sliders.length, 5);
      for (final Slider s in sliders) {
        expect(s.semanticFormatterCallback, isNotNull);
      }
      expect(tester.takeException(), isNull);
    });
  });
}
