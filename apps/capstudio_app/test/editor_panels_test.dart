// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/editor_panels/editor_panels_controller.dart';
import 'package:capstudio_app/features/editor_panels/editor_panels_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('EditorPanelsController — B-Roll CRUD & Overlap/Bounds Guard', () {
    test('supports add, move, remove, and stock auto-placement', () {
      final EditorPanelsController ctrl = EditorPanelsController(
        initialClips: const <BRollClip>[],
      );
      addTearDown(ctrl.dispose);

      final BRollClip? first = ctrl.addBRollClip(
        title: 'Opening Aerial',
        trackIndex: 0,
        startMs: 0,
        durationMs: 2000,
      );
      expect(first, isNotNull);
      expect(ctrl.bRollClips.length, equals(1));
      expect(ctrl.lastValidationError, isNull);

      // Adjacent non-overlapping clip on same track is allowed.
      final BRollClip? second = ctrl.addBRollClip(
        title: 'Product Close-Up',
        trackIndex: 0,
        startMs: 2000,
        durationMs: 1500,
      );
      expect(second, isNotNull);
      expect(ctrl.bRollClips.length, equals(2));

      // Move second clip to Track 1 at 500ms.
      expect(
        ctrl.moveBRollClip(second!.id, newTrackIndex: 1, newStartMs: 500),
        isTrue,
      );
      final BRollClip moved = ctrl.bRollClips.firstWhere(
        (BRollClip c) => c.id == second.id,
      );
      expect(moved.trackIndex, equals(1));
      expect(moved.startMs, equals(500));

      // Place stock asset automatically after existing clip on Track 0.
      final BRollClip? placed = ctrl.placeStockAsset(
        kOfflineStockCatalog.first,
        trackIndex: 0,
      );
      expect(placed, isNotNull);
      expect(placed!.startMs, equals(2000));
      expect(placed.stockAssetId, equals(kOfflineStockCatalog.first.id));

      // Remove clip.
      expect(ctrl.removeBRollClip(first!.id), isTrue);
      expect(ctrl.bRollClips.length, equals(2));
    });

    test('rejects invalid bounds, overlaps, and missing clip IDs', () {
      final EditorPanelsController ctrl = EditorPanelsController(
        initialClips: const <BRollClip>[
          BRollClip(
            id: 'c1',
            title: 'Base Clip',
            trackIndex: 0,
            startMs: 1000,
            durationMs: 3000,
          ),
        ],
      );
      addTearDown(ctrl.dispose);

      // Empty title rejected.
      expect(
        ctrl.addBRollClip(
          title: '   ',
          trackIndex: 0,
          startMs: 5000,
          durationMs: 1000,
        ),
        isNull,
      );
      expect(ctrl.lastValidationError, isNotNull);

      // Out-of-range track rejected.
      expect(
        ctrl.addBRollClip(
          title: 'Bad Track Low',
          trackIndex: -1,
          startMs: 0,
          durationMs: 1000,
        ),
        isNull,
      );
      expect(
        ctrl.addBRollClip(
          title: 'Bad Track High',
          trackIndex: EditorPanelsController.maxTracks,
          startMs: 0,
          durationMs: 1000,
        ),
        isNull,
      );

      // Negative start, too-short duration, and timeline overflow rejected.
      expect(
        ctrl.addBRollClip(
          title: 'Neg Start',
          trackIndex: 1,
          startMs: -100,
          durationMs: 1000,
        ),
        isNull,
      );
      expect(
        ctrl.addBRollClip(
          title: 'Too Short',
          trackIndex: 1,
          startMs: 0,
          durationMs: 50,
        ),
        isNull,
      );
      expect(
        ctrl.addBRollClip(
          title: 'Exceeds Timeline',
          trackIndex: 1,
          startMs: EditorPanelsController.maxTimelineMs - 500,
          durationMs: 1000,
        ),
        isNull,
      );

      // Overlap on Track 0 rejected.
      expect(
        ctrl.addBRollClip(
          title: 'Overlap Clip',
          trackIndex: 0,
          startMs: 2500,
          durationMs: 1000,
        ),
        isNull,
      );

      // Add on Track 1, then reject move into overlapping slot on Track 0.
      final BRollClip? t1 = ctrl.addBRollClip(
        title: 'Track 1 Clip',
        trackIndex: 1,
        startMs: 0,
        durationMs: 1500,
      );
      expect(t1, isNotNull);
      expect(
        ctrl.moveBRollClip(t1!.id, newTrackIndex: 0, newStartMs: 2000),
        isFalse,
      );
      expect(
        ctrl.moveBRollClip('unknown_id', newTrackIndex: 0, newStartMs: 0),
        isFalse,
      );
      expect(ctrl.removeBRollClip('unknown_id'), isFalse);
    });
  });

  group('EditorPanelsController — Stock, Transitions, Zooms, Hook, WGSL', () {
    test('filters offline/stock catalog by query, category, and kind', () {
      final EditorPanelsController ctrl = EditorPanelsController();
      addTearDown(ctrl.dispose);

      expect(ctrl.filteredStockAssets.length, equals(kOfflineStockCatalog.length));

      ctrl.setStockSearchQuery('wgsl');
      expect(ctrl.filteredStockAssets.length, equals(1));
      expect(ctrl.filteredStockAssets.first.id, equals('stk_circuit_glow'));

      ctrl.setStockSearchQuery('');
      ctrl.setStockCategory('Nature');
      expect(ctrl.filteredStockAssets.length, equals(2));

      ctrl.setStockCategory('All');
      ctrl.setStockKind(StockMediaKind.image);
      expect(ctrl.filteredStockAssets.length, equals(1));

      // Negative: unmatched query yields empty list.
      ctrl.setStockKind(null);
      ctrl.setStockSearchQuery('nonexistent_asset_xyz');
      expect(ctrl.filteredStockAssets, isEmpty);
    });

    test('validates 17 transitions, 8 camera zooms, and duration clamping', () {
      final EditorPanelsController ctrl = EditorPanelsController();
      addTearDown(ctrl.dispose);

      expect(kTransitionPresets.length, equals(17));
      expect(
        kTransitionPresets.map((TransitionPreset p) => p.id).toSet().length,
        equals(17),
      );
      expect(kCameraZoomPresets.length, equals(8));
      expect(
        kCameraZoomPresets.map((CameraZoomPreset p) => p.id).toSet().length,
        equals(8),
      );

      expect(ctrl.selectTransition('film_burn'), isTrue);
      expect(ctrl.selectedTransition.id, equals('film_burn'));
      expect(ctrl.transitionDurationMs, equals(500));

      ctrl.setTransitionDurationMs(99999);
      expect(
        ctrl.transitionDurationMs,
        equals(EditorPanelsController.maxTransitionDurationMs),
      );
      ctrl.setTransitionDurationMs(-50);
      expect(ctrl.transitionDurationMs, equals(0));

      // Selecting 'none' pins duration to 0.
      expect(ctrl.selectTransition('none'), isTrue);
      ctrl.setTransitionDurationMs(400);
      expect(ctrl.transitionDurationMs, equals(0));

      // Negative: unknown transition & zoom IDs rejected.
      expect(ctrl.selectTransition('invalid_transition'), isFalse);
      expect(ctrl.selectZoom('invalid_zoom'), isFalse);

      expect(ctrl.selectZoom('whip_zoom_in'), isTrue);
      expect(ctrl.selectedZoom.scale, equals(1.65));
    });

    test('validates Hook Title and clamps WGSL color/effects with reset', () {
      final EditorPanelsController ctrl = EditorPanelsController();
      addTearDown(ctrl.dispose);

      // Hook Title positive & negative validation.
      expect(ctrl.setHookText('   '), isFalse);
      expect(ctrl.setHookText('Watch Till The End'), isTrue);
      expect(ctrl.hookTitle.text, equals('Watch Till The End'));

      ctrl.setHookBadge('VIRAL');
      ctrl.setHookDurationMs(50);
      expect(
        ctrl.hookTitle.durationMs,
        equals(EditorPanelsController.minHookDurationMs),
      );
      ctrl.setHookDurationMs(999999);
      expect(
        ctrl.hookTitle.durationMs,
        equals(EditorPanelsController.maxHookDurationMs),
      );
      ctrl.setHookSafeZone(HookSafeZone.lowerThird);
      expect(ctrl.hookTitle.safeZone, equals(HookSafeZone.lowerThird));

      ctrl.resetHookTitle();
      expect(ctrl.hookTitle.safeZone, equals(HookSafeZone.topSafe));

      // WGSL clamping & NaN guard.
      ctrl.setExposure(10.0);
      expect(ctrl.wgslEffects.exposure, equals(2.0));
      ctrl.setExposure(-9.0);
      expect(ctrl.wgslEffects.exposure, equals(-2.0));
      ctrl.setExposure(double.nan);
      expect(ctrl.wgslEffects.exposure, equals(-2.0));

      ctrl.setContrast(5.0);
      expect(ctrl.wgslEffects.contrast, equals(2.0));
      ctrl.setSaturation(-1.0);
      expect(ctrl.wgslEffects.saturation, equals(0.0));
      ctrl.setVignette(3.5);
      expect(ctrl.wgslEffects.vignette, equals(1.0));
      ctrl.setGrain(-0.5);
      expect(ctrl.wgslEffects.grain, equals(0.0));

      expect(ctrl.setLutPreset('Kodak 2383'), isTrue);
      expect(ctrl.setLutPreset('Unknown LUT'), isFalse);
      expect(ctrl.wgslEffects.isDefault, isFalse);

      ctrl.resetWgslEffects();
      expect(ctrl.wgslEffects.isDefault, isTrue);
    });
  });

  for (final Size size in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'EditorPanelsScreen renders all 4 tabs with zero RenderFlex overflow at '
      '${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        final EditorPanelsController ctrl = EditorPanelsController();
        addTearDown(ctrl.dispose);

        await tester.pumpWidget(
          MaterialApp(home: EditorPanelsScreen(controller: ctrl)),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);

        for (final EditorPanelTab tab in EditorPanelTab.values) {
          ctrl.selectTab(tab);
          await tester.pumpAndSettle();
          expect(tester.takeException(), isNull);
        }
      },
    );
  }

  testWidgets(
    'EditorPanelsScreen interactive flow across Stock, Transitions, Hook, WGSL',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final EditorPanelsController ctrl = EditorPanelsController();
      addTearDown(ctrl.dispose);

      await tester.pumpWidget(
        MaterialApp(home: EditorPanelsScreen(controller: ctrl)),
      );
      await tester.pumpAndSettle();

      // Search Stock Media and add a clip.
      final int initialClips = ctrl.bRollClips.length;
      await tester.enterText(
        find.byKey(const Key('stock_search_field')),
        'Code Terminal',
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('stock_add_stk_code_macro')));
      await tester.pumpAndSettle();
      expect(ctrl.bRollClips.length, equals(initialClips + 1));

      // Switch to Transitions & Zoom tab and select presets.
      await tester.tap(find.byKey(const Key('editor_panel_tab_transitionsZoom')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('transition_preset_glitch_rgb')));
      await tester.tap(find.byKey(const Key('zoom_preset_crash_zoom')));
      await tester.pumpAndSettle();
      expect(ctrl.selectedTransitionId, equals('glitch_rgb'));
      expect(ctrl.selectedZoomId, equals('crash_zoom'));

      // Switch to Hook Title tab and change safe zone.
      await tester.tap(find.byKey(const Key('editor_panel_tab_hookTitle')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('hook_zone_centerSafe')));
      await tester.pumpAndSettle();
      expect(ctrl.hookTitle.safeZone, equals(HookSafeZone.centerSafe));

      // Switch to WGSL Effects tab, select LUT, and reset.
      await tester.tap(find.byKey(const Key('editor_panel_tab_wgslEffects')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('wgsl_lut_Cyber Neon')));
      await tester.pumpAndSettle();
      expect(ctrl.wgslEffects.lutPreset, equals('Cyber Neon'));

      await tester.tap(find.byKey(const Key('wgsl_reset_button')));
      await tester.pumpAndSettle();
      expect(ctrl.wgslEffects.isDefault, isTrue);
      expect(tester.takeException(), isNull);
    },
  );
}
