// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/core/ffi/capstudio_ffi_bindings_m33.dart';
import 'package:capstudio_app/features/content_tools/content_tools_catalog.dart';
import 'package:capstudio_app/features/content_tools/content_tools_m33_extensions.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('M33 FFI bindings register 4 new symbols totaling 132/132', () {
    expect(CapStudioFfiBindingsM33.m33SymbolCount, 4);
    expect(CapStudioFfiBindingsM33.totalSymbolCount, 132);
    expect(CapStudioFfiBindingsM33.symbolNames.length, 4);
    expect(
      CapStudioFfiBindingsM33.symbolNames,
      containsAll(<String>[
        'capstudio_spring_motion_json',
        'capstudio_ttml_chapters_json',
        'capstudio_batch_repurpose_json',
        'capstudio_deflicker_pip_json',
      ]),
    );
  });

  test('M33 creator tools extend ContentToolsCatalog to 46 unique tools', () {
    expect(kM33ExtendedContentTools.length, 4);
    expect(ContentToolsCatalog.allTools.length, 94);
    final Set<String> ids =
        ContentToolsCatalog.allTools.map((ContentToolDefinition t) => t.id).toSet();
    expect(ids.length, 94);
    expect(
      ids,
      containsAll(<String>[
        'spring_kinetic_motion_graphics',
        'ttml_imsc11_mp4_chapters',
        'multi_aspect_batch_repurpose',
        'temporal_deflicker_pip_shadow',
      ]),
    );
  });
}
