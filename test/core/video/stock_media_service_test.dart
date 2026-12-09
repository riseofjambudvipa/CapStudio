// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/core/video/stock_media_service.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  group('StockMediaService Tests', () {
    test('curatedStockLibrary is populated with verified video and photo items', () {
      final items = StockMediaService.curatedStockLibrary;
      expect(items, isNotEmpty);
      expect(items.length, greaterThanOrEqualTo(10));

      final first = items.first;
      expect(first.thumbnailUrl, startsWith('http'));
      expect(first.tags, isNotEmpty);
      expect(first.defaultDuration, greaterThan(0));
    });

    test('searchMedia filters curated library by keyword query', () async {
      final codingResults = await StockMediaService.instance.searchMedia(query: 'coding');
      expect(codingResults, isNotEmpty);
      expect(codingResults.any((item) => item.tags.contains('coding') || item.title.toLowerCase().contains('coding')), isTrue);

      final oceanResults = await StockMediaService.instance.searchMedia(query: 'ocean');
      expect(oceanResults, isNotEmpty);
      expect(oceanResults.any((item) => item.tags.contains('ocean')), isTrue);
    });

    test('searchMedia respects mediaType and category filters', () async {
      final videoOnly = await StockMediaService.instance.searchMedia(
        query: '',
        mediaType: 'video',
      );
      expect(videoOnly, isNotEmpty);
      expect(videoOnly.every((item) => item.type == 'video'), isTrue);

      final imagesOnly = await StockMediaService.instance.searchMedia(
        query: '',
        mediaType: 'image',
      );
      expect(imagesOnly, isNotEmpty);
      expect(imagesOnly.every((item) => item.type == 'image'), isTrue);

      final techOnly = await StockMediaService.instance.searchMedia(
        query: '',
        category: 'Tech',
      );
      expect(techOnly, isNotEmpty);
      expect(techOnly.every((item) => item.category == 'Tech'), isTrue);
    });

    test('setApiKey and getApiKey roundtrip correctly', () async {
      expect(await StockMediaService.instance.getApiKey(), isNull);

      await StockMediaService.instance.setApiKey('test_pexels_key_123');
      expect(await StockMediaService.instance.getApiKey(), equals('test_pexels_key_123'));

      await StockMediaService.instance.setApiKey(null);
      expect(await StockMediaService.instance.getApiKey(), isNull);
    });
  });
}
