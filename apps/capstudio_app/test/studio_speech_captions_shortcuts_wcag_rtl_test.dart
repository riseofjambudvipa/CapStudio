// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_audio_studio_card.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/word_panel/word_popover_sheet.dart';
import 'package:capstudio_app/features/editor_panels/denoise_depth_panel.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage_overlay.dart';
import 'package:capstudio_app/features/studio/stage_brand_overlay.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:capstudio_app/features/timeline/smart_cache_plan_card.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Widget _wrap({
  required Widget child,
  StudioPalette palette = StudioPalettes.paperLight,
  TextDirection direction = TextDirection.ltr,
}) {
  return MaterialApp(
    theme: palette.toThemeData().copyWith(
      extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(palette)],
    ),
    home: Directionality(
      textDirection: direction,
      child: Scaffold(body: SingleChildScrollView(child: child)),
    ),
  );
}

void main() {
  testWidgets('NextGenSpeechCaptionsSection wires #169 controls and renders zero-overflow at 120x240 & 3840x2160 RTL', (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    addTearDown(engine.dispose);

    await tester.binding.setSurfaceSize(const Size(1280, 900));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    await tester.pumpWidget(_wrap(
      child: NextGenAudioStudioCard(engine: engine, l10n: CapStudioL10n('en'), palette: StudioPalettes.paperLight),
    ));

    expect(find.byKey(const ValueKey<String>('nextgen_speech_captions_section')), findsOneWidget);
    await tester.ensureVisible(find.byKey(const ValueKey<String>('captions_model_whisper-large-v3-turbo-int8')));
    await tester.tap(find.byKey(const ValueKey<String>('captions_model_whisper-large-v3-turbo-int8')));
    await tester.tap(find.byKey(const ValueKey<String>('captions_format_web_vtt')));
    await tester.tap(find.byKey(const ValueKey<String>('captions_lang_hi')));
    await tester.tap(find.byKey(const ValueKey<String>('captions_bypass_chip')));
    await tester.pumpAndSettle();

    await tester.ensureVisible(find.byKey(const ValueKey<String>('nextgen_speech_captions_run_btn')));
    await tester.tap(find.byKey(const ValueKey<String>('nextgen_speech_captions_run_btn')));
    await tester.pumpAndSettle();

    final Text status = tester.widget<Text>(find.byKey(const ValueKey<String>('nextgen_audio_status_text')));
    expect(status.data, contains('whisper-large-v3-turbo-int8'));
    expect(status.data, contains('MIT'));
    expect(status.data, contains('hi'));
    expect(status.data, contains('web_vtt'));
    expect(status.data, contains('0-LSB bypass'));

    for (final Size vp in const <Size>[Size(120, 240), Size(3840, 2160)]) {
      await tester.binding.setSurfaceSize(vp);
      await tester.pumpWidget(_wrap(
        direction: TextDirection.rtl,
        child: NextGenAudioStudioCard(engine: engine, l10n: CapStudioL10n('ar'), palette: StudioPalettes.paperLight),
      ));
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: 'Zero overflow at $vp RTL');
    }
  });

  testWidgets('StudioShortcutHost dispatches ArrowUp/ArrowDown/Shift+X and blocks them in TextField & overlay', (WidgetTester tester) async {
    int prevCalls = 0;
    int nextCalls = 0;
    int clearCalls = 0;
    final FocusNode hostFocus = FocusNode();
    final FocusNode fieldFocus = FocusNode();
    addTearDown(() {
      hostFocus.dispose();
      fieldFocus.dispose();
    });

    Widget buildHost({required bool overlayOpen}) => MaterialApp(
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
          isShortcutsOverlayOpen: overlayOpen,
          onJumpPrevEdit: () => prevCalls++,
          onJumpNextEdit: () => nextCalls++,
          onClearRangeMarkers: () => clearCalls++,
          child: TextField(focusNode: fieldFocus),
        ),
      ),
    );

    await tester.pumpWidget(buildHost(overlayOpen: false));
    hostFocus.requestFocus();
    await tester.pump();

    await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
    await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    await tester.pump();
    expect(prevCalls, 1);
    expect(nextCalls, 1);
    expect(clearCalls, 1);

    // Negative: TextField focused must block all 3 shortcuts.
    fieldFocus.requestFocus();
    await tester.pump();
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
    await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    await tester.pump();
    expect(prevCalls, 1);
    expect(nextCalls, 1);
    expect(clearCalls, 1);

    // Negative: Shortcuts overlay open must also block all 3 shortcuts.
    await tester.pumpWidget(buildHost(overlayOpen: true));
    hostFocus.requestFocus();
    await tester.pump();
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);
    await tester.sendKeyEvent(LogicalKeyboardKey.arrowDown);
    await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.keyX);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    await tester.pump();
    expect(prevCalls, 1);
    expect(nextCalls, 1);
    expect(clearCalls, 1);
  });

  testWidgets('SmartCachePlanCard PaperLight WCAG-AA >= 4.5:1, slider semantics & 120x240 RTL overlays', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(600, 900));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    await tester.pumpWidget(_wrap(child: const SmartCachePlanCard()));
    await tester.pumpAndSettle();

    final Text budgetText = tester.widget<Text>(find.byKey(const ValueKey<String>('m19_smart_cache_budget_text')));
    final Text statusText = tester.widget<Text>(find.byKey(const ValueKey<String>('m19_smart_cache_status')));
    final Color bg = StudioPalettes.paperLight.surface;
    expect(contrastRatio(budgetText.style!.color!, bg), greaterThanOrEqualTo(4.5));
    expect(contrastRatio(statusText.style!.color!, bg), greaterThanOrEqualTo(4.5));

    await tester.pumpWidget(_wrap(child: const DenoiseDepthPanel()));
    await tester.pumpAndSettle();
    for (final String keyName in const <String>[
      'denoise_ema_alpha_slider',
      'depth_feather_slider',
      'depth_opacity_slider',
    ]) {
      final Slider s = tester.widget<Slider>(find.byKey(Key(keyName)));
      expect(s.semanticFormatterCallback, isNotNull, reason: 'Missing semanticFormatterCallback on $keyName');
      expect(s.semanticFormatterCallback!(0.5), isNotEmpty);
    }

    await tester.pumpWidget(_wrap(
      child: WordPopoverCard(
        word: const CaptionWord(id: 'w1', text: 'Studio', startMs: 0, endMs: 500),
        onChanged: (_) {},
      ),
    ));
    await tester.pumpAndSettle();
    final Slider emphasisSlider = tester.widget<Slider>(find.byKey(const ValueKey<String>('word_emphasis_slider')));
    expect(emphasisSlider.semanticFormatterCallback, isNotNull);
    expect(emphasisSlider.semanticFormatterCallback!(1.25), contains('1.25'));

    // 120x240 Arabic RTL zero-overflow for StageBrandOverlayLayer + StageHudPill.
    await tester.binding.setSurfaceSize(const Size(120, 240));
    await tester.pumpWidget(_wrap(
      direction: TextDirection.rtl,
      child: SizedBox(
        width: 120,
        height: 200,
        child: Stack(
          children: const <Widget>[
            StageBrandOverlayLayer(
              config: StageBrandOverlayConfig(
                showLogo: true,
                logoText: 'CapStudio Ultra Long Brand Name 2027',
                showWatermark: true,
                watermarkText: '@capstudio_pro',
              ),
            ),
            PositionedDirectional(
              bottom: 8,
              start: 4,
              end: 4,
              child: StageHudPill(
                label: 'Ultra Long Preview HUD Pill Label 4K60 HDR10',
                dotColor: Color(0xFF22D3EE),
              ),
            ),
          ],
        ),
      ),
    ));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });
}
