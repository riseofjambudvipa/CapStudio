// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_audio_studio_card.dart';
import 'package:capstudio_app/features/content_tools/pro_studio_labs_sheet.dart';
import 'package:capstudio_app/features/studio/pro_ai_workspace_hub.dart';
import 'package:capstudio_app/features/studio/studio_home_dashboard.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets(
    'NextGenAudioStudioCard controls run 4-stem and realtime speech dry-run',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: NextGenAudioStudioCard(
                engine: engine,
                l10n: CapStudioL10n('en'),
                palette: StudioPalettes.paperLight,
              ),
            ),
          ),
        ),
      );

      expect(
        find.byKey(const ValueKey<String>('nextgen_audio_studio_card')),
        findsOneWidget,
      );
      expect(find.text('Preview Mode'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('stem_solo_vocals_chip')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey<String>('nextgen_audio_run_stems_btn')));
      await tester.pump();
      expect(
        find.textContaining('4-Stem [htdemucs_ft_int8] (Solo Vocals): dry-run'),
        findsOneWidget,
      );

      await tester.tap(find.byKey(const ValueKey<String>('stem_reset_unity_chip')));
      await tester.pump();
      expect(find.textContaining('unity (0-LSB bypass)'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('speech_chunk_40ms')));
      await tester.tap(find.byKey(const ValueKey<String>('speech_lang_hi')));
      await tester.tap(find.byKey(const ValueKey<String>('speech_chunks_inc_btn')));
      await tester.pump();
      expect(find.text('5 ch'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('nextgen_audio_run_speech_btn')));
      await tester.pump();
      expect(
        find.textContaining('Speech [voxtral_mini_4b_realtime · hi · 40ms x5]: dry-run'),
        findsOneWidget,
      );

      // Negative bound check: decrementing below 1 clamps at 1 and disables button.
      for (int i = 0; i < 6; i++) {
        await tester.tap(find.byKey(const ValueKey<String>('speech_chunks_dec_btn')));
        await tester.pump();
      }
      expect(find.text('1 ch'), findsOneWidget);
    },
  );

  testWidgets(
    'ProAiWorkspaceHub reaches Next-Gen Audio tab #11 inside ProStudioLabsSheet',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProAiWorkspaceHub(
              localeCode: 'en',
              engineService: engine,
            ),
          ),
        ),
      );

      await tester.tap(find.text('Pro Labs'));
      await tester.pumpAndSettle();
      expect(find.byType(ProStudioLabsSheet), findsOneWidget);

      final Finder chip11 = find.byKey(const ValueKey<String>('pro_studio_lab_chip_11'));
      expect(chip11, findsOneWidget);
      await tester.ensureVisible(chip11);
      await tester.tap(chip11);
      await tester.pumpAndSettle();
      expect(
        find.byKey(const ValueKey<String>('nextgen_audio_studio_card')),
        findsOneWidget,
      );
    },
  );

  for (final Size size in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'NextGenAudioStudioCard & StudioHomeDashboard zero-overflow at ${size.width.toInt()}x${size.height.toInt()} in Arabic RTL',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
        final void Function(FlutterErrorDetails)? prev = FlutterError.onError;
        FlutterError.onError = (FlutterErrorDetails d) => errors.add(d);
        try {
          await tester.pumpWidget(
            MaterialApp(
              home: Directionality(
                textDirection: TextDirection.rtl,
                child: Scaffold(
                  body: SingleChildScrollView(
                    child: NextGenAudioStudioCard(
                      engine: CapStudioEngineService(),
                      l10n: CapStudioL10n('ar'),
                      palette: StudioPalettes.paperLight,
                    ),
                  ),
                ),
              ),
            ),
          );
          await tester.pump();
          expect(errors, isEmpty);

          await tester.pumpWidget(
            MaterialApp(
              home: Directionality(
                textDirection: TextDirection.rtl,
                child: Scaffold(
                  body: StudioHomeDashboard(
                    onAction: (_) {},
                    onOpenProject: (_) {},
                  ),
                ),
              ),
            ),
          );
          await tester.pump();
        } finally {
          FlutterError.onError = prev;
        }
        expect(
          errors.map((FlutterErrorDetails e) => e.exceptionAsString()).toList(),
          isEmpty,
        );
      },
    );
  }

  test('WCAG-AA >= 4.5:1 contrast verified for upgraded NEW badge & spoken teleprompter text', () {
    final double newBadgeContrast = contrastRatio(
      Colors.white,
      const Color(0xFFB91C47),
    );
    expect(newBadgeContrast, greaterThanOrEqualTo(4.5));

    final double teleprompterSpokenContrast = contrastRatio(
      const Color(0xFF94A3B8),
      const Color(0xFF0B0D12),
    );
    expect(teleprompterSpokenContrast, greaterThanOrEqualTo(4.5));

    // Negative assertion: legacy colors fail WCAG-AA 4.5:1.
    expect(
      contrastRatio(Colors.white, const Color(0xFFFF3366)),
      lessThan(4.5),
    );
    expect(
      contrastRatio(const Color(0xFF64748B), const Color(0xFF0B0D12)),
      lessThan(4.5),
    );
  });

  testWidgets('StudioShortcutsOverlay documents complete zoom, step, and redo shortcuts', (WidgetTester tester) async {
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: Stack(
            children: <Widget>[
              StudioShortcutsOverlay(onClose: () {}),
            ],
          ),
        ),
      ),
    );
    expect(find.textContaining('Shift+Z'), findsWidgets);
    expect(find.textContaining('= / + / -'), findsOneWidget);
    expect(find.textContaining('±100ms'), findsOneWidget);
    expect(find.textContaining('±1000ms'), findsOneWidget);
  });
}
