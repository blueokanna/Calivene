import 'dart:io';

import 'package:calivene_internal/src/makefile_dart/pubspec_normalizer.dart';
import 'package:test/test.dart';

void main() {
  test('example versions cover plugin, app and native fallbacks', () {
    final root = Directory.systemTemp.createTempSync('calivene_versions_');
    addTearDown(() => root.deleteSync(recursive: true));
    File fixture(String path, String text) => File('${root.path}/$path')
      ..createSync(recursive: true)
      ..writeAsStringSync(text);
    final plugin = fixture('pubspec.yaml', 'version: 0.0.1\r\n');
    final app = fixture('example/pubspec.yaml', 'version: 1.0.0+1\n');
    final resource = fixture(
      'example/windows/runner/Runner.rc',
      '#define VERSION_AS_NUMBER 1,0,0,0\n#define VERSION_AS_STRING "1.0.0"',
    );
    final ohos = fixture(
      'example/ohos/AppScope/app.json5',
      '{"versionName": "1.0.0"}',
    );
    for (var pass = 0; pass < 2; pass++) {
      synchronizeExampleVersions(
        packageRoot: root.path,
        isPlugin: true,
        version: '1.1.0',
      );
    }
    expect(plugin.readAsStringSync(), 'version: 1.1.0\r\n');
    expect(app.readAsStringSync(), 'version: 1.1.0+1\n');
    expect(resource.readAsStringSync(), contains('NUMBER 1,1,0,1'));
    expect(resource.readAsStringSync(), contains('STRING "1.1.0+1"'));
    expect(ohos.readAsStringSync(), '{"versionName": "1.1.0"}');
  });

  for (final version in ['3.12.0', '3.13.0', '3.14.0', '3.14.4']) {
    test(
      'pubspec yaml normalization keeps Dart $version template floor stable',
      () {
        expect(
          normalizePubspecYamlText('''
environment:
  sdk: ^$version
'''),
          '''
environment:
  sdk: ^3.11.0
''',
        );
      },
    );

    test('preserves the resolved Dart $version and Flutter requirements', () {
      final lock =
          '''
sdks:
  dart: ">=$version <4.0.0"
  flutter: ">=3.18.0-18.0.pre.54"
''';
      expect(normalizePubspecLockText(lock), lock);
    });
  }

  for (final package in ['material_ui', 'cupertino_ui']) {
    test('standalone $package keeps its required SDK floor', () {
      expect(
        normalizePubspecYamlText('''
environment:
  sdk: ^3.14.0
dependencies:
  $package: ^1.1.0
'''),
        '''
environment:
  sdk: ^3.13.0
dependencies:
  $package: ^1.1.0
''',
      );
      final lock =
          '''
packages:
  $package:
    dependency: "direct main"
sdks:
  dart: ">=3.14.0 <4.0.0"
''';
      expect(normalizePubspecLockText(lock), lock);
    });
  }

  test('examples using the workspace tooling keep their Dart SDK floor', () {
    const manifest = '''
environment:
  sdk: ^3.13.0
dependencies:
  calivene_internal:
    path: ../../tools/dev
''';
    expect(normalizePubspecYamlText(manifest), manifest);
  });

  test('normalizes Flutter app and FFI plugin template constraints once', () {
    const template = '''
environment:
  sdk: ^3.14.0
dependencies:
  flutter:
    sdk: flutter
  cupertino_icons: ^1.0.8 # app
  plugin_platform_interface: ^2.0.2
dev_dependencies:
  ffi: ^2.1.3
  ffigen: ^20.1.1
  other_ffi: ^2.1.3
''';
    const expected = '''
environment:
  sdk: ^3.11.0
dependencies:
  flutter:
    sdk: flutter
  cupertino_icons: ^1.0.9 # app
  plugin_platform_interface: ^2.1.8
dev_dependencies:
  ffi: ^2.2.0
  ffigen: ^21.0.0
  other_ffi: ^2.1.3
''';
    expect(normalizePubspecYamlText(template), expected);
    expect(normalizePubspecYamlText(expected), expected);
    expect(
      normalizePubspecYamlText(template.replaceFirst('^1.0.8', '^2.0.0')),
      expected,
    );
  });

  test('keeps the standalone runtime on its Dart 3.9-compatible ffigen', () {
    const runtime = '''
environment:
  sdk: ">=3.9.2 <4.0.0"
dev_dependencies:
  ffigen: ^20.1.1
''';
    expect(normalizePubspecYamlText(runtime), runtime);
  });

  test('preserves prerelease SDK bounds when replacing a mirror URL', () {
    for (final sdk in ['3.10.0-0', '3.11.0-0']) {
      final lock =
          '''
description:
  url: "https://pub.flutter-io.cn"
sdks:
  dart: ">=$sdk <4.0.0"
  flutter: ">=3.18.0-18.0.pre.54"
''';
      expect(
        normalizePubspecLockText(lock),
        lock.replaceFirst('pub.flutter-io.cn', 'pub.dev'),
      );
    }
  });

  test('pubspec lock normalization canonicalizes pub host', () {
    expect(
      normalizePubspecLockText('''
description:
  url: "https://pub.flutter-io.cn"
'''),
      '''
description:
  url: "https://pub.dev"
''',
    );
  });

  test('pubspec normalization handles nested package paths', () {
    final temp = Directory.systemTemp.createTempSync(
      'calivene_pubspec_normalizer_test_',
    );
    addTearDown(() => temp.deleteSync(recursive: true));

    final package = Directory('${temp.path}/outer/example')
      ..createSync(recursive: true);
    File('${package.path}/pubspec.yaml').writeAsStringSync('''
environment:
  sdk: ^3.13.0
''');
    File('${package.path}/pubspec.lock').writeAsStringSync('''
sdks:
  dart: ">=3.13.0 <4.0.0"
''');

    normalizePubspecs(
      repoRootPath: temp.path,
      packages: ['outer/example', 'missing_package'],
    );

    expect(File('${package.path}/pubspec.yaml').readAsStringSync(), '''
environment:
  sdk: ^3.11.0
''');
    expect(File('${package.path}/pubspec.lock').readAsStringSync(), '''
sdks:
  dart: ">=3.13.0 <4.0.0"
''');
  });

  test('pubspec normalization keeps internal tooling on the primary SDK', () {
    final temp = Directory.systemTemp.createTempSync(
      'calivene_pubspec_normalizer_test_',
    );
    addTearDown(() => temp.deleteSync(recursive: true));

    final package = Directory('${temp.path}/tools/dev')
      ..createSync(recursive: true);
    File('${package.path}/pubspec.yaml').writeAsStringSync('''
environment:
  sdk: ^3.13.0
''');
    File('${package.path}/pubspec.lock').writeAsStringSync('''
description:
  url: "https://pub.flutter-io.cn"
sdks:
  dart: ">=3.13.0 <4.0.0"
''');

    normalizePubspecs(repoRootPath: temp.path, packages: ['tools/dev']);

    expect(File('${package.path}/pubspec.yaml').readAsStringSync(), '''
environment:
  sdk: ^3.13.0
''');
    expect(File('${package.path}/pubspec.lock').readAsStringSync(), '''
description:
  url: "https://pub.dev"
sdks:
  dart: ">=3.13.0 <4.0.0"
''');
  });
}
