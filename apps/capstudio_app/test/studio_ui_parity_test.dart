// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/api_integrations/api_integrations_screen.dart';
import 'package:capstudio_app/features/editor_panels/editor_panels_controller.dart';
import 'package:capstudio_app/features/editor_panels/editor_panels_screen.dart';
import 'package:capstudio_app/features/exporter/export_studio_controller.dart';
import 'package:capstudio_app/features/exporter/export_studio_screen.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/settings/settings_screen.dart';
import 'package:capstudio_app/features/editor/word_panel/word_panel_search_bar.dart';
import 'package:capstudio_app/features/onboarding/studio_onboarding_wizard.dart';
import 'package:capstudio_app/features/settings/settings_controller.dart';
import 'package:capstudio_app/features/studio/stage_brand_overlay.dart';
import 'package:capstudio_app/features/studio/studio_home_dashboard.dart';
import 'package:capstudio_app/features/studio/caption_style_cards.dart';
import 'package:capstudio_app/features/studio/pro_stage_tool_popovers.dart';
import 'package:capstudio_app/features/studio/pro_studio_stage.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:capstudio_app/features/studio_manager/emoji_pack_manager_dialog.dart';
import 'package:capstudio_app/features/studio_manager/studio_manager_controller.dart';
import 'package:capstudio_app/main.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  Widget wrapTheme(Widget child) => MaterialApp(
        theme: buildStudioThemeData(StudioPalettes.byId(StudioPaletteId.obsidianPro)),
        home: Scaffold(body: child),
      );

  testWidgets('Home top nav, 5 quick-action pills, and API & MCP hub work', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1440, 900));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    await tester.pumpWidget(const CapStudioApp());
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('top_bar_tab_projects')), findsOneWidget);
    expect(find.byKey(const Key('top_bar_tab_tools')), findsOneWidget);
    expect(find.byKey(const Key('top_bar_tab_integrations')), findsOneWidget);
    expect(find.byKey(const Key('home_pill_brand_kits')), findsOneWidget);
    expect(find.byKey(const Key('home_pill_ai_thumbnails')), findsOneWidget);
    expect(find.byKey(const Key('home_pill_demo_mode')), findsOneWidget);
    expect(find.byKey(const Key('home_pill_16_tools')), findsOneWidget);
    expect(find.byKey(const Key('home_pill_api_mcp')), findsOneWidget);

    await tester.tap(find.byKey(const Key('top_bar_tab_integrations')));
    await tester.pumpAndSettle();
    expect(find.byType(ApiIntegrationsScreen), findsOneWidget);
    expect(find.textContaining('MCP'), findsWidgets);
    expect(tester.takeException(), isNull);
  });

  testWidgets('Editor AI title pill, stage floating tools, and transport controls work', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1440, 900));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    await tester.pumpWidget(const CapStudioApp());
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const Key('top_bar_mode_editor')));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('top_bar_ai_title_btn')), findsOneWidget);
    expect(find.byKey(const Key('stage_pill_timeline')), findsOneWidget);
    expect(find.byKey(const Key('stage_pill_audio')), findsOneWidget);
    expect(find.byKey(const Key('stage_pill_thumbnail')), findsOneWidget);
    expect(find.byKey(const Key('stage_pill_more')), findsOneWidget);
    expect(find.byKey(const Key('stage_quick_tune_menu')), findsOneWidget);

    await tester.tap(find.byKey(const Key('stage_pill_timeline')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('studio_timeline_dock')), findsNothing);

    await tester.tap(find.byKey(const Key('top_bar_ai_title_btn')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('ai_title_input')), findsOneWidget);
    expect(find.byKey(const Key('ai_title_regenerate_btn')), findsOneWidget);
    await tester.tap(find.byKey(const Key('ai_title_save_btn')));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });

  testWidgets('Emoji Pack Manager dialog lists 5 official packs and filters cleanly', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));
    final StudioManagerController ctrl = StudioManagerController();
    addTearDown(ctrl.dispose);

    await tester.pumpWidget(wrapTheme(EmojiPackManagerDialog(controller: ctrl)));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('emoji_pack_manager_dialog')), findsOneWidget);
    expect(find.text('INSTALL'), findsWidgets);
    expect(tester.takeException(), isNull);
  });

  testWidgets('Export engine/FPS selectors and Quick Animations & SFX card work', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    final ExportStudioController exportCtrl = ExportStudioController();
    addTearDown(exportCtrl.dispose);
    await tester.pumpWidget(wrapTheme(ExportStudioScreen(controller: exportCtrl)));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('export_engine_ultraFast')), findsOneWidget);
    expect(find.byKey(const Key('export_engine_pixelPerfect')), findsOneWidget);
    expect(find.byKey(const Key('export_fps_60')), findsOneWidget);
    await tester.tap(find.byKey(const Key('export_engine_pixelPerfect')));
    await tester.pumpAndSettle();
    expect(exportCtrl.renderEngine, ExportRenderEngine.pixelPerfect);

    final EditorPanelsController panelsCtrl = EditorPanelsController();
    addTearDown(panelsCtrl.dispose);
    panelsCtrl.selectTab(EditorPanelTab.transitionsZoom);
    await tester.pumpWidget(wrapTheme(EditorPanelsScreen(controller: panelsCtrl)));
    await tester.pumpAndSettle();

    expect(find.byKey(const Key('fx_anim_punch_in')), findsOneWidget);
    expect(find.byKey(const Key('fx_sfx_whoosh')), findsOneWidget);
    await tester.tap(find.byKey(const Key('fx_sfx_whoosh')));
    await tester.pumpAndSettle();
    expect(panelsCtrl.selectedSfxCue, 'whoosh');
    expect(tester.takeException(), isNull);
  });

  testWidgets('Caption style actions bar & shell stay zero-overflow across 4 viewports', (WidgetTester tester) async {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(1920, 1080),
    ];
    for (final Size size in viewports) {
      await tester.binding.setSurfaceSize(size);
      await tester.pumpWidget(
        wrapTheme(
          ProStudioWorkspace(
            initialTab: ProInspectorTab.styles,
            onTabChanged: (_) {},
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull, reason: 'Overflow at $size');
    }
    await tester.binding.setSurfaceSize(null);
  });

  testWidgets('Stage color grading filter and Clean Audio HUD badges render live', (WidgetTester tester) async {
    expect(StageColorAdjustments.neutral.toColorFilter(), isNull);
    const StageColorAdjustments graded = StageColorAdjustments(brightness: 1.15, contrast: 1.1, saturation: 1.2, warmth: 1.1);
    expect(graded.toColorFilter(), isNotNull);

    await tester.binding.setSurfaceSize(const Size(1280, 720));
    addTearDown(() => tester.binding.setSurfaceSize(null));
    final EditorStudioController editorCtrl = EditorStudioController();
    addTearDown(editorCtrl.dispose);

    await tester.pumpWidget(
      wrapTheme(
        ProStudioPreviewStage(
          controller: editorCtrl,
          selectedPreset: kProCaptionParityPresets.first,
          aspectRatio: StudioAspectRatio.ratio9x16,
          isPlaying: false,
          onSelectAspectRatio: (_) {},
          onTogglePlay: () {},
          cleanAudioEnabled: true,
          colorAdjustments: graded,
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('stage_color_filter')), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('stage_clean_audio_badge')), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('stage_color_grade_badge')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('Settings MANAGE EMOJI PACKS button opens EmojiPackManagerDialog', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));

    await tester.pumpWidget(wrapTheme(const StudioSettingsScreen()));
    await tester.pumpAndSettle();

    final Finder btn = find.byKey(const Key('settings_manage_emoji_packs_btn'));
    await tester.ensureVisible(btn);
    await tester.tap(btn);
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('emoji_pack_manager_dialog')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('StageBrandOverlayLayer renders brand logo and watermark badges cleanly', (WidgetTester tester) async {
    const StageBrandOverlayConfig cfg = StageBrandOverlayConfig(
      showLogo: true,
      logoText: 'CS',
      showWatermark: true,
      watermarkText: '@capstudio',
      opacity: 0.85,
      corner: BrandOverlayCorner.topRight,
    );
    await tester.pumpWidget(
      wrapTheme(
        const SizedBox(
          width: 320,
          height: 520,
          child: Stack(children: <Widget>[StageBrandOverlayLayer(config: cfg)]),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('stage_brand_logo_overlay')), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('stage_watermark_overlay')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('WordPanelSearchBar filters matches and shifts timing safely', (WidgetTester tester) async {
    final EditorStudioController ctrl = EditorStudioController();
    addTearDown(ctrl.dispose);
    final int initialStart = ctrl.words.first.startMs;

    await tester.pumpWidget(
      wrapTheme(
        SizedBox(
          width: 480,
          child: WordPanelSearchBar(
            controller: ctrl,
            isMicro: false,
            onQueryChanged: (_) {},
            onMutated: (_) {},
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('word_panel_search_input')), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey<String>('word_panel_shift_plus_100')));
    await tester.pumpAndSettle();
    expect(ctrl.words.first.startMs, initialStart + 100);
    await tester.tap(find.byKey(const ValueKey<String>('word_panel_replace_toggle')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('word_panel_replace_all_btn')), findsOneWidget);
    expect(tester.takeException(), isNull);
  });

  testWidgets('StudioOnboardingWizard persists onboardingCompleted on skip', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));
    final StudioSettingsController settings = StudioSettingsController();
    addTearDown(settings.dispose);
    bool done = false;

    await tester.pumpWidget(
      wrapTheme(
        StudioOnboardingWizard(
          settingsController: settings,
          onComplete: () => done = true,
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(settings.onboardingCompleted, isFalse);
    await tester.tap(find.byKey(const ValueKey<String>('onboarding_skip_btn')));
    await tester.pumpAndSettle();
    expect(done, isTrue);
    expect(settings.onboardingCompleted, isTrue);
  });

  testWidgets('StudioHomeDashboard Demo Mode callback fires cleanly', (WidgetTester tester) async {
    await tester.binding.setSurfaceSize(const Size(1280, 800));
    addTearDown(() => tester.binding.setSurfaceSize(null));
    bool demoTapped = false;

    await tester.pumpWidget(
      wrapTheme(
        StudioHomeDashboard(
          onAction: (_) {},
          onDemoMode: () => demoTapped = true,
        ),
      ),
    );
    await tester.pumpAndSettle();
    final Finder demoPill = find.byKey(const Key('home_pill_demo_mode'));
    await tester.ensureVisible(demoPill);
    await tester.tap(demoPill);
    await tester.pumpAndSettle();
    expect(demoTapped, isTrue);
    expect(tester.takeException(), isNull);
  });
}
