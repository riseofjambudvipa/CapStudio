// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/code_studio/code_studio_screen.dart';
import 'package:capstudio_app/features/content_tools/nextgen_3d_lipsync_studio_card.dart';
import 'package:capstudio_app/features/editor/word_panel/emoji_pack_picker_dialog.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';

Widget _wrapPaperLight(Widget child, {TextDirection dir = TextDirection.ltr}) {
  final StudioPalette paper = StudioPalettes.paperLight;
  return MaterialApp(
    theme: paper.toThemeData().copyWith(
      extensions: <ThemeExtension<dynamic>>[
        StudioGlassTheme.fromPalette(paper),
      ],
    ),
    home: Directionality(
      textDirection: dir,
      child: Scaffold(body: SingleChildScrollView(child: child)),
    ),
  );
}

void main() {
  testWidgets(
    'NextGenDubbingTimelineSection wires #178 FFI, slider Semantics, and 4-viewport Arabic RTL zero-overflow',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      addTearDown(tester.view.reset);

      for (final Size sz in const <Size>[
        Size(120, 240),
        Size(360, 640),
        Size(1280, 720),
        Size(3840, 2160),
      ]) {
        tester.view.physicalSize = sz;
        tester.view.devicePixelRatio = 1.0;
        await tester.pumpWidget(
          _wrapPaperLight(
            NextGen3dLipSyncStudioCard(
              engine: engine,
              l10n: CapStudioL10n('ar'),
              palette: StudioPalettes.paperLight,
            ),
            dir: TextDirection.rtl,
          ),
        );
        await tester.pumpAndSettle();
        expect(find.byKey(const ValueKey<String>('nextgen_dubbing_timeline_section')), findsOneWidget);
        expect(tester.takeException(), isNull, reason: 'Zero overflow at $sz');
      }

      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      await tester.pumpWidget(
        _wrapPaperLight(
          NextGen3dLipSyncStudioCard(
            engine: engine,
            l10n: CapStudioL10n('en'),
            palette: StudioPalettes.paperLight,
          ),
        ),
      );
      await tester.pumpAndSettle();

      final Slider srcSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('nextgen_dub_source_slider')),
      );
      final Slider dstSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('nextgen_dub_target_slider')),
      );
      expect(srcSlider.semanticFormatterCallback?.call(2000), contains('2000'));
      expect(dstSlider.semanticFormatterCallback?.call(2100), contains('2100'));

      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_dub_shot_voice_over')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_dub_shot_voice_over')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_dub_segs_8')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_dub_segs_8')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_dub_eval_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_dub_eval_btn')));
      await tester.pumpAndSettle();

      final Text statusText = tester.widget<Text>(
        find.descendant(
          of: find.byKey(const ValueKey<String>('nextgen_3d_lipsync_status')),
          matching: find.byType(Text),
        ),
      );
      expect(statusText.data, contains('Dubbing Timeline'));
    },
  );

  testWidgets(
    'StudioShortcutHost guards Undo/Redo against runaway key repeats while honoring initial keydown',
    (WidgetTester tester) async {
      int undoCalls = 0;
      int redoCalls = 0;
      final FocusNode hostFocus = FocusNode();
      addTearDown(hostFocus.dispose);

      await tester.pumpWidget(
        _wrapPaperLight(
          StudioShortcutHost(
            focusNode: hostFocus,
            isShortcutsOverlayOpen: false,
            onDismissShortcutsOverlay: () {},
            onTogglePlayPause: () {},
            onShuttleReverse: () {},
            onShuttlePause: () {},
            onShuttleForward: () {},
            onStepBackward: () {},
            onStepForward: () {},
            onUndo: () => undoCalls++,
            onRedo: () => redoCalls++,
            onZoomTimelineToFit: () {},
            onToggleShortcutsOverlay: () {},
            child: const Focus(autofocus: true, child: SizedBox(width: 24, height: 24)),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Positive + Negative: Ctrl+Z fires once on keydown; repeat must be ignored.
      await tester.sendKeyDownEvent(LogicalKeyboardKey.controlLeft);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.keyZ);
      await tester.sendKeyRepeatEvent(LogicalKeyboardKey.keyZ);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.keyZ);

      // Positive + Negative: Ctrl+Y fires once on keydown; repeat must be ignored.
      await tester.sendKeyDownEvent(LogicalKeyboardKey.keyY);
      await tester.sendKeyRepeatEvent(LogicalKeyboardKey.keyY);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.keyY);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.controlLeft);

      expect(undoCalls, 1);
      expect(redoCalls, 1);
    },
  );

  testWidgets(
    'EmojiPackPickerDialog meets PaperLight WCAG-AA >= 4.5:1 surface/ink contrast and favorite star Semantics',
    (WidgetTester tester) async {
      addTearDown(tester.view.reset);
      tester.view.physicalSize = const Size(480, 640);
      tester.view.devicePixelRatio = 1.0;

      await tester.pumpWidget(
        _wrapPaperLight(
          const SizedBox(height: 540, child: EmojiPackPickerDialog()),
          dir: TextDirection.rtl,
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);

      final Dialog dlg = tester.widget<Dialog>(
        find.byKey(const ValueKey<String>('emoji_pack_picker_dialog')),
      );
      final Text title = tester.widget<Text>(find.text('SELECT EMOJI'));
      expect(dlg.backgroundColor, isNotNull);
      expect(title.style?.color, isNotNull);
      expect(
        contrastRatio(title.style!.color!, dlg.backgroundColor!),
        greaterThanOrEqualTo(4.5),
      );

      // Favorite star must expose Tooltip for screen-reader & pointer accessibility.
      expect(find.byTooltip('Remove from favorites'), findsWidgets);
      expect(find.byTooltip('Add to favorites'), findsWidgets);
    },
  );

  testWidgets(
    'CodeStudioScreen scrub slider exposes frame semanticFormatterCallback',
    (WidgetTester tester) async {
      addTearDown(tester.view.reset);
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;

      await tester.pumpWidget(
        MaterialApp(
          theme: StudioPalettes.paperLight.toThemeData().copyWith(
            extensions: <ThemeExtension<dynamic>>[
              StudioGlassTheme.fromPalette(StudioPalettes.paperLight),
            ],
          ),
          home: const CodeStudioScreen(),
        ),
      );
      await tester.pumpAndSettle();

      final Slider scrub = tester.widget<Slider>(
        find.byKey(const Key('code_studio_scrub_slider')),
      );
      expect(scrub.semanticFormatterCallback?.call(42), contains('Frame 42'));
    },
  );
}
