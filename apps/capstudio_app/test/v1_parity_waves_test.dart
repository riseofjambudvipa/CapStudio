// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/word_panel/caption_chunk_engine.dart';
import 'package:capstudio_app/features/editor/word_panel/emoji_pack_picker_dialog.dart';
import 'package:capstudio_app/features/editor/word_panel/word_panel_screen.dart';
import 'package:capstudio_app/features/onboarding/studio_onboarding_wizard.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:capstudio_app/features/settings/settings_screen.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/studio/studio_home_dashboard.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Widget _studioApp(Widget child) {
  return MaterialApp(
    theme: buildStudioThemeData(StudioPalettes.byId(StudioPaletteId.obsidianPro)),
    home: Scaffold(body: child),
  );
}

void main() {
  group('Wave 1 — Settings Theme/Emoji Cards, Save Pill & Stage Crop/Fit/Speed/Mute', () {
    testWidgets('Settings renders Visual Theme & Emoji Packs cards and Export Threads slider', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      final StudioSettingsController ctrl = StudioSettingsController();
      addTearDown(ctrl.dispose);

      await tester.pumpWidget(_studioApp(StudioSettingsScreen(controller: ctrl)));
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('settings_mode_light')), findsOneWidget);
      expect(find.byKey(const Key('settings_mode_dark')), findsOneWidget);
      expect(find.byKey(const Key('settings_manage_emoji_packs_btn')), findsOneWidget);
      expect(find.text('Light Studio'), findsOneWidget);
      expect(find.text('Dark Studio'), findsOneWidget);
      expect(find.text('MANAGE EMOJI PACKS'), findsOneWidget);
      expect(find.byKey(const Key('settings_emoji_lang_dropdown')), findsOneWidget);
      await tester.tap(find.text('Transcription').first);
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('settings_export_threads_slider')), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('Editor workspace exposes Crop/Fit, Speed menu, and Mute toggle', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1440, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      await tester.pumpWidget(
        _studioApp(
          ProStudioWorkspace(
            initialTab: ProInspectorTab.styles,
            onTabChanged: (_) {},
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byKey(const ValueKey<String>('stage_fit_crop')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('stage_mute_btn')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('stage_speed_menu')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('stage_fit_crop')));
      await tester.tap(find.byKey(const ValueKey<String>('stage_mute_btn')));
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);
    });
  });

  group('Wave 2 — Home Dashboard 5-Card Row, Filter/Folders Bar & 4-Step Onboarding', () {
    testWidgets('Home Dashboard renders Emoji banner, 5 creation cards, filter bar, and dismisses banner', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1440, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      await tester.pumpWidget(_studioApp(StudioHomeDashboard(onAction: (_) {})));
      await tester.pumpAndSettle();

      expect(find.byKey(const ValueKey<String>('home_emoji_packs_banner')), findsOneWidget);
      expect(find.text('Generate Captions'), findsOneWidget);
      expect(find.text('Magic Clips'), findsOneWidget);
      expect(find.text('Faceless Videos'), findsOneWidget);
      expect(find.text('Localise MAX'), findsOneWidget);
      expect(find.text('Talking Avatar'), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('home_projects_search')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('home_new_folder_btn')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('home_emoji_banner_dismiss')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('home_emoji_packs_banner')), findsNothing);
      expect(tester.takeException(), isNull);
    });

    testWidgets('4-step StudioOnboardingWizard navigates steps 1→4 and completes', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      bool completed = false;
      await tester.pumpWidget(_studioApp(StudioOnboardingWizard(onComplete: () => completed = true)));
      await tester.pumpAndSettle();

      expect(find.byKey(const ValueKey<String>('onboarding_step_welcome')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('onboarding_next_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('onboarding_step_engines')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('onboarding_next_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('onboarding_step_packs')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('onboarding_next_btn')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('onboarding_step_ready')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('onboarding_launch_btn')));
      await tester.pumpAndSettle();
      expect(completed, isTrue);
      expect(tester.takeException(), isNull);
    });
  });

  group('Wave 3 — CaptionChunkEngine, ChunkCaptionCard, TransitionBadge & 5-Pack Emoji Picker', () {
    test('CaptionChunkEngine groups by pause gap, sentence punctuation, and clamps overlaps', () {
      const List<CaptionWord> words = <CaptionWord>[
        CaptionWord(id: '1', text: 'When', startMs: 0, endMs: 300),
        CaptionWord(id: '2', text: 'I', startMs: 300, endMs: 500),
        CaptionWord(id: '3', text: 'won.', startMs: 500, endMs: 900),
        CaptionWord(id: '4', text: 'Next', startMs: 1500, endMs: 1900),
        CaptionWord(id: '5', text: 'clip', startMs: 1850, endMs: 2400),
      ];
      final List<CaptionChunk> chunks = CaptionChunkEngine.buildChunks(words);
      expect(chunks.length, 2);
      expect(chunks[0].joinedText, 'When I won.');
      expect(chunks[1].joinedText, 'Next clip');
      expect(CaptionChunkEngine.activeChunkIndex(chunks, 400), 0);
      expect(CaptionChunkEngine.activeChunkIndex(chunks, 1700), 1);
      expect(CaptionChunkEngine.formatRange(580, 1350), '0.58s → 1.35s');
    });

    testWidgets('WordPanelScreen renders ChunkCaptionCards, TransitionBadge, and opens 5-Pack SELECT EMOJI dialog', (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      final EditorStudioController ctrl = EditorStudioController();
      addTearDown(ctrl.dispose);

      await tester.pumpWidget(_studioApp(WordPanelScreen(controller: ctrl)));
      await tester.pumpAndSettle();

      expect(find.text('CAPTION LIST'), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('caption_chunk_card_0')), findsOneWidget);
      expect(find.byKey(const ValueKey<String>('chunk_transition_badge_0')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey<String>('chunk_emoji_pack_btn_0')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('emoji_pack_picker_dialog')), findsOneWidget);
      expect(find.text('SELECT EMOJI'), findsOneWidget);
      expect(kEmojiStylePacks.length, 7);

      await tester.tap(find.byKey(const ValueKey<String>('emoji_tile_😂')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('emoji_pack_picker_dialog')), findsNothing);
      expect(ctrl.words.first.emoji, '😂');
      expect(tester.takeException(), isNull);
    });
  });
}
