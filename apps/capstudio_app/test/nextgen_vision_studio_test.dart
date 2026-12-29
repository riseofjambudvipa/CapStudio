// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'package:capstudio_app/core/ffi/capstudio_engine_service.dart';
import 'package:capstudio_app/core/l10n/capstudio_l10n.dart';
import 'package:capstudio_app/core/theme/studio_palettes.dart';
import 'package:capstudio_app/features/content_tools/nextgen_vision_studio_card.dart';
import 'package:capstudio_app/features/content_tools/pro_studio_labs_sheet.dart';

void main() {
  test('Next-Gen Vision FFI bindings declare symbols #159-#161', () {
    expect(CapStudioFfiBindingsNextGenVision.nextGenVisionSymbolCount, 3);
    expect(CapStudioFfiBindingsNextGenVision.totalSymbolCount, 161);
    expect(
      CapStudioFfiBindingsNextGenVision.symbolNames,
      containsAll(<String>[
        'capstudio_cine_focus_json',
        'capstudio_intelli_search_json',
        'capstudio_prompt_to_mask_json',
      ]),
    );
  });

  testWidgets('NextGenVisionStudioCard triggers CineFocus, IntelliSearch, and Prompt-to-Mask',
      (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    final CapStudioL10n l10n = CapStudioL10n('en');

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: NextGenVisionStudioCard(engine: engine, l10n: l10n),
        ),
      ),
    );

    expect(find.byKey(const ValueKey<String>('nextgen_vision_studio_card')), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey<String>('run_cine_focus_btn')));
    await tester.pump();
    expect(find.textContaining('CineFocus'), findsWidgets);

    await tester.tap(find.byKey(const ValueKey<String>('run_intelli_search_btn')));
    await tester.pump();
    expect(find.textContaining('IntelliSearch'), findsWidgets);

    await tester.tap(find.byKey(const ValueKey<String>('run_prompt_mask_btn')));
    await tester.pump();
    expect(find.textContaining('Prompt-to-Mask'), findsWidgets);
  });

  testWidgets('ProStudioLabsSheet mounts Next-Gen Vision tab cleanly', (WidgetTester tester) async {
    final CapStudioEngineService engine = CapStudioEngineService();
    final CapStudioL10n l10n = CapStudioL10n('en');

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: SingleChildScrollView(
            child: ProStudioLabsSheet(
              engine: engine,
              l10n: l10n,
              palette: StudioPalettes.all.first,
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Next-Gen Vision'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey<String>('nextgen_vision_studio_card')), findsOneWidget);
  });
}
