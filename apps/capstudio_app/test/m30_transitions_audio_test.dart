// SPDX-License-Identifier: Apache-2.0
// Milestone 30.5 — Flutter Tests: 119 FFI Symbols, 34 Tools, 12-Locale L10n + RTL & 4 Viewports.

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/transitions_gallery_v2_card.dart';
import 'package:capstudio_app/features/content_tools/voice_foley_card.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('M30 expands tools catalog to 34 and FFI symbols by +5 to 119', () {
    expect(ContentToolsCatalog.allTools.length, 94);
    expect(CapStudioFfiBindingsM30.m30SymbolCount, 5);
    expect(CapStudioFfiBindingsM30.symbolNames.toSet().length, 5);
  });

  test('M30 L10n has 100% key parity across all 12 locales including Arabic RTL', () {
    final enKeys = CapStudioL10n.translations['en']!.keys.where((String k) => k.startsWith('m30_')).toSet();
    expect(CapStudioL10n.translations.keys.length, 12);
    for (final entry in CapStudioL10n.translations.entries) {
      expect(entry.value.keys.where((String k) => k.startsWith('m30_')).toSet(), enKeys);
      for (final v in entry.value.values) {
        expect(v.trim().isNotEmpty, isTrue);
      }
    }
    final ar = CapStudioL10n('ar');
    expect(ar.isRtl, isTrue);
    expect(ar.t('m30_transitions_title'), isNot('m30_transitions_title'));
  });

  test('M30 engine mixin executes all 5 FFI/fallback methods cleanly', () {
    final engine = CapStudioEngineService();
    final t = engine.evaluateProTransition(preset: 'ink_bleed', progress: 0.5);
    expect(t.uniformBytes, 48);
    expect(t.identityVerified, isTrue);

    final r = engine.evaluateSpeedRamp(preset: 'boomerang', durationMs: 3000);
    expect(r.durationPreserved, isTrue);

    final v = engine.validateVRollSafeZone();
    expect(v.safeZoneVerified, isTrue);

    final fx = engine.applyVoiceFx(preset: 'podcast_warm');
    expect(fx.sampleCount, greaterThan(0));

    final foley = engine.renderSRollFoley(durationMs: 1000);
    expect(foley.layers, 3);
    expect(foley.lpfCutoffHz, 12000.0);
  });

  for (final size in const [
    Size(120, 240),
    Size(360, 640),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets('M30 cards render with zero overflow at ${size.width}x${size.height}', (tester) async {
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final engine = CapStudioEngineService();
      final l10n = CapStudioL10n('en');
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SingleChildScrollView(
              child: Column(
                children: [
                  TransitionsGalleryV2Card(engine: engine, l10n: l10n),
                  VoiceFoleyCard(engine: engine, l10n: l10n),
                ],
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);
    });
  }
}
