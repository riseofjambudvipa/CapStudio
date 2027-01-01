// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_3d_lipsync_studio_card.dart';
import 'package:capstudio_app/features/content_tools/nextgen_audio_studio_card.dart';
import 'package:capstudio_app/features/editor/dual_lang_teleprompter.dart';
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
    'NextGenRender3dRelightSection wires #176 FFI, slider Semantics, and 4-viewport Arabic RTL zero-overflow',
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
        expect(find.byKey(const ValueKey<String>('nextgen_render_3d_relight_section')), findsOneWidget);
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

      final Slider keySlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('nextgen_relight_key_slider')),
      );
      final Slider kelvinSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('nextgen_relight_kelvin_slider')),
      );
      expect(keySlider.semanticFormatterCallback?.call(1.25), contains('1.25'));
      expect(kelvinSlider.semanticFormatterCallback?.call(5600), contains('5600'));

      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_relight_rig_Warm Cinema')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_relight_rig_Warm Cinema')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_relight_cutaway_chip')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_relight_cutaway_chip')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_relight_eval_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_relight_eval_btn')));
      await tester.pumpAndSettle();

      final Text statusText = tester.widget<Text>(
        find.descendant(
          of: find.byKey(const ValueKey<String>('nextgen_3d_lipsync_status')),
          matching: find.byType(Text),
        ),
      );
      expect(statusText.data, contains('3DGS Virtual Relight'));
    },
  );

  testWidgets(
    'NextGenDiarizedIndexSection wires #177 FFI, slider Semantics, and 4-viewport Arabic RTL zero-overflow',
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
            NextGenAudioStudioCard(
              engine: engine,
              l10n: CapStudioL10n('ar'),
              palette: StudioPalettes.paperLight,
            ),
            dir: TextDirection.rtl,
          ),
        );
        await tester.pumpAndSettle();
        expect(find.byKey(const ValueKey<String>('nextgen_diarized_index_section')), findsOneWidget);
        expect(tester.takeException(), isNull, reason: 'Zero overflow at $sz');
      }

      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      await tester.pumpWidget(
        _wrapPaperLight(
          NextGenAudioStudioCard(
            engine: engine,
            l10n: CapStudioL10n('en'),
            palette: StudioPalettes.paperLight,
          ),
        ),
      );
      await tester.pumpAndSettle();

      final Slider chunkSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('nextgen_diarized_chunk_slider')),
      );
      final Slider vadSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('nextgen_diarized_vad_slider')),
      );
      expect(chunkSlider.semanticFormatterCallback?.call(80), contains('80'));
      expect(vadSlider.semanticFormatterCallback?.call(0.75), contains('75'));

      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_diarized_spk_4')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_diarized_spk_4')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_diarized_eval_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_diarized_eval_btn')));
      await tester.pumpAndSettle();

      final Text statusText = tester.widget<Text>(
        find.byKey(const ValueKey<String>('nextgen_audio_status_text')),
      );
      expect(statusText.data, contains('Diarized FTS5 Index'));
    },
  );

  testWidgets(
    'StudioShortcutHost blocks key repeats on Esc/I and yields keys cleanly when TextField is focused',
    (WidgetTester tester) async {
      int escCalls = 0;
      int inPointCalls = 0;
      int playCalls = 0;
      final TextEditingController textCtrl = TextEditingController();
      final FocusNode hostFocus = FocusNode();
      addTearDown(() {
        textCtrl.dispose();
        hostFocus.dispose();
      });

      await tester.pumpWidget(
        _wrapPaperLight(
          StudioShortcutHost(
            focusNode: hostFocus,
            isShortcutsOverlayOpen: false,
            onDismissShortcutsOverlay: () => escCalls++,
            onSetInPoint: () => inPointCalls++,
            onTogglePlayPause: () => playCalls++,
            onShuttleReverse: () {},
            onShuttlePause: () {},
            onShuttleForward: () {},
            onStepBackward: () {},
            onStepForward: () {},
            onUndo: () {},
            onRedo: () {},
            onZoomTimelineToFit: () {},
            onToggleShortcutsOverlay: () {},
            child: Column(
              children: <Widget>[
                const Focus(autofocus: true, child: SizedBox(width: 20, height: 20)),
                TextField(key: const ValueKey<String>('shortcut_text_input'), controller: textCtrl),
              ],
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Positive + Negative: keydown fires once; repeat event must be ignored.
      await tester.sendKeyDownEvent(LogicalKeyboardKey.escape);
      await tester.sendKeyRepeatEvent(LogicalKeyboardKey.escape);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.escape);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.keyI);
      await tester.sendKeyRepeatEvent(LogicalKeyboardKey.keyI);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.keyI);
      expect(escCalls, 1);
      expect(inPointCalls, 1);

      // Negative: when TextField is focused, _GuardedStudioAction.isEnabled is false
      // so shortcuts do not fire.
      await tester.tap(find.byKey(const ValueKey<String>('shortcut_text_input')));
      await tester.pumpAndSettle();
      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyI);
      expect(playCalls, 0);
      expect(inPointCalls, 1);
    },
  );

  testWidgets(
    'DualLangTeleprompterPanel meets PaperLight WCAG-AA contrast and 120x240 RTL zero-overflow',
    (WidgetTester tester) async {
      final DualLanguageCaptionController capCtrl = DualLanguageCaptionController(
        initialLines: const <DualCaptionLine>[
          DualCaptionLine(id: 'l1', startMs: 0, endMs: 1000, primaryText: 'Hello World', secondaryText: 'नमस्ते दुनिया'),
        ],
      );
      final VoiceTeleprompterController tpCtrl = VoiceTeleprompterController(initialScript: 'Hello CapStudio Creator');
      addTearDown(() {
        capCtrl.dispose();
        tpCtrl.dispose();
        tester.view.reset();
      });

      tester.view.physicalSize = const Size(120, 240);
      tester.view.devicePixelRatio = 1.0;
      await tester.pumpWidget(
        _wrapPaperLight(
          SizedBox(
            height: 220,
            child: DualLangTeleprompterPanel(
              captionController: capCtrl,
              teleprompterController: tpCtrl,
            ),
          ),
          dir: TextDirection.rtl,
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);

      final Text primary = tester.widget<Text>(find.text('Hello World'));
      expect(primary.style?.color?.computeLuminance(), lessThan(0.2));

      final BuildContext ctx = tester.element(find.byType(DualLangTeleprompterPanel));
      final StudioGlassTheme glass = StudioGlassTheme.of(ctx);
      expect(
        contrastRatio(adaptiveAccentInk(ctx, glass.accent), glass.cardSurface),
        greaterThanOrEqualTo(4.5),
      );
    },
  );
}
