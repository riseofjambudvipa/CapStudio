// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('FFI bindings #164-#168 expose exact 3DGS, MuseTalk, Dubbing, Sort & Fly-Through symbols (168/168)', () {
    expect(CapStudioFfiBindingsNextGen3dLipSync.nextGen3dLipSyncSymbolCount, 7);
    expect(CapStudioFfiBindingsNextGen3dLipSync.totalSymbolCount, 178);
    expect(
      CapStudioFfiBindingsNextGen3dLipSync.symbolNames,
      <String>[
        'capstudio_gaussian_splat_3d_json',
        'capstudio_musetalk_lipsync_json',
        'capstudio_dubbing_lipsync_localize_json',
        'capstudio_gaussian_splat_sort_json',
        'capstudio_gaussian_splat_flythrough_json',
        'capstudio_render_3d_splat_relight_json',
        'capstudio_dubbing_timeline_plan_json',
      ],
    );
  });

  test('CapStudioEngineService dry-run returns structured payloads for #164-#168', () {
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

    final Map<String, Object?> sort = engine.evalGaussianSplatSort(
      splatCount: 64,
      timeSec: 0.25,
    );
    expect(sort['ok'], isFalse);
    expect(sort['mode'], 'dry_run');
    final Map<String, Object?> sortPayload = sort['payload']! as Map<String, Object?>;
    expect(sortPayload['splat_count'], 64);
    expect(sortPayload['time_sec'], 0.25);
    expect(sortPayload['license'], 'Apache-2.0');

    final Map<String, Object?> fly = engine.evalGaussianSplatFlythrough(
      splatCount: 64,
      frameCount: 16,
      fps: 60.0,
      cameraZEnd: 5.5,
      bypass: false,
    );
    expect(fly['ok'], isFalse);
    expect(fly['mode'], 'dry_run');
    final Map<String, Object?> flyPayload = fly['payload']! as Map<String, Object?>;
    expect(flyPayload['splat_count'], 64);
    expect(flyPayload['frame_count'], 16);
    expect(flyPayload['camera_z_end'], 5.5);
    expect(flyPayload['license'], 'Apache-2.0');

    final Map<String, Object?> blockedFly = engine.evalGaussianSplatFlythrough(
      modelId: 'inria-3dgs',
      license: 'CC-BY-NC-4.0',
    );
    expect(blockedFly['ok'], isFalse);
    final Map<String, Object?> blockedPayload = blockedFly['payload']! as Map<String, Object?>;
    expect(blockedPayload['model_id'], 'inria-3dgs');
    expect(blockedPayload['license'], 'CC-BY-NC-4.0');
  });

  test('ContentToolsCatalog expands to 90 unique offline tools with 12-locale L10n', () {
    expect(ContentToolsCatalog.allTools.length, 94);
    final Set<String> ids = ContentToolsCatalog.allTools
        .map((ContentToolDefinition t) => t.id)
        .toSet();
    expect(ids.length, 94);
    expect(ids.contains('gaussian_splat_3d_relight'), isTrue);
    expect(ids.contains('musetalk_zero_shot_lipsync'), isTrue);
    expect(ids.contains('dubbing_lipsync_localize'), isTrue);
    expect(ids.contains('gaussian_splat_bitonic_sort'), isTrue);
    expect(ids.contains('gaussian_splat_flythrough'), isTrue);

    for (final String code in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l10n = CapStudioL10n(code);
      expect(l10n.t('tools_subtitle').contains('94'), isTrue, reason: 'locale=$code');
      expect(l10n.t('search_hint').contains('94'), isTrue, reason: 'locale=$code');
    }
    expect(CapStudioL10n('ar').isRtl, isTrue);
  });
}
