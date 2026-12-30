// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_glass_theme.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_3d_lipsync_studio_card.dart';
import 'package:capstudio_app/features/exporter/export_studio_cards.dart';
import 'package:capstudio_app/features/exporter/export_studio_controller.dart';
import 'package:capstudio_app/features/studio/stage_compare_wipe.dart';
import 'package:capstudio_app/features/studio/studio_shortcuts.dart';
import 'package:capstudio_app/features/studio/studio_top_bar.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets(
    'NextGen3dLipSyncStudioCard mounts Bitonic Depth Sort section and runs FFI dry-run',
    (WidgetTester tester) async {
      final CapStudioEngineService engine = CapStudioEngineService();
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: NextGen3dLipSyncStudioCard(
                engine: engine,
                palette: StudioPalettes.paperLight,
                l10n: CapStudioL10n('en'),
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byKey(const ValueKey<String>('nextgen_splat_sort_section')), findsOneWidget);
      await tester.ensureVisible(find.byKey(const ValueKey<String>('splat_sort_count_256')));
      await tester.tap(find.byKey(const ValueKey<String>('splat_sort_count_256')));
      await tester.pump();

      await tester.ensureVisible(find.byKey(const ValueKey<String>('run_splat_sort_btn')));
      await tester.tap(find.byKey(const ValueKey<String>('run_splat_sort_btn')));
      await tester.pump();

      expect(find.textContaining('Bitonic Depth Sort [256 splats'), findsOneWidget);
      expect(find.textContaining('dry-run (Apache-2.0)'), findsOneWidget);
    },
  );

  for (final Size vp in const <Size>[Size(120, 240), Size(360, 640), Size(1920, 1080)]) {
    testWidgets(
      'NextGen3dLipSyncStudioCard with Bitonic Sort has zero overflow at ${vp.width.toInt()}x${vp.height.toInt()} in RTL',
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
          MaterialApp(
            home: Directionality(
              textDirection: TextDirection.rtl,
              child: Scaffold(
                body: SingleChildScrollView(
                  child: NextGen3dLipSyncStudioCard(
                    engine: CapStudioEngineService(),
                    palette: StudioPalettes.paperLight,
                    l10n: CapStudioL10n('ar'),
                  ),
                ),
              ),
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(errors, isEmpty);
      },
    );
  }

  testWidgets(
    'StudioShortcutHost fires 0 (Zoom Fit), N (Snap), [ / ] (In/Out) and blocks editing only when overlay is open',
    (WidgetTester tester) async {
      int zoomFits = 0;
      int snaps = 0;
      int ins = 0;
      int outs = 0;
      int plays = 0;
      bool overlayOpen = false;
      final FocusNode focusNode = FocusNode();
      addTearDown(focusNode.dispose);

      Widget buildHost() => MaterialApp(
            home: StudioShortcutHost(
              focusNode: focusNode,
              isShortcutsOverlayOpen: overlayOpen,
              onTogglePlayPause: () => plays++,
              onShuttleReverse: () {},
              onShuttlePause: () {},
              onShuttleForward: () {},
              onStepBackward: () {},
              onStepForward: () {},
              onUndo: () {},
              onRedo: () {},
              onToggleShortcutsOverlay: () {},
              onDismissShortcutsOverlay: () {},
              onZoomTimelineToFit: () => zoomFits++,
              onToggleSnap: () => snaps++,
              onSetInPoint: () => ins++,
              onSetOutPoint: () => outs++,
              child: const Scaffold(body: Center(child: Text('Stage'))),
            ),
          );

      await tester.pumpWidget(buildHost());
      focusNode.requestFocus();
      await tester.pump();

      await tester.sendKeyEvent(LogicalKeyboardKey.digit0);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyN);
      await tester.sendKeyEvent(LogicalKeyboardKey.bracketLeft);
      await tester.sendKeyEvent(LogicalKeyboardKey.bracketRight);
      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.pump();

      expect(zoomFits, 1);
      expect(snaps, 1);
      expect(ins, 1);
      expect(outs, 1);
      expect(plays, 1);

      // Negative check: when shortcuts overlay is open, playback/edit shortcuts must be blocked.
      overlayOpen = true;
      await tester.pumpWidget(buildHost());
      await tester.pump();

      await tester.sendKeyEvent(LogicalKeyboardKey.digit0);
      await tester.sendKeyEvent(LogicalKeyboardKey.keyN);
      await tester.sendKeyEvent(LogicalKeyboardKey.space);
      await tester.pump();

      expect(zoomFits, 1);
      expect(snaps, 1);
      expect(plays, 1);
    },
  );

  testWidgets(
    'StageColorCompareWipe mirrors split directionally in RTL and StudioTopBar exposes mode tooltips',
    (WidgetTester tester) async {
      double split = 0.5;
      await tester.pumpWidget(
        MaterialApp(
          home: Directionality(
            textDirection: TextDirection.rtl,
            child: Scaffold(
              body: SizedBox(
                width: 400,
                height: 240,
                child: StageColorCompareWipe(
                  colorFilter: const ColorFilter.mode(Color(0x33FF9900), BlendMode.srcATop),
                  compareEnabled: true,
                  splitFraction: split,
                  onSplitChanged: (double v) => split = v,
                  child: const ColoredBox(color: Color(0xFF111827)),
                ),
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.drag(
        find.byKey(const ValueKey<String>('stage_compare_wipe_handle')),
        const Offset(-80, 0),
      );
      await tester.pump();
      expect(split, greaterThan(0.5));

      tester.view.physicalSize = const Size(320, 640);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData.light().copyWith(
            extensions: <ThemeExtension<dynamic>>[StudioGlassTheme.fromPalette(StudioPalettes.paperLight)],
          ),
          home: Scaffold(
            body: StudioTopBar(
              inEditor: true,
              projectTitle: 'Demo',
              hasUnsavedChanges: false,
              activePaletteId: StudioPalettes.paperLight.id,
              reduceTransparency: false,
              onModeChanged: (_) {},
              onProjectTitleChanged: (_) {},
              onPaletteChanged: (_) {},
              onReduceTransparencyChanged: (_) {},
              onExport: () {},
              onOpenSettings: () {},
              onOpenDiagnostics: () {},
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byTooltip('Home'), findsOneWidget);
      expect(find.byTooltip('Editor'), findsOneWidget);
    },
  );

  testWidgets('AudioMasteringCard sliders expose semanticFormatterCallback', (WidgetTester tester) async {
    final ExportStudioController ctrl = ExportStudioController();
    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: AudioMasteringCard(
              controller: ctrl,
              isMicro: false,
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    final Slider duckSlider = tester.widget<Slider>(find.byKey(const Key('export_ducking_slider')));
    final Slider peakSlider = tester.widget<Slider>(find.byKey(const Key('export_true_peak_slider')));
    expect(duckSlider.semanticFormatterCallback, isNotNull);
    expect(duckSlider.semanticFormatterCallback!(-12.0), contains('dB'));
    expect(peakSlider.semanticFormatterCallback, isNotNull);
    expect(peakSlider.semanticFormatterCallback!(-1.0), contains('dBTP'));
  });
}
