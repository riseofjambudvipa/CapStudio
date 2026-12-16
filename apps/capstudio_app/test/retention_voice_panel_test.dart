// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Viral Retention Coach & Broadcast Voice Enhance Test Suite
// Module:      apps/capstudio_app/test/retention_voice_panel_test.dart
// Purpose:     Verifies RetentionVoiceController unit invariants (presets,
//              clamping, deterministic score boosts, duplicate-apply guard),
//              widget tab/action interactions, and 4-viewport zero-overflow QA.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <220 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:capstudio_app/features/studio/retention_voice_panel.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('RetentionVoiceController Unit Tests', () {
    test('switches voice presets and computes deterministic SNR gain', () {
      final RetentionVoiceController ctrl = RetentionVoiceController();
      expect(ctrl.voicePreset, equals(VoicePreset.podcastWarm));
      final double warmSnr = ctrl.estimatedSnrGainDb;
      expect(warmSnr, greaterThan(0.0));

      ctrl.selectPreset(VoicePreset.shortsCrisp);
      expect(ctrl.voicePreset, equals(VoicePreset.shortsCrisp));
      expect(ctrl.noiseReduction, closeTo(0.72, 1e-6));
      expect(ctrl.presenceBoostDb, closeTo(6.0, 1e-6));
      expect(ctrl.rumbleHighpassEnabled, isTrue);
      expect(ctrl.estimatedSnrGainDb, greaterThan(warmSnr));

      ctrl.selectPreset(VoicePreset.noiseGateClean);
      expect(ctrl.voicePreset, equals(VoicePreset.noiseGateClean));
      expect(ctrl.noiseReduction, closeTo(0.90, 1e-6));
      expect(ctrl.presenceBoostDb, closeTo(1.0, 1e-6));
    });

    test('clamps negative and oversized noise reduction & presence values', () {
      final RetentionVoiceController ctrl = RetentionVoiceController();

      ctrl.setNoiseReduction(-0.5);
      expect(ctrl.noiseReduction, equals(0.0));
      expect(ctrl.voicePreset, equals(VoicePreset.custom));

      ctrl.setNoiseReduction(4.2);
      expect(ctrl.noiseReduction, equals(1.0));

      ctrl.setPresenceBoostDb(-25.0);
      expect(ctrl.presenceBoostDb, equals(-6.0));

      ctrl.setPresenceBoostDb(99.0);
      expect(ctrl.presenceBoostDb, equals(12.0));

      ctrl.setRumbleHighpassEnabled(false);
      expect(ctrl.rumbleHighpassEnabled, isFalse);
      expect(ctrl.estimatedSnrGainDb, inInclusiveRange(0.0, 24.0));
    });

    test('applies suggestion once, improves score, prevents duplicate apply, and resets', () {
      final RetentionVoiceController ctrl = RetentionVoiceController();
      final int initialHook = ctrl.hookScore;
      final int initialOverall = ctrl.overallScore;
      final int initialDeadAir = ctrl.deadAirMs;
      final int initialWpm = ctrl.hookWpm;

      final bool firstApply = ctrl.applySuggestion('trim_dead_air');
      expect(firstApply, isTrue);
      expect(ctrl.hookScore, greaterThan(initialHook));
      expect(ctrl.overallScore, greaterThan(initialOverall));
      expect(ctrl.deadAirMs, lessThan(initialDeadAir));
      expect(ctrl.hookWpm, greaterThan(initialWpm));

      final int boostedHook = ctrl.hookScore;
      final bool duplicateApply = ctrl.applySuggestion('trim_dead_air');
      expect(duplicateApply, isFalse);
      expect(ctrl.hookScore, equals(boostedHook));
      expect(ctrl.applySuggestion('non_existent_id'), isFalse);

      ctrl.resetSuggestions();
      expect(ctrl.hookScore, equals(initialHook));
      expect(ctrl.overallScore, equals(initialOverall));
      expect(ctrl.deadAirMs, equals(initialDeadAir));
      expect(ctrl.appliedCount, equals(0));
    });
  });

  group('RetentionVoicePanel Widget Interactions', () {
    testWidgets('switches tabs, applies suggestion, and selects Shorts Crisp preset',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final RetentionVoiceController ctrl = RetentionVoiceController();
      final int startHook = ctrl.hookScore;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SizedBox(
              width: 360,
              height: 640,
              child: RetentionVoicePanel(controller: ctrl),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Tab 1: Retention Coach — verify badge and tap Apply on first suggestion.
      expect(find.byKey(const ValueKey<String>('rv_hook_score_badge')), findsOneWidget);
      final Finder applyBtn = find.byKey(const ValueKey<String>('rv_apply_trim_dead_air'));
      await tester.ensureVisible(applyBtn);
      await tester.tap(applyBtn);
      await tester.pumpAndSettle();
      expect(ctrl.hookScore, greaterThan(startHook));
      expect(find.text('Applied'), findsOneWidget);

      // Tab 2: Switch to Voice Enhance & select Shorts Crisp preset.
      await tester.tap(find.text('Voice Enhance'));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey<String>('rv_snr_readout_card')), findsOneWidget);

      final Finder shortsChip = find.byKey(const ValueKey<String>('rv_preset_shortsCrisp'));
      await tester.ensureVisible(shortsChip);
      await tester.tap(shortsChip);
      await tester.pumpAndSettle();

      expect(ctrl.voicePreset, equals(VoicePreset.shortsCrisp));
      expect(find.textContaining('Shorts Crisp'), findsWidgets);
      expect(find.textContaining('+${ctrl.estimatedSnrGainDb.toStringAsFixed(1)} dB'), findsWidgets);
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
        'RetentionVoicePanel (both tabs) has zero RenderFlex overflow at ${vp.width.toInt()}x${vp.height.toInt()}',
        (WidgetTester tester) async {
          final List<FlutterErrorDetails> errors = <FlutterErrorDetails>[];
          final FlutterExceptionHandler? prev = FlutterError.onError;
          FlutterError.onError = (FlutterErrorDetails d) => errors.add(d);
          addTearDown(() => FlutterError.onError = prev);

          tester.view.physicalSize = vp;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.resetPhysicalSize);
          addTearDown(tester.view.resetDevicePixelRatio);

          for (final RetentionVoiceTab tab in RetentionVoiceTab.values) {
            await tester.pumpWidget(
              MaterialApp(
                home: Scaffold(body: RetentionVoicePanel(initialTab: tab)),
              ),
            );
            await tester.pumpAndSettle();
          }

          FlutterError.onError = prev;
          expect(
            errors,
            isEmpty,
            reason: 'Zero overflow/layout errors expected at $vp: '
                '${errors.map((FlutterErrorDetails e) => e.exceptionAsString()).join('; ')}',
          );
        },
      );
    }
  });
}
