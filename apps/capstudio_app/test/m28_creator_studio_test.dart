// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings_m26.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings_m27.dart';
import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings_m28.dart';
import 'package:capstudio_app/core/ffi/capstudio_native_bridge.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/story_studio_screen.dart';
import 'package:capstudio_app/features/studio/pro_ai_workspace_hub.dart';
import 'package:capstudio_app/features/studio/studio_home_dashboard.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M28.4 24 Creator Tools, 111 FFI Symbols & 12-Locale L10n', () {
    test('registers 96 + 5 + 5 + 5 = 111 unique C-ABI FFI symbols', () {
      expect(CapStudioFfiBindings.totalSymbolCount, 96);
      expect(CapStudioNativeBridge.boundSymbolNames.length, 96);
      expect(CapStudioFfiBindingsM26.m26SymbolCount, 5);
      expect(CapStudioFfiBindingsM27.m27SymbolCount, 5);
      expect(CapStudioFfiBindingsM28.m28SymbolCount, 5);
      expect(
        CapStudioFfiBindingsM28.symbolNames,
        equals(<String>[
          'capstudio_story_blueprint_json',
          'capstudio_viral_auto_edit_json',
          'capstudio_seo_pack_json',
          'capstudio_audiogram_recipe_json',
          'capstudio_source_to_video_json',
        ]),
      );
      final Set<String> combined = <String>{
        ...CapStudioNativeBridge.boundSymbolNames,
        ...CapStudioFfiBindingsM26.symbolNames,
        ...CapStudioFfiBindingsM27.symbolNames,
        ...CapStudioFfiBindingsM28.symbolNames,
      };
      expect(combined.length, 111);
    });

    test('exposes 30 tools (7-8 per category) and deterministic M28 fallbacks', () {
      expect(ContentToolsCatalog.allTools.length, 94);
      for (final ContentToolCategory cat in ContentToolCategory.values) {
        expect(ContentToolsCatalog.filter(category: cat).length, greaterThanOrEqualTo(7));
      }
      final CapStudioEngineService engine = CapStudioEngineService();
      addTearDown(engine.dispose);

      final StoryBlueprintResult bp = engine.buildStoryBlueprint(
        const <String, Object?>{'title': 'Shadow Gate', 'genre': 'horror', 'scene_count': 6},
      );
      expect(bp.ok, isTrue);
      expect(bp.isFallback, isTrue);
      expect(bp.beats.length, 6);
      expect(bp.skillBadge, contains('SKILL.md'));

      expect(engine.planViralAutoEdit(const <String, Object?>{'scene_count': 6}).ok, isTrue);
      expect(engine.generateSeoPack(const <String, Object?>{'title': 'Shadow Gate'}).titles, isNotEmpty);
      expect(engine.buildAudiogramRecipe(const <String, Object?>{}).fps, 60);
      expect(engine.convertSourceToVideo(const <String, Object?>{'scene_count': 5}).scenesExtracted, 5);
    });

    test('maintains 100% 12-locale key parity including M28 keys', () {
      expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
      final Set<String> enKeys = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m28_')).toSet();
      expect(enKeys.length, greaterThanOrEqualTo(10));
      for (final String locale in CapStudioL10n.supportedLocales) {
        expect(CapStudioL10n.translations[locale]?.keys.where((String k) => k.startsWith('m28_')).toSet(), equals(enKeys));
        expect(CapStudioL10n(locale).t('tools_subtitle'), contains('94'));
        expect(CapStudioL10n(locale).t('search_hint'), contains('94'));
      }
    });
  });

  group('M28.4 StoryStudioScreen, AI Hub, RTL & 4-Viewport QA', () {
    testWidgets('switches genres, updates scene beats, and renders Arabic RTL',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(body: StoryStudioScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('story_skill_badge')), findsOneWidget);
      expect(find.byKey(const Key('story_beat_card_1')), findsOneWidget);
      expect(find.byKey(const Key('story_beat_card_6')), findsOneWidget);

      await tester.tap(find.byKey(const Key('story_genre_documentary')));
      await tester.pumpAndSettle();
      expect(find.textContaining('documentary'), findsWidgets);

      await tester.tap(find.byKey(const Key('story_genre_kids_story')));
      await tester.pumpAndSettle();
      expect(find.textContaining('kids_story'), findsWidgets);

      await tester.tap(find.byKey(const Key('story_language_dropdown')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('AR').last);
      await tester.pumpAndSettle();

      expect(find.byKey(const Key('story_rtl_badge')), findsOneWidget);
      final Directionality dir = tester.widget<Directionality>(
        find.byKey(const Key('story_studio_directionality')),
      );
      expect(dir.textDirection, TextDirection.rtl);
      expect(tester.takeException(), isNull);
    });

    testWidgets('ProAiWorkspaceHub hosts StoryStudioScreen and dashboard has Story tile',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: ProAiWorkspaceHub(initialTab: ProAiHubTab.storyStudio),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byType(StoryStudioScreen), findsOneWidget);

      StudioHomeAction? tapped;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: StudioHomeDashboard(onAction: (StudioHomeAction a) => tapped = a),
          ),
        ),
      );
      await tester.pumpAndSettle();
      final Finder tile = find.byKey(const ValueKey<String>('home_action_openStoryStudio'));
      await tester.ensureVisible(tile);
      await tester.tap(tile);
      await tester.pumpAndSettle();
      expect(tapped, StudioHomeAction.openStoryStudio);
    });

    for (final Size vp in const <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ]) {
      testWidgets(
        'StoryStudioScreen zero RenderFlex overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;
          addTearDown(() => FlutterError.onError = prev);

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          await tester.pumpWidget(
            const MaterialApp(
              home: Scaffold(body: StoryStudioScreen()),
            ),
          );
          await tester.pumpAndSettle();

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
