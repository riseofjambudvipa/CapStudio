// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('FFI bindings #164-#166 expose exact 3DGS, MuseTalk & Dubbing symbols (166/166)', () {
    expect(CapStudioFfiBindingsNextGen3dLipSync.nextGen3dLipSyncSymbolCount, 3);
    expect(CapStudioFfiBindingsNextGen3dLipSync.totalSymbolCount, 166);
    expect(
      CapStudioFfiBindingsNextGen3dLipSync.symbolNames,
      <String>[
        'capstudio_gaussian_splat_3d_json',
        'capstudio_musetalk_lipsync_json',
        'capstudio_dubbing_lipsync_localize_json',
      ],
    );
  });

  test('CapStudioEngineService dry-run returns structured payloads for #164-#165', () {
    final CapStudioEngineService engine = CapStudioEngineService();

    final Map<String, Object?> splat = engine.evalGaussianSplat3d(
      splatCount: 6,
      timeSec: 0.5,
      keyLightIntensity: 0.9,
    );
    expect(splat['ok'], isFalse);
    expect(splat['mode'], 'dry_run');
    final Map<String, Object?> splatPayload = splat['payload']! as Map<String, Object?>;
    expect(splatPayload['splat_count'], 6);
    expect(splatPayload['license'], 'Apache-2.0');

    final Map<String, Object?> lipsync = engine.evalMuseTalkLipSync(
      blendStrength: 0.8,
      audioAmplitude: 0.5,
    );
    expect(lipsync['ok'], isFalse);
    expect(lipsync['mode'], 'dry_run');
    final Map<String, Object?> lsPayload = lipsync['payload']! as Map<String, Object?>;
    expect(lsPayload['model_id'], 'musetalk-1.5-int8');
    expect(lsPayload['blend_strength'], 0.8);

    final Map<String, Object?> dub = engine.evalDubbingLipSyncLocalize(
      sourceDurationMs: 240.0,
      targetDurationMs: 200.0,
      shotType: 'medium_wide',
    );
    expect(dub['ok'], isFalse);
    expect(dub['mode'], 'dry_run');
    final Map<String, Object?> dubPayload = dub['payload']! as Map<String, Object?>;
    expect(dubPayload['shot_type'], 'medium_wide');
    expect(dubPayload['license'], 'Apache-2.0');
  });

  test('ContentToolsCatalog expands to 82 unique offline tools with 12-locale L10n', () {
    expect(ContentToolsCatalog.allTools.length, 82);
    final Set<String> ids = ContentToolsCatalog.allTools
        .map((ContentToolDefinition t) => t.id)
        .toSet();
    expect(ids.length, 82);
    expect(ids.contains('gaussian_splat_3d_relight'), isTrue);
    expect(ids.contains('musetalk_zero_shot_lipsync'), isTrue);
    expect(ids.contains('dubbing_lipsync_localize'), isTrue);

    for (final String code in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l10n = CapStudioL10n(code);
      expect(l10n.t('tools_subtitle').contains('82'), isTrue, reason: 'locale=$code');
      expect(l10n.t('search_hint').contains('82'), isTrue, reason: 'locale=$code');
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
  });
}
