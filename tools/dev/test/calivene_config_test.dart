import 'package:calivene_config/calivene_config.dart';
import 'package:test/test.dart';

void main() {
  test('decodes nested Flutter mappings and preserves UTF-8 across formats', () {
    final yaml = decodeYaml('''
flutter: # resources

  assets:
  - assets/图片/
  - assets/icons/
dependencies:
  local:
''');
    expect(yaml['flutter']['assets'], ['assets/图片/', 'assets/icons/']);
    expect(yaml['dependencies'], {'local': null});
    final toml = decodeToml('''
[package]
name = "demo"
[target.'cfg(target_os = "windows")'.dependencies]
calivene = { version = "1.0.0", features = ["std"] }
''');
    expect(
      toml['target']['cfg(target_os = "windows")']['dependencies']['calivene']['features'],
      ['std'],
    );
  });

  test('rejects invalid inputs without losing the next document', () {
    for (final yaml in [
      'cargo: [',
      'verbose_logging: false\nverbose_logging: true',
      '- list',
    ]) {
      expect(
        () => decodeYaml(yaml, path: 'options.yaml'),
        throwsA(
          isA<FormatException>().having(
            (e) => e.message,
            'path',
            contains('options.yaml'),
          ),
        ),
      );
    }
    expect(() => decodeToml('[package'), throwsFormatException);
    expect(decodeYaml('name: ok'), {'name': 'ok'});
  });

  test('enforces the byte limit even if the UTF-16 input fits', () {
    expect(() => decodeYaml('key: ${'字' * 1400000}'), throwsFormatException);
  });
}
