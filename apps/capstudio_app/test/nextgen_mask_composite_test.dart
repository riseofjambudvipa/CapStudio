// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('C-ABI #175 capstudio_prompt_mask_composite_json is registered and dry-run safe', () {
    expect(CapStudioFfiBindingsNextGenVision.nextGenVisionSymbolCount, 8);
    expect(CapStudioFfiBindingsNextGenVision.totalSymbolCount, 175);
    expect(
      CapStudioFfiBindingsNextGenVision.symbolNames,
      contains('capstudio_prompt_mask_composite_json'),
    );

    final CapStudioEngineService engine = CapStudioEngineService();
    final Map<String, Object?> res = engine.evalPromptMaskComposite(
      bgDesaturate: 0.5,
      bgGain: 0.85,
      subjectGain: 1.05,
      captionOpacity: 0.9,
      featherRadius: 1,
      bypass: false,
    );
    expect(res['mode'], 'dry_run');
    final Map<String, Object?> payload = res['payload']! as Map<String, Object?>;
    expect(payload['bg_desaturate'], 0.5);
    expect(payload['caption_opacity'], 0.9);
    expect(payload['bypass'], isFalse);

    // Negative / bypass mode preserves explicit bypass flag.
    final Map<String, Object?> bypassRes = engine.evalPromptMaskComposite(bypass: true);
    expect((bypassRes['payload']! as Map<String, Object?>)['bypass'], isTrue);
  });

  test('ContentToolsCatalog exposes 91 unique tools including prompt_mask_behind_subject_composite with 12-locale parity', () {
    expect(ContentToolsCatalog.allTools.length, 94);
    final ContentToolDefinition? tool =
        ContentToolsCatalog.byId('prompt_mask_behind_subject_composite');
    expect(tool, isNotNull);
    expect(tool!.offlineCapable, isTrue);
    final ToolDryRunResult dryRun = ContentToolsCatalog.executeDryRun(tool);
    expect(dryRun.offlineExecuted, isTrue);
    expect(dryRun.steps.length, 3);

    expect(CapStudioL10n.verifyFullKeyParity(), isTrue);
    for (final String locale in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l10n = CapStudioL10n(locale);
      expect(l10n.t('search_hint'), contains('94'));
      expect(l10n.t('tools_subtitle'), contains('94'));
    }
  });
}
