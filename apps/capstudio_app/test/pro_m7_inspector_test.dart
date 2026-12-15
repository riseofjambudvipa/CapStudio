// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Milestone 7 Pro NLE & AI Inspector Widget Test Suite
// Module:      apps/capstudio_app/test/pro_m7_inspector_test.dart
// Purpose:     Verifies all 4 Liquid Glass M7 inspector tabs (Curves, LUT & FX,
//              Audio, Reframe), interactive controls, ProStudioWorkspace rail
//              integration, and 4-viewport zero-overflow matrix.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:capstudio_app/features/studio/pro_m7_inspector.dart';
import 'package:capstudio_app/features/studio/pro_studio_shell.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('ProM7Inspector 4 Tabs & Interactive Controls', () {
    testWidgets('exercises Curves, LUT & FX, Audio, and Reframe tabs end-to-end',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        const MaterialApp(
          home: Scaffold(
            body: SizedBox(width: 360, height: 640, child: ProM7Inspector()),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // 1. Curves tab: CustomPainter live graph + Bézier/Spring presets + tension slider.
      expect(find.byKey(const ValueKey<String>('m7_curve_graph_paint')), findsOneWidget);
      expect(find.text('Cubic Bézier'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('m7_curve_preset_spring_snap')));
      await tester.pumpAndSettle();
      expect(find.text('Analytical Spring'), findsOneWidget);
      await tester.drag(find.byKey(const ValueKey<String>('m7_curve_tension_slider')), const Offset(40, 0));
      await tester.pumpAndSettle();

      // 2. LUT & FX tab: .cube LUT presets + intensity slider + 4 WGSL transition cards.
      await tester.tap(find.text('LUT & FX'));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m7_lut_preset_cinema_warm')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('m7_lut_preset_noir_matte')));
      await tester.pumpAndSettle();
      expect(find.text('17³ · 39 KiB'), findsOneWidget);
      await tester.drag(find.byKey(const ValueKey<String>('m7_lut_intensity_slider')), const Offset(-40, 0));
      await tester.pumpAndSettle();
      for (final String tx in <String>['crossfade', 'directional_wipe', 'zoom_blur', 'whip_pan']) {
        final Finder card = find.byKey(ValueKey<String>('m7_tx_$tx'));
        expect(card, findsOneWidget);
        await tester.ensureVisible(card);
        await tester.tap(card);
        await tester.pumpAndSettle();
      }

      // 3. Audio tab: -14/-16/-23 LUFS target pills, -1.0 dBTP ceiling badge, ducking slider.
      await tester.tap(find.text('Audio'));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m7_brickwall_ceiling_badge')), findsOneWidget);
      expect(find.text('-1.0 dBTP Brickwall'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('m7_lufs_16')));
      await tester.pumpAndSettle();
      expect(find.textContaining('-16.0 LUFS'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('m7_lufs_23')));
      await tester.pumpAndSettle();
      expect(find.textContaining('-23.0 LUFS'), findsOneWidget);
      await tester.drag(find.byKey(const ValueKey<String>('m7_ducking_depth_slider')), const Offset(-30, 0));
      await tester.pumpAndSettle();

      // 4. Reframe tab: 9:16 toggle, 1-Euro smoothness slider, shot-boundary snap, crop indicator.
      await tester.tap(find.text('Reframe'));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('m7_reframe_crop_indicator')), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey<String>('m7_reframe_snap_switch')));
      await tester.pumpAndSettle();
      await tester.drag(find.byKey(const ValueKey<String>('m7_reframe_smoothness_slider')), const Offset(30, 0));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey<String>('m7_reframe_enable_switch')));
      await tester.pumpAndSettle();
    });

    testWidgets('ProStudioWorkspace exposes ProM7Inspector via Studio icon rail',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      ProInspectorTab active = ProInspectorTab.styles;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProStudioWorkspace(
              initialTab: active,
              onTabChanged: (ProInspectorTab t) => active = t,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Pro FX'));
      await tester.pumpAndSettle();
      expect(active, equals(ProInspectorTab.proNle));
      expect(find.byType(ProM7Inspector), findsOneWidget);
    });
  });

  group('4-Viewport Zero-Overflow Matrix (120x240 to 3840x2160)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size vp in viewports) {
      testWidgets(
        'ProM7Inspector (all 4 tabs) & ProStudioWorkspace have zero overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = (FlutterErrorDetails d) => errors.add(d);
          addTearDown(() => FlutterError.onError = prev);

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          for (final ProM7Tab tab in ProM7Tab.values) {
            await tester.pumpWidget(
              MaterialApp(
                home: Scaffold(body: ProM7Inspector(initialTab: tab)),
              ),
            );
            await tester.pumpAndSettle();
          }

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: ProStudioWorkspace(
                  initialTab: ProInspectorTab.proNle,
                  onTabChanged: (_) {},
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();

          FlutterError.onError = prev;
          expect(errors, isEmpty, reason: 'Zero overflow/layout errors expected at $vp: ${errors.map((e) => e.exceptionAsString()).join('; ')}');
        },
      );
    }
  });
}
