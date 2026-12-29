// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'package:capstudio_app/features/studio/caption_brand_kit_store.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('seeds Obsidian Creator and Midnight Podcast brand kits', () {
    final CaptionBrandKitStore store = CaptionBrandKitStore();
    expect(store.brandKits.map((StudioBrandKit k) => k.name).toList(),
        <String>['Obsidian Creator', 'Midnight Podcast']);
    expect(store.customStyles, isEmpty);
  });

  test('supports CRUD and notifies listeners for kits and custom styles', () {
    final CaptionBrandKitStore store = CaptionBrandKitStore();
    int notifications = 0;
    store.addListener(() => notifications++);

    const StudioBrandKit kit = StudioBrandKit(
      id: 'neon_studio', name: 'Neon Studio', primaryColorHex: '#111827',
      accentColorHex: '#22D3EE', fontFamily: 'Space Grotesk', watermarkText: '@neon',
    );
    expect(store.saveBrandKit(kit), isTrue);
    expect(store.brandKits.length, 3);
    expect(store.saveBrandKit(const StudioBrandKit(
      id: 'neon_studio', name: 'Neon Studio Pro', primaryColorHex: '#020617',
      accentColorHex: '#22D3EE', fontFamily: 'Space Grotesk', watermarkText: '@neonpro',
    )), isTrue);
    expect(store.brandKits.length, 3);
    expect(store.brandKits.last.name, 'Neon Studio Pro');
    expect(store.deleteBrandKit('missing'), isFalse);
    expect(store.deleteBrandKit('neon_studio'), isTrue);
    expect(store.brandKits.length, 2);

    const SavedCustomCaptionStyle style = SavedCustomCaptionStyle(
      id: 'punch_gold', name: 'Punch Gold', fontFamily: 'Montserrat',
      fontWeightIndex: 8, fontScale: 1.25, strokeWidth: 3.0, positionY: 0.78,
      uppercase: true, backgroundPill: true, shadowMode: 'hard',
      highlightColorHex: '#FACC15', hasSfx: true,
    );
    expect(store.saveCustomStyle(style), isTrue);
    expect(store.customStyles.length, 1);
    expect(store.deleteCustomStyle('punch_gold'), isTrue);
    expect(store.customStyles, isEmpty);
    expect(notifications, 5);
  });

  test('exportJson and importJson round-trip cleanly with fallback parsing', () {
    final CaptionBrandKitStore source = CaptionBrandKitStore();
    source.saveCustomStyle(SavedCustomCaptionStyle.fromJson(<String, dynamic>{
      'id': 'fallback_style', 'fontScale': 99.0, 'positionY': -2.0,
      'highlightColorHex': 'not-a-hex', 'fontWeightIndex': 42,
    }));

    final CaptionBrandKitStore target = CaptionBrandKitStore();
    expect(target.importJson(source.exportJson()), isTrue);
    expect(target.brandKits.length, 2);
    final SavedCustomCaptionStyle imported = target.customStyles.single;
    expect(imported.id, 'fallback_style');
    expect(imported.fontScale, 3.0);
    expect(imported.positionY, 0.0);
    expect(imported.fontWeightIndex, 8);
    expect(imported.highlightColorHex, '#FACC15');

    final StudioBrandKit fallbackKit = StudioBrandKit.fromJson(
        <String, dynamic>{'primaryColorHex': 'bad', 'accentColorHex': '38bdf8'});
    expect(fallbackKit.primaryColorHex, '#0F172A');
    expect(fallbackKit.accentColorHex, '#38BDF8');
  });

  test('importJson fails closed on malformed, invalid, or oversized payloads', () {
    final CaptionBrandKitStore store = CaptionBrandKitStore();
    expect(store.importJson(''), isFalse);
    expect(store.importJson('{bad json'), isFalse);
    expect(store.importJson('[]'), isFalse);
    expect(store.importJson('{"brandKits": "nope", "customStyles": []}'), isFalse);
    expect(store.importJson('{"brandKits": [123], "customStyles": []}'), isFalse);

    final List<Map<String, Object?>> tooManyKits = List<Map<String, Object?>>.generate(
      101,
      (int i) => StudioBrandKit(
        id: 'kit_$i', name: 'Kit $i', primaryColorHex: '#000000',
        accentColorHex: '#FFFFFF', fontFamily: 'Inter', watermarkText: '',
      ).toJson(),
    );
    expect(store.importJson(jsonEncode(<String, Object?>{
      'brandKits': tooManyKits, 'customStyles': <Object>[],
    })), isFalse);
    expect(store.brandKits.length, 2);
  });
}
