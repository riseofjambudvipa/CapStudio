import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_models.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_renderer.dart';
import 'package:capstudio/features/editor/domain/style_templates.dart';

void main() {
  group('100% 1:1 CapStudio 120 Templates Resolution Tests', () {
    test('All 120 ProjectTemplateType enum values resolve by enum name', () {
      for (final type in ProjectTemplateType.values) {
        final resolved = resolveCapTemplateType(type.name);
        expect(resolved, equals(type), reason: 'Failed resolving type.name: ${type.name}');
      }
    });

    test('All 120 CapStudio templates in allTemplates resolve by template.id', () {
      final capTemplates = allTemplates.where((t) => t.id.startsWith('cap_')).toList();
      expect(capTemplates.length, equals(120), reason: 'Expected exactly 120 CapStudio templates');

      for (final tmpl in capTemplates) {
        final resolved = resolveCapTemplateType(tmpl.id);
        expect(resolved, isNotNull, reason: 'Failed resolving by id: ${tmpl.id}');
        final expectedName = tmpl.id.replaceFirst('cap_', '');
        expect(resolved!.name.toLowerCase(), equals(expectedName.toLowerCase()));
      }
    });

    test('All 120 CapStudio templates in allTemplates resolve by human-readable template.name', () {
      final capTemplates = allTemplates.where((t) => t.id.startsWith('cap_')).toList();
      expect(capTemplates.length, equals(120));

      for (final tmpl in capTemplates) {
        final resolved = resolveCapTemplateType(tmpl.name);
        expect(resolved, isNotNull, reason: 'Failed resolving by human readable name: ${tmpl.name} (id: ${tmpl.id})');
        final expectedName = tmpl.id.replaceFirst('cap_', '');
        expect(resolved!.name.toLowerCase(), equals(expectedName.toLowerCase()));
      }
    });

    test('Music 1 and Shadow Progress resolve accurately by id, name, and config name', () {
      expect(resolveCapTemplateType('cap_music_1'), equals(ProjectTemplateType.music_1));
      expect(resolveCapTemplateType('Music Wave 1'), equals(ProjectTemplateType.music_1));
      expect(resolveCapTemplateType('music_1'), equals(ProjectTemplateType.music_1));

      expect(resolveCapTemplateType('cap_shadowProgress'), equals(ProjectTemplateType.shadowProgress));
      expect(resolveCapTemplateType('Shadow Progress'), equals(ProjectTemplateType.shadowProgress));
      expect(resolveCapTemplateType('shadowProgress'), equals(ProjectTemplateType.shadowProgress));
    });
  });
}
