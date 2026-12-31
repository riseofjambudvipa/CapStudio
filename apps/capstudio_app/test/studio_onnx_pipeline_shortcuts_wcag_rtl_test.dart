// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_vision_studio_card.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/word_panel/transition_badge.dart';
import 'package:capstudio_app/features/editor/word_panel/word_panel_search_bar.dart';
import 'package:capstudio_app/features/settings/settings_sections.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Widget _wrapPaperLightRtl(Widget child) {
  final StudioPalette paper = StudioPalettes.paperLight;
  return MaterialApp(
    theme: paper.toThemeData().copyWith(
      extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(paper)],
    ),
    home: Directionality(
      textDirection: TextDirection.rtl,
      child: Scaffold(body: child),
    ),
  );
}

void main() {
  testWidgets(
    'NextGenOnnxPipelineSection (#174) runs live plan presets, RAM caps, and 0-LSB bypass',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        _wrapPaperLightRtl(
          SingleChildScrollView(
            child: NextGenVisionStudioCard(
              engine: engine,
              l10n: CapStudioL10n('en'),
              palette: StudioPalettes.paperLight,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(
        find.byKey(const ValueKey<String>('nextgen_onnx_pipeline_section')),
        findsOneWidget,
      );

      await tester.ensureVisible(
        find.byKey(const ValueKey<String>('onnx_preset_vision')),
      );
      await tester.tap(find.byKey(const ValueKey<String>('onnx_preset_vision')));
      await tester.tap(find.byKey(const ValueKey<String>('onnx_ram_96')));
      await tester.tap(find.byKey(const ValueKey<String>('onnx_bypass_chip')));
      await tester.pump();

      await tester.ensureVisible(
        find.byKey(const ValueKey<String>('run_nextgen_onnx_plan_btn')),
      );
      await tester.tap(
        find.byKey(const ValueKey<String>('run_nextgen_onnx_plan_btn')),
      );
      await tester.pump();

      final Text status = tester.widget<Text>(
        find.byKey(const ValueKey<String>('nextgen_vision_status_text')),
      );
      expect(status.data, contains('ONNX LRU Plan'));
      expect(status.data, contains('Vision Trio'));
      expect(status.data, contains('96MiB'));
      expect(status.data, contains('0-LSB bypass'));
    },
  );

  for (final Size vp in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'NextGenVisionStudioCard + ONNX Pipeline zero-overflow at ${vp.width.toInt()}x${vp.height.toInt()} RTL PaperLight',
      (WidgetTester tester) async {
        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.reset);

        await tester.pumpWidget(
          _wrapPaperLightRtl(
            SingleChildScrollView(
              child: NextGenVisionStudioCard(
                engine: CapStudioEngineService(),
                l10n: CapStudioL10n('ar'),
                palette: StudioPalettes.paperLight,
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'Pro NLE Q/W Ripple Trim & Shift+S Clean Audio fire when focused and block in TextField/overlay',
    (WidgetTester tester) async {
      int trimStartCount = 0;
      int trimEndCount = 0;
      int cleanAudioCount = 0;
      bool overlayOpen = false;
      final FocusNode hostFocus = FocusNode();
      final FocusNode textFocus = FocusNode();
      addTearDown(hostFocus.dispose);
      addTearDown(textFocus.dispose);

      Widget buildHost() => MaterialApp(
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
                onRippleTrimStart: () => trimStartCount++,
                onRippleTrimEnd: () => trimEndCount++,
                onToggleCleanAudio: () => cleanAudioCount++,
                child: Stack(
                  children: <Widget>[
                    TextField(
                      key: const ValueKey<String>('shortcut_guard_field'),
                      focusNode: textFocus,
                    ),
                    if (overlayOpen)
                      StudioShortcutsOverlay(onClose: () => overlayOpen = false),
                  ],
                ),
              ),
            ),
          );

      await tester.pumpWidget(buildHost());
      hostFocus.requestFocus();
      await tester.pump();

      await tester.sendKeyEvent(LogicalKeyboardKey.keyQ);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyW);
      await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyS);
      await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
      await tester.pump();

      expect(trimStartCount, 1);
      expect(trimEndCount, 1);
      expect(cleanAudioCount, 1);

      // Negative 1: TextField focus blocks Q/W/Shift+S.
      textFocus.requestFocus();
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.keyQ);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyW);
      await tester.pump();
      expect(trimStartCount, 1);
      expect(trimEndCount, 1);

      // Negative 2: Overlay open blocks Q/W and displays Q / W + Shift+S entries.
      overlayOpen = true;
      await tester.pumpWidget(buildHost());
      hostFocus.requestFocus();
      await tester.pump();
      expect(find.text('Q / W'), findsOneWidget);
      expect(find.textContaining('Shift+S'), findsOneWidget);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyQ);
      await tester.pump();
      expect(trimStartCount, 1);
    },
  );

  testWidgets(
    'PaperLight WCAG-AA TransitionBadge, WordPanelSearchBar & Settings sliders semantics pass at 120x240 RTL',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(120, 240);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      final EditorStudioController editorCtrl = EditorStudioController();
      final StudioSettingsController settingsCtrl = StudioSettingsController();
      final TextEditingController exportCtrl = TextEditingController();
      addTearDown(editorCtrl.dispose);
      addTearDown(settingsCtrl.dispose);
      addTearDown(exportCtrl.dispose);

      late Color adaptedCyan;
      late Color adaptedAmber;

      await tester.pumpWidget(
        _wrapPaperLightRtl(
          Builder(
            builder: (BuildContext ctx) {
              adaptedCyan = adaptiveAccentInk(ctx, StudioTokens.accentCyan);
              adaptedAmber = adaptiveAccentInk(ctx, StudioTokens.accentAmber);
              final StudioGlassTheme glass = StudioGlassTheme.of(ctx);
              return SingleChildScrollView(
                child: Column(
                  children: <Widget>[
                    TransitionBadge(
                      chunkIndex: 0,
                      transitionId: 'paper_slide',
                      onChanged: (_) {},
                    ),
                    WordPanelSearchBar(
                      controller: editorCtrl,
                      isMicro: true,
                    ),
                    buildTranscriptionSettingsSection(
                      settingsCtrl,
                      exportCtrl,
                      glass,
                      true,
                    ),
                  ],
                ),
              );
            },
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);

      expect(
        contrastRatio(adaptedCyan, StudioPalettes.paperLight.surface),
        greaterThanOrEqualTo(4.5),
      );
      expect(
        contrastRatio(adaptedAmber, StudioPalettes.paperLight.surface),
        greaterThanOrEqualTo(4.5),
      );

      final Slider threadsSlider = tester.widget<Slider>(
        find.byKey(const Key('settings_threads_slider')),
      );
      expect(threadsSlider.semanticFormatterCallback?.call(4), '4 threads');

      final Slider exportSlider = tester.widget<Slider>(
        find.byKey(const Key('settings_export_threads_slider')),
      );
      expect(exportSlider.semanticFormatterCallback?.call(0), 'Auto');
      expect(exportSlider.semanticFormatterCallback?.call(8), '8 threads');
    },
  );
}
