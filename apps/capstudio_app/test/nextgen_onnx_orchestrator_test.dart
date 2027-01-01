// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('C-ABI #174 capstudio_nextgen_onnx_plan_json is registered and dry-run safe', () {
    expect(CapStudioFfiBindingsNextGenVision.totalSymbolCount, equals(175));
    expect(CapStudioFfiBindingsNextGenVision.nextGenVisionSymbolCount, equals(8));
    expect(
      CapStudioFfiBindingsNextGenVision.symbolNames,
      contains('capstudio_nextgen_onnx_plan_json'),
    );

    final CapStudioEngineService svc = CapStudioEngineService();
    final Map<String, Object?> dryRun = svc.evalNextGenOnnxPlan(ramCeilingMib: 128, bypass: true);
    expect(dryRun['ok'], isFalse);
    expect(dryRun['mode'], equals('dry_run'));
    final Map<String, Object?> payload = dryRun['payload']! as Map<String, Object?>;
    expect(payload['ram_ceiling_mib'], equals(128));
    expect(payload['bypass'], isTrue);
  });

  test('ContentToolsCatalog exposes 90 unique tools including nextgen_onnx_pipeline_planner with 12-locale parity', () {
    expect(ContentToolsCatalog.allTools.length, equals(91));
    final Set<String> ids = ContentToolsCatalog.allTools.map((ContentToolDefinition t) => t.id).toSet();
    expect(ids.length, equals(91));
    expect(ids, contains('nextgen_onnx_pipeline_planner'));

    for (final String locale in CapStudioL10n.supportedLocales) {
      final CapStudioL10n l10n = CapStudioL10n(locale);
      expect(l10n.t('tools_subtitle'), contains('91'));
      expect(l10n.t('search_hint'), contains('91'));
    }
  });
}
