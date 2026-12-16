// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Milestone 15.1 Live Shell Unification & Orphan Panel Wiring Tests
// Module:      apps/capstudio_app/test/m15_shell_unification_test.dart
// Purpose:     Verifies StudioProjectStore wiring in CapStudioApp, all 7
//              inspector tabs in ProStudioWorkspace, 141-style live gallery,
//              all newly wired orphan panels, and zero RenderFlex overflow at
//              120x240, 360x640, and 1280x720.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:capstudio_app/features/ai_studio/ai_studio_screen.dart';
import 'package:capstudio_app/features/autopilot/autopilot_screen.dart';
import 'package:capstudio_app/features/code_studio/code_studio_screen.dart';
import 'package:capstudio_app/features/editor/dual_lang_teleprompter.dart';
import 'package:capstudio_app/features/editor/word_panel/filler_find_replace.dart';
import 'package:capstudio_app/features/editor_panels/diarization_bgm_broll_panel.dart';
import 'package:capstudio_app/features/exporter/web_opfs_export_controller.dart';
import 'package:capstudio_app/features/plugins/wasm_plugin_manager_screen.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/pro_ai_workspace_hub.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/studio/retention_voice_panel.dart';
import 'package:capstudio_app/features/studio/studio_project_store.dart';
import 'package:capstudio_app/features/studio_manager/brand_kit_proxy_fonts_panel.dart';
import 'package:capstudio_app/main.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('M15.1 — 141-Style Parity Gallery & Project Store Wiring', () {
    test('kProCaptionParityPresets merges all 141 unique caption styles (120 + 21)', () {
      expect(kProCaptionParityPresets.length, equals(141));
      final Set<String> ids =
          kProCaptionParityPresets.map((ProCaptionStylePreset p) => p.id).toSet();
      expect(ids.length, equals(141));
      expect(ids.contains('doc_field_notes'), isTrue);
      expect(ids.contains('desi_chai_tapri'), isTrue);
      expect(ids.contains('hud_esports_crimson'), isTrue);
    });

    testWidgets('CapStudioApp wires StudioProjectStore and opens project into ProStudioWorkspace',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final StudioProjectStore store = StudioProjectStore(
        libraryPath: '/nonexistent/force_in_memory.so',
        autoLoad: true,
      );
      addTearDown(store.dispose);
      final StudioProjectRecord saved = store.saveProject(
        name: 'M15_Launch_Cut',
        timelinePayload: const <String, Object?>{'aspect_ratio': '9:16'},
      );

      await tester.pumpWidget(CapStudioApp(projectStore: store));
      await tester.pumpAndSettle();

      expect(find.text('M15_Launch_Cut'), findsOneWidget);
      final Finder projectCard =
          find.byKey(ValueKey<String>('home_project_card_${saved.id}'));
      await tester.ensureVisible(projectCard);
      await tester.tap(projectCard);
      await tester.pumpAndSettle();

      expect(find.byType(ProStudioWorkspace), findsOneWidget);
      final ProStudioWorkspace workspace =
          tester.widget<ProStudioWorkspace>(find.byType(ProStudioWorkspace));
      expect(workspace.projectTitle, equals('M15_Launch_Cut'));
      expect(workspace.activeProject?.id, equals(saved.id));
      expect(find.text('141 / 141'), findsOneWidget);
      expect(find.text('Presets (141)'), findsOneWidget);
    });
  });

  group('M15.1 — All 7 Tabs & Orphan Panels Reachable in ProStudioWorkspace', () {
    testWidgets('reaches every newly wired orphan panel and 141 styles at 1280x720',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProStudioWorkspace(
              initialTab: ProInspectorTab.styles,
              onTabChanged: (_) {},
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // 1. Live 141-style gallery exposes extended parity styles
      expect(find.text('141 / 141'), findsOneWidget);
      await tester.enterText(
        find.byKey(const ValueKey<String>('style_gallery_search')),
        'Doc Field Notes',
      );
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('style_card_doc_field_notes')), findsOneWidget);

      // Helper to tap a tab inside the compact top toolbar SegmentedControl
      Future<void> tapToolbarTab(String label) async {
        final Finder tabText = find.descendant(
          of: find.byKey(const ValueKey<String>('studio_toolbar_tabs')),
          matching: find.text(label),
        );
        await tester.ensureVisible(tabText);
        await tester.tap(tabText);
        await tester.pumpAndSettle();
      }

      // 2. Words -> DualLangTeleprompterPanel + FillerFindReplaceDialog
      await tapToolbarTab('Words');
      final Finder prompterChip =
          find.byKey(const ValueKey<String>('word_panel_section_teleprompter'));
      await tester.ensureVisible(prompterChip);
      await tester.tap(prompterChip);
      await tester.pumpAndSettle();
      expect(find.byType(DualLangTeleprompterPanel), findsOneWidget);

      final Finder fillerBtn =
          find.byKey(const ValueKey<String>('word_panel_filler_find_replace_btn'));
      await tester.ensureVisible(fillerBtn);
      await tester.tap(fillerBtn);
      await tester.pumpAndSettle();
      expect(find.byType(FillerFindReplaceDialog), findsOneWidget);
      Navigator.of(tester.element(find.byType(FillerFindReplaceDialog))).pop();
      await tester.pumpAndSettle();

      // 3. B-Roll -> DiarizationBgmBrollPanel
      await tapToolbarTab('B-Roll');
      final Finder speakersTab = find.byKey(const Key('editor_panel_tab_speakersBgm'));
      await tester.ensureVisible(speakersTab);
      await tester.tap(speakersTab);
      await tester.pumpAndSettle();
      expect(find.byType(DiarizationBgmBrollPanel), findsOneWidget);

      // 4. AI Tools -> AiStudioScreen, AutopilotDashboardScreen, CodeStudioScreen
      await tapToolbarTab('AI Tools');
      expect(find.byType(ProAiWorkspaceHub), findsOneWidget);
      for (final (String subLabel, Type screenType) in <(String, Type)>[
        ('AI Studio', AiStudioScreen),
        ('Autopilot', AutopilotDashboardScreen),
        ('Code Studio', CodeStudioScreen),
      ]) {
        final Finder subTab = find.descendant(
          of: find.byKey(const ValueKey<String>('pro_ai_hub_tabs')),
          matching: find.text(subLabel),
        );
        await tester.ensureVisible(subTab);
        await tester.tap(subTab);
        await tester.pumpAndSettle();
        expect(find.byType(screenType), findsOneWidget);
      }

      // 5. Export -> WebOpfsExportStatusCard
      await tapToolbarTab('Export');
      expect(find.byType(WebOpfsExportStatusCard), findsOneWidget);

      // 6. Pro NLE (toolbar) -> RetentionVoicePanel via Voice & Coach tab
      await tapToolbarTab('Pro NLE');
      final Finder voiceCoachTab = find.text('Voice & Coach');
      await tester.ensureVisible(voiceCoachTab);
      await tester.tap(voiceCoachTab);
      await tester.pumpAndSettle();
      expect(find.byType(RetentionVoicePanel), findsOneWidget);

      // 7. Studio Packs (toolbar) -> BrandKitProxyFontsPanel + WasmPluginManagerScreen
      await tapToolbarTab('Studio Packs');
      final Finder brandTab = find.byKey(const Key('studio_tab_brandKit'));
      await tester.ensureVisible(brandTab);
      await tester.tap(brandTab);
      await tester.pumpAndSettle();
      expect(find.byType(BrandKitProxyFontsPanel), findsOneWidget);

      final Finder wasmTab = find.byKey(const Key('studio_tab_wasmPlugins'));
      await tester.ensureVisible(wasmTab);
      await tester.tap(wasmTab);
      await tester.pumpAndSettle();
      expect(find.byType(WasmPluginManagerScreen), findsOneWidget);
    });
  });

  group('M15.1 — Zero RenderFlex Overflow Matrix (120x240, 360x640, 1280x720)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'CapStudioApp and ProStudioWorkspace (all 7 tabs) have zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = errors.add;

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          try {
            await tester.pumpWidget(const CapStudioApp());
            await tester.pumpAndSettle();

            for (final ProInspectorTab tab in ProInspectorTab.values) {
              await tester.pumpWidget(
                MaterialApp(
                  home: Scaffold(
                    body: ProStudioWorkspace(
                      initialTab: tab,
                      onTabChanged: (_) {},
                    ),
                  ),
                ),
              );
              await tester.pumpAndSettle();
            }
          } finally {
            FlutterError.onError = prev;
          }

          expect(errors, isEmpty);
          expect(tester.takeException(), isNull);
        },
      );
    }
  });
}
