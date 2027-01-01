// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass_controls.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_vision_studio_card.dart';
import 'package:capstudio_app/features/editor/dual_lang_teleprompter.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/transcription_panel.dart';
import 'package:capstudio_app/features/editor/word_panel/caption_chunk_engine.dart';
import 'package:capstudio_app/features/editor/word_panel/chunk_caption_card.dart';
import 'package:capstudio_app/features/onboarding/studio_onboarding_wizard.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Widget _wrapPaperLight(Widget child, {TextDirection dir = TextDirection.ltr}) {
  final StudioPalette paper = StudioPalettes.paperLight;
  return MaterialApp(
    theme: paper.toThemeData().copyWith(
      extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(paper)],
    ),
    home: Directionality(
      textDirection: dir,
      child: Scaffold(body: child),
    ),
  );
}

void main() {
  testWidgets(
    'NextGenMaskCompositeSection (#175) renders presets, feather, bypass, sliders, and runs live dry-run',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        _wrapPaperLight(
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
        find.byKey(const ValueKey<String>('nextgen_mask_composite_section')),
        findsOneWidget,
      );

      await tester.ensureVisible(
        find.byKey(const ValueKey<String>('mask_comp_preset_high_pop')),
      );
      await tester.tap(
        find.byKey(const ValueKey<String>('mask_comp_preset_high_pop')),
      );
      await tester.tap(
        find.byKey(const ValueKey<String>('mask_comp_feather_2')),
      );
      await tester.tap(
        find.byKey(const ValueKey<String>('mask_comp_bypass_chip')),
      );
      await tester.pump();
      await tester.ensureVisible(
        find.byKey(const ValueKey<String>('run_nextgen_mask_composite_btn')),
      );
      await tester.tap(
        find.byKey(const ValueKey<String>('run_nextgen_mask_composite_btn')),
      );
      await tester.pumpAndSettle();

      final Text statusText = tester.widget<Text>(
        find.byKey(const ValueKey<String>('nextgen_vision_status_text')),
      );
      expect(statusText.data, contains('Behind-Subject Composite'));
      expect(statusText.data, contains('0-LSB bypass'));
      expect(statusText.data, contains('feather 2px'));

      final Slider desatSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('mask_comp_bg_desat_slider')),
      );
      expect(desatSlider.semanticFormatterCallback, isNotNull);
      expect(desatSlider.semanticFormatterCallback!(0.65), equals('65 percent'));

      final Slider capSlider = tester.widget<Slider>(
        find.byKey(const ValueKey<String>('mask_comp_caption_opacity_slider')),
      );
      expect(capSlider.semanticFormatterCallback, isNotNull);
      expect(capSlider.semanticFormatterCallback!(1.0), equals('100 percent'));
    },
  );

  testWidgets(
    'NextGenVisionStudioCard + #175 section has zero overflow at 120x240 and 3840x2160 in PaperLight Arabic RTL',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      for (final Size size in const <Size>[Size(120, 240), Size(3840, 2160)]) {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          _wrapPaperLight(
            SingleChildScrollView(
              child: NextGenVisionStudioCard(
                engine: engine,
                l10n: CapStudioL10n('ar'),
                palette: StudioPalettes.paperLight,
              ),
            ),
            dir: TextDirection.rtl,
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull, reason: 'Zero overflow at $size');
      }
    },
  );

  testWidgets(
    'ChunkCaptionCard enforces PaperLight WCAG-AA >= 4.5:1 contrast and zero overflow at 120x240',
    (WidgetTester tester) async {
      const CaptionChunk chunk = CaptionChunk(
        chunkIndex: 0,
        speaker: 'Speaker 1',
        startMs: 0,
        endMs: 1100,
        words: <CaptionWord>[
          CaptionWord(id: 'w1', text: 'Studio', startMs: 0, endMs: 500),
          CaptionWord(id: 'w2', text: 'Caption', startMs: 500, endMs: 1100),
        ],
      );
      late Color adaptiveInk;
      late Color surfaceColor;

      tester.view.physicalSize = const Size(120, 240);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        _wrapPaperLight(
          Builder(
            builder: (BuildContext ctx) {
              final StudioGlassTheme glass = StudioGlassTheme.of(ctx);
              adaptiveInk = adaptiveAccentInk(ctx, glass.accent);
              surfaceColor = glass.cardSurface;
              return SingleChildScrollView(
                child: ChunkCaptionCard(
                  chunk: chunk,
                  isActive: true,
                  activeWordId: 'w1',
                  isMicro: true,
                  onSelectWord: (_) {},
                  onSpeakerChanged: (_) {},
                  onOpenEmojiPackPicker: (_) {},
                  onOpenAiCustomEmoji: (_) {},
                  onToggleVisibility: () {},
                  onSplitChunk: () {},
                  onAddWord: () {},
                  onDuplicateChunk: () {},
                  onApplyChunkSfx: () {},
                  onDeleteChunk: () {},
                ),
              );
            },
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(tester.takeException(), isNull);
      final double ratio = contrastRatio(adaptiveInk, surfaceColor);
      expect(ratio, greaterThanOrEqualTo(4.5));
      expect(find.text('ACTIVE'), findsOneWidget);
    },
  );

  testWidgets(
    'TranscriptionPanel & DualLangTeleprompter sliders expose semanticFormatterCallback and onboarding fits 120x240',
    (WidgetTester tester) async {
      final DualLanguageCaptionController capCtrl = DualLanguageCaptionController();
      final VoiceTeleprompterController tpCtrl = VoiceTeleprompterController();

      await tester.pumpWidget(
        _wrapPaperLight(
          SingleChildScrollView(
            child: Column(
              children: <Widget>[
                const TranscriptionPanel(),
                SizedBox(
                  height: 300,
                  child: DualLangTeleprompterPanel(
                    captionController: capCtrl,
                    teleprompterController: tpCtrl,
                  ),
                ),
              ],
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      final Slider threadSlider = tester.widget<Slider>(
        find.byKey(const Key('transcription_threads_slider')),
      );
      expect(threadSlider.semanticFormatterCallback, isNotNull);
      expect(threadSlider.semanticFormatterCallback!(4), equals('4 CPU threads'));

      // Negative/boundary: onboarding wizard at micro 120x240 has zero overflow
      tester.view.physicalSize = const Size(120, 240);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        _wrapPaperLight(
          StudioOnboardingWizard(onComplete: () {}),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);
    },
  );
}
