// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_audio_studio_card.dart';
import 'package:capstudio_app/features/content_tools/nextgen_vision_studio_card.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/studio/pro_studio_timeline.dart';
import 'package:capstudio_app/features/studio/pro_studio_timeline_painters.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';

void main() {
  group('Next-Gen 6-Stem Remix & Auto-B-Roll Live Studio UI', () {
    testWidgets('NextGenAudioStudioCard mounts 6-Stem Remix section and runs dry-run', (
      WidgetTester tester,
    ) async {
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

      expect(find.byKey(const ValueKey<String>('nextgen_neural_stem_six_section')), findsOneWidget);
      await tester.ensureVisible(find.byKey(const ValueKey<String>('stem_six_solo_guitar')));
      await tester.tap(find.byKey(const ValueKey<String>('stem_six_solo_guitar')));
      await tester.tap(find.byKey(const ValueKey<String>('stem_six_duck_14')));
      await tester.tap(find.byKey(const ValueKey<String>('stem_six_bypass_chip')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('run_stem_six_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('run_stem_six_btn')));
      await tester.pump();

      expect(
        find.textContaining('6-Stem Remix (solo:guitar, duck 14 dB · 0-LSB bypass)'),
        findsOneWidget,
      );
    });

    testWidgets('NextGenVisionStudioCard mounts Auto-B-Roll Planner section and runs dry-run', (
      WidgetTester tester,
    ) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: NextGenVisionStudioCard(
                engine: engine,
                l10n: CapStudioL10n('en'),
                palette: StudioPalettes.paperLight,
              ),
            ),
          ),
        ),
      );

      expect(find.byKey(const ValueKey<String>('nextgen_semantic_broll_plan_section')), findsOneWidget);
      await tester.ensureVisible(find.byKey(const ValueKey<String>('broll_pacing_fast')));
      await tester.tap(find.byKey(const ValueKey<String>('broll_pacing_fast')));
      await tester.tap(find.byKey(const ValueKey<String>('broll_snap_120')));
      await tester.tap(find.byKey(const ValueKey<String>('broll_bypass_chip')));
      await tester.ensureVisible(find.byKey(const ValueKey<String>('run_semantic_broll_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('run_semantic_broll_btn')));
      await tester.pump();

      expect(
        find.textContaining('Auto-B-Roll Plan (1200–2500ms, snap 120ms, dedup · 0-LSB bypass)'),
        findsOneWidget,
      );
    });

    for (final Size vp in const <Size>[Size(120, 240), Size(3840, 2160)]) {
      testWidgets('Audio & Vision cards stay zero-overflow at ${vp.width.toInt()}x${vp.height.toInt()} in Arabic RTL', (
        WidgetTester tester,
      ) async {
        tester.view.physicalSize = vp;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final CapStudioEngineService engine = CapStudioEngineService();
        await tester.pumpWidget(
          MaterialApp(
            home: Directionality(
              textDirection: TextDirection.rtl,
              child: Scaffold(
                body: SingleChildScrollView(
                  child: Column(
                    children: <Widget>[
                      NextGenAudioStudioCard(
                        engine: engine,
                        l10n: CapStudioL10n('ar'),
                        palette: StudioPalettes.paperLight,
                      ),
                      NextGenVisionStudioCard(
                        engine: engine,
                        l10n: CapStudioL10n('ar'),
                        palette: StudioPalettes.obsidianPro,
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        );
        await tester.pump();
        expect(tester.takeException(), isNull);
      });
    }
  });

  group('Timeline Cross-Track Safety & Accessibility Tooltips', () {
    testWidgets('selecting static video clip prevents Split/Delete from mutating caption word', (
      WidgetTester tester,
    ) async {
      final EditorStudioController ctrl = EditorStudioController();
      final int initialWordCount = ctrl.words.length;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SizedBox(
              width: 960,
              height: 260,
              child: ProStudioTimelineDock(controller: ctrl, onScrub: (_) {}),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Tap static video track clip (v1) so _selectedTrackClip is active.
      final Finder v1Clip = find.descendant(of: find.byType(TimelineStaticTrackRow).first, matching: find.byType(GestureDetector)).first;
      expect(v1Clip, findsOneWidget);
      await tester.tap(v1Clip);
      await tester.pump();

      // Negative safety check: Split and Delete must NOT mutate T1 caption words.
      await tester.tap(find.byKey(const ValueKey<String>('timeline_split_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('timeline_delete_btn')));
      await tester.pump();
      expect(ctrl.words.length, equals(initialWordCount));
    });

    testWidgets('StudioShortcutHintBar exposes descriptive Keyboard Shortcuts tooltip', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioShortcutHintBar(onOpenShortcuts: () {}),
          ),
        ),
      );

      expect(find.byTooltip('Keyboard Shortcuts (?)'), findsOneWidget);
    });
  });
}
