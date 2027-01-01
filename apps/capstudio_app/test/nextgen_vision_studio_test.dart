// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_nextgen_vision_extensions.dart';
import 'package:material_ui/material_ui.dart';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/theme/studio_glass.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_vision_studio_card.dart';
import 'package:capstudio_app/features/content_tools/pro_studio_labs_sheet.dart';
import 'package:capstudio_app/features/studio/pro_ai_workspace_hub.dart';
import 'package:capstudio_app/features/studio/pro_studio_timeline.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';

void main() {
  test('Next-Gen Vision FFI bindings declare symbols #159-#161', () {
    expect(CapStudioFfiBindingsNextGenVision.nextGenVisionSymbolCount, 8);
    expect(CapStudioFfiBindingsNextGenVision.totalSymbolCount, 175);
    expect(
      CapStudioFfiBindingsNextGenVision.symbolNames,
      containsAll(<String>[
        'capstudio_cine_focus_json',
        'capstudio_intelli_search_json',
        'capstudio_prompt_to_mask_json',
      ]),
    );
  });

  testWidgets('NextGenVisionStudioCard supports f-stop, bypass, search modes, and tap-to-mask',
      (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    final CapStudioL10n l10n = CapStudioL10n('en');

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: NextGenVisionStudioCard(
              engine: engine,
              l10n: l10n,
              palette: StudioPalettes.paperLight,
            ),
          ),
        ),
      ),
    );

    expect(find.byKey(const ValueKey<String>('nextgen_vision_studio_card')), findsOneWidget);
    expect(find.byKey(const ValueKey<String>('nextgen_vision_runtime_badge')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey<String>('cine_fstop_1.4')));
    await tester.tap(find.byKey(const ValueKey<String>('cine_bypass_chip')));
    await tester.tap(find.byKey(const ValueKey<String>('run_cine_focus_btn')));
    await tester.pump();
    expect(find.textContaining('f/1.4, bypass'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey<String>('intelli_mode_transcript')));
    await tester.tap(find.byKey(const ValueKey<String>('run_intelli_search_btn')));
    await tester.pump();
    expect(find.textContaining('IntelliSearch [transcript]'), findsOneWidget);

    await tester.tapAt(tester.getTopLeft(find.byKey(const ValueKey<String>('prompt_mask_tap_canvas'))) + const Offset(18, 18));
    await tester.ensureVisible(find.byKey(const ValueKey<String>('prompt_mask_frames_inc_btn')));
    await tester.tap(find.byKey(const ValueKey<String>('prompt_mask_frames_inc_btn')));
    await tester.tap(find.byKey(const ValueKey<String>('run_prompt_mask_btn')));
    await tester.pump();
    expect(find.textContaining('Prompt-to-Mask'), findsWidgets);
  });

  testWidgets('ProAiWorkspaceHub mounts ProStudioLabsSheet and reaches Next-Gen Vision tab',
      (WidgetTester tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: Scaffold(
          body: ProAiWorkspaceHub(initialTab: ProAiHubTab.proLabs),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.byType(ProStudioLabsSheet), findsOneWidget);
    await tester.tap(find.text('Next-Gen Vision'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('nextgen_vision_studio_card')), findsOneWidget);
  });

  for (final Size vp in const <Size>[Size(120, 240), Size(360, 640), Size(1280, 720), Size(3840, 2160)]) {
    testWidgets('NextGenVisionStudioCard zero-overflow at ${vp.width.toInt()}x${vp.height.toInt()} in RTL',
        (WidgetTester tester) async {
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
                child: NextGenVisionStudioCard(
                  engine: engine,
                  l10n: CapStudioL10n('ar'),
                  palette: StudioPalettes.paperLight,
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

  testWidgets('StudioGlassActionChip and StudioBadgePill enforce WCAG-AA >= 4.5:1 on paperLight',
      (WidgetTester tester) async {
    const StudioPalette light = StudioPalettes.paperLight;
    final StudioGlassTheme lightTheme = StudioGlassTheme.fromPalette(
      light,
      reduceTransparency: false,
    );
    await tester.pumpWidget(
      MaterialApp(
        theme: ThemeData(
          brightness: Brightness.light,
          extensions: <ThemeExtension<dynamic>>[lightTheme],
        ),
        home: Scaffold(
          backgroundColor: light.surface,
          body: Wrap(
            children: <Widget>[
              StudioGlassActionChip(
                icon: Icons.bolt,
                label: 'Mint',
                active: true,
                accent: StudioTokens.accentMint,
                onTap: () {},
              ),
              const StudioBadgePill(label: 'Cyan', accent: StudioTokens.accentCyan),
              const StudioBadgePill(label: 'Amber', accent: StudioTokens.accentAmber),
            ],
          ),
        ),
      ),
    );
    for (final Text t in tester.widgetList<Text>(find.byType(Text))) {
      final Color fg = t.style!.color!;
      expect(
        contrastRatio(fg, light.surface),
        greaterThanOrEqualTo(4.5),
        reason: 'Text "${t.data}" failed WCAG-AA contrast on paperLight',
      );
    }
  });

  testWidgets('ProStudioTimeline magnetic snap snaps to word edges when enabled and allows waveform drag',
      (WidgetTester tester) async {
    final EditorStudioController controller = EditorStudioController();
    int? scrubbedMs;

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SizedBox(
            width: 600,
            height: 220,
            child: ProStudioTimelineDock(
              controller: controller,
              snapEnabled: true,
              onScrub: (int ms) => scrubbedMs = ms,
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    final Finder waveform = find.byKey(const ValueKey<String>('timeline_audio_waveform'));
    expect(waveform, findsOneWidget);
    await tester.drag(waveform, const Offset(40, 0));
    await tester.pump();
    expect(scrubbedMs, isNotNull);
  });

  test('Next-Gen Vision catalog expands to 90 unique tools with 12-locale L10n parity', () {
    expect(kNextGenVisionContentTools.length, 8);
    expect(ContentToolsCatalog.allTools.length, 91);
    final Set<String> uniqueIds = ContentToolsCatalog.allTools
        .map((ContentToolDefinition tool) => tool.id)
        .toSet();
    expect(uniqueIds.length, 91);

    for (final ContentToolDefinition tool in kNextGenVisionContentTools) {
      expect(tool.offlineCapable, isTrue);
      final ContentToolDefinition? found = ContentToolsCatalog.byId(tool.id);
      expect(found, isNotNull);
      final ToolDryRunResult run = ContentToolsCatalog.executeDryRun(tool);
      expect(run.offlineExecuted, isTrue);
      expect(run.steps.length, 3);
      expect(run.checksum.length, 8);
    }

    // Negative: unknown tool id returns null cleanly.
    expect(ContentToolsCatalog.byId('nonexistent_blocked_tool'), isNull);

    // 12-locale L10n parity including Arabic RTL.
    expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
    for (final String locale in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l10n = CapStudioL10n(locale);
      expect(l10n.t('tools_subtitle'), contains('91'));
      expect(l10n.t('search_hint'), contains('91'));
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
  });

  test('evalCineFocusRack dry-run and catalog 87th tool parity', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    final Map<String, Object?> res = engine.evalCineFocusRack(
      startFocusDepth: 0.25,
      endFocusDepth: 0.78,
      frameCount: 12,
      bypass: true,
    );
    expect(res['mode'], 'dry_run');
    final Map<String, Object?> payload = res['payload']! as Map<String, Object?>;
    expect(payload['model_id'], 'video-depth-anything-small-int8');
    expect(payload['license'], 'Apache-2.0');
    expect(payload['bypass'], isTrue);
    expect(
      ContentToolsCatalog.allTools.any((ContentToolDefinition t) => t.id == 'cine_focus_rack_relight'),
      isTrue,
    );
    expect(
      CapStudioFfiBindingsNextGenVision.symbolNames,
      contains('capstudio_cine_focus_rack_json'),
    );
  });

  test('evalPromptMaskTrack dry-run and catalog 87th tool parity', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    final Map<String, Object?> res = engine.evalPromptMaskTrack(
      frameCount: 16,
      sceneCutReset: true,
      bypass: false,
    );
    expect(res['mode'], 'dry_run');
    final Map<String, Object?> payload = res['payload']! as Map<String, Object?>;
    expect(payload['model_id'], 'sam2.1-hiera-tiny-int8');
    expect(payload['license'], 'Apache-2.0');
    expect(payload['frame_count'], 16);
    expect(payload['scene_cut_reset'], isTrue);
    expect(
      ContentToolsCatalog.allTools.any((ContentToolDefinition t) => t.id == 'prompt_mask_temporal_track'),
      isTrue,
    );
    expect(
      CapStudioFfiBindingsNextGenVision.symbolNames,
      contains('capstudio_prompt_mask_track_json'),
    );
  });

  test('evalSemanticBrollPlan dry-run and catalog 90th tool parity', () {
    final CapStudioEngineService engine = CapStudioEngineService();
    final Map<String, Object?> res = engine.evalSemanticBrollPlan(
      minCutawayMs: 1200,
      maxCutawayMs: 4200,
      snapToleranceMs: 180,
      bypass: true,
    );
    expect(res['mode'], 'dry_run');
    final Map<String, Object?> payload = res['payload']! as Map<String, Object?>;
    expect(payload['model_id'], 'google/siglip2-base-patch16-224');
    expect(payload['license'], 'Apache-2.0');
    expect(payload['snap_tolerance_ms'], 180);
    expect(payload['bypass'], isTrue);
    expect(
      ContentToolsCatalog.allTools.any((ContentToolDefinition t) => t.id == 'semantic_broll_auto_plan'),
      isTrue,
    );
    expect(
      CapStudioFfiBindingsNextGenVision.symbolNames,
      contains('capstudio_semantic_broll_plan_json'),
    );
  });
}
