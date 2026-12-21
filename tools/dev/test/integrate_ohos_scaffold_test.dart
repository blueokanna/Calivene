import 'dart:io';

import 'package:calivene_internal/src/makefile_dart/integrate_ohos_scaffold.dart';
import 'package:test/test.dart';

void main() {
  for (final package in [
    'examples/flutter_package/example',
    'examples/flutter_package_native_assets/example',
    'examples/flutter_via_create',
    'examples/flutter_via_integrate',
    'examples/flutter_via_create_native_assets',
    'examples/flutter_via_integrate_native_assets',
  ]) {
    test('design dependencies respect OHOS compatibility for $package', () {
      final temp = Directory.systemTemp.createTempSync('calivene-ohos-design-');
      addTearDown(() => temp.deleteSync(recursive: true));
      final pubspec = File('${temp.path}/pubspec.yaml')
        ..writeAsStringSync('''
environment:
  sdk: ^3.14.0
dependencies:
  flutter:
    sdk: flutter
  material_ui: ^1.1.0
''');
      const modernImport = "import 'package:material_ui/material_ui.dart';\n";
      final sources = [
        for (final name in [
          'lib/main.dart',
          if (package.contains('flutter_via_integrate'))
            'test/widget_test.dart',
        ])
          File('${temp.path}/$name')
            ..createSync(recursive: true)
            ..writeAsStringSync(modernImport),
      ];
      final ohosSource = File('${temp.path}/ohos/ohos_device_smoke_main.dart')
        ..createSync(recursive: true)
        ..writeAsStringSync("import 'package:flutter/material.dart';\n");

      preserveOhosCompatibleDesign(
        package: package,
        generatedPackageDir: temp.path,
      );

      expect(pubspec.readAsStringSync(), isNot(contains('material_ui:')));
      for (final file in sources) {
        expect(file.readAsStringSync(), '''
// Keep the legacy Material API for the older OHOS Flutter fork.
// ignore: deprecated_member_use
import 'package:flutter/material.dart';
''');
      }

      final firstManifest = pubspec.readAsStringSync();
      expect(ohosSource.readAsStringSync(), '''
// Keep the legacy Material API for the older OHOS Flutter fork.
// ignore: deprecated_member_use
import 'package:flutter/material.dart';
''');
      final firstSources = sources
          .map((file) => file.readAsStringSync())
          .toList();
      preserveOhosCompatibleDesign(
        package: package,
        generatedPackageDir: temp.path,
      );
      expect(pubspec.readAsStringSync(), firstManifest);
      expect(
        sources.map((file) => file.readAsStringSync()).toList(),
        firstSources,
      );
    });
  }

  for (final alreadyCompatible in [false, true]) {
    test(
      'OHOS compatibility normalizes CRLF (annotated: $alreadyCompatible)',
      () {
        final temp = Directory.systemTemp.createTempSync('calivene-ohos-crlf-');
        addTearDown(() => temp.deleteSync(recursive: true));
        const expected =
            '// Keep the legacy Material API for the older OHOS Flutter fork.\n'
            '// ignore: deprecated_member_use\n'
            "import 'package:flutter/material.dart';\n";
        File('${temp.path}/pubspec.yaml')
            .writeAsStringSync('dependencies:\n  flutter:\n    sdk: flutter\n');
        File('${temp.path}/lib/main.dart')
          ..createSync(recursive: true)
          ..writeAsStringSync(expected);
        final source = File('${temp.path}/ohos/ohos_device_smoke_main.dart')
          ..createSync(recursive: true)
          ..writeAsStringSync(
            (alreadyCompatible
                    ? expected
                    : "import 'package:flutter/material.dart';\n")
                .replaceAll('\n', '\r\n'),
          );
        if (alreadyCompatible) {
          // Dart fixes can rewrite the import while preserving CRLF comments.
          source.writeAsStringSync(
            source.readAsStringSync().replaceFirst(
              "material.dart';\r\n",
              "material.dart';\n",
            ),
          );
        }

        for (var pass = 0; pass < 2; pass++) {
          preserveOhosCompatibleDesign(
            package: 'examples/flutter_via_create_native_assets',
            generatedPackageDir: temp.path,
          );
          expect(source.readAsStringSync(), expected);
        }
      },
    );
  }

  for (final invalid in [
    'missing dependency',
    'block dependency',
    'two design dependencies',
    'missing lib/main.dart',
    'missing test/widget_test.dart',
    'missing import',
  ]) {
    test('OHOS design rejects $invalid before changing files', () {
      final temp = Directory.systemTemp.createTempSync(
        'calivene-ohos-invalid-',
      );
      addTearDown(() => temp.deleteSync(recursive: true));
      final dependency = switch (invalid) {
        'missing dependency' => '',
        'block dependency' => '  material_ui:\n    version: ^1.1.0\n',
        'two design dependencies' =>
          '  material_ui: ^1.1.0\n  cupertino_ui: ^1.0.0\n',
        _ => '  material_ui: ^1.1.0\n',
      };
      final pubspec = File('${temp.path}/pubspec.yaml')
        ..writeAsStringSync(
          'dependencies:\n  flutter:\n    sdk: flutter\n$dependency',
        );
      final sources = [
        for (final name in ['lib/main.dart', 'test/widget_test.dart'])
          if (invalid != 'missing $name')
            File('${temp.path}/$name')
              ..createSync(recursive: true)
              ..writeAsStringSync(
                invalid == 'missing import'
                    ? 'void main() {}\n'
                    : "import 'package:material_ui/material_ui.dart';\n",
              ),
      ];
      final before = {
        for (final file in [pubspec, ...sources]) file: file.readAsStringSync(),
      };

      expect(
        () => preserveOhosCompatibleDesign(
          package: 'examples/flutter_via_integrate',
          generatedPackageDir: temp.path,
        ),
        throwsStateError,
      );
      for (final entry in before.entries) {
        expect(entry.key.readAsStringSync(), entry.value);
      }
    });
  }

  test('OHOS fork without standalone design dependencies stays compatible', () {
    final temp = Directory.systemTemp.createTempSync('calivene-ohos-legacy-');
    addTearDown(() => temp.deleteSync(recursive: true));
    final pubspec = File('${temp.path}/pubspec.yaml')
      ..writeAsStringSync('dependencies:\n  flutter:\n    sdk: flutter\n');
    final sources = [
      for (final name in ['lib/main.dart', 'test/widget_test.dart'])
        File('${temp.path}/$name')
          ..createSync(recursive: true)
          ..writeAsStringSync("import 'package:flutter/material.dart';\n"),
    ];
    preserveOhosCompatibleDesign(
      package: 'examples/flutter_via_integrate',
      generatedPackageDir: temp.path,
    );
    expect(pubspec.readAsStringSync(), isNot(contains('material_ui:')));
    for (final file in sources) {
      expect(
        file.readAsStringSync(),
        contains('// ignore: deprecated_member_use'),
      );
      expect(
        file.readAsStringSync(),
        contains("import 'package:flutter/material.dart';"),
      );
    }
  });

  test('preserved OHOS scaffold paths are explicit', () {
    expect(preservedOhosScaffoldPaths('examples/flutter_via_create'), [
      'ohos',
      'rust_builder/ohos',
      'rust_builder/pubspec.yaml',
    ]);
    for (final app in ['create', 'integrate']) {
      expect(
        preservedOhosScaffoldPaths('examples/flutter_via_${app}_native_assets'),
        ['ohos'],
      );
    }
    expect(preservedOhosScaffoldPaths('examples/flutter_via_integrate'), [
      'ohos',
      'rust_builder/ohos',
      'rust_builder/pubspec.yaml',
    ]);
    expect(preservedOhosScaffoldPaths('examples/flutter_package'), [
      'ohos',
      'pubspec.yaml',
    ]);
  });

  test(
    'standalone FFI plugin refresh keeps its OHOS module and new manifest',
    () async {
      final temp = Directory.systemTemp.createTempSync('calivene-plugin-');
      addTearDown(() => temp.deleteSync(recursive: true));
      final module = File('${temp.path}/old/ohos/src/main/module.json5')
        ..createSync(recursive: true)
        ..writeAsStringSync('{"module":{"name":"flutter_package"}}');
      final manifest = File('${temp.path}/new/pubspec.yaml')
        ..createSync(recursive: true)
        ..writeAsStringSync('name: flutter_package\n');
      await preserveCheckedInOhosScaffold(
        package: 'examples/flutter_package',
        originalPackageDir: '${temp.path}/old',
        generatedPackageDir: '${temp.path}/new',
      );
      expect(
        File('${temp.path}/new/ohos/src/main/module.json5').readAsStringSync(),
        module.readAsStringSync(),
      );
      expect(manifest.readAsStringSync(), 'name: flutter_package\n');
    },
  );

  test(
    'preserveCheckedInOhosScaffold restores files and directories',
    () async {
      final tempDir = Directory.systemTemp.createTempSync(
        'calivene-preserve-ohos-',
      );
      addTearDown(() => tempDir.deleteSync(recursive: true));

      final original = Directory('${tempDir.path}/original');
      final generated = Directory('${tempDir.path}/generated');
      Directory('${original.path}/ohos').createSync(recursive: true);
      Directory('${original.path}/rust_builder/ohos')
          .createSync(recursive: true);
      File('${original.path}/ohos/marker.txt').writeAsStringSync('root-ohos');
      File('${original.path}/rust_builder/ohos/marker.txt')
          .writeAsStringSync('builder-ohos');
      File('${original.path}/rust_builder/pubspec.yaml')
          .writeAsStringSync('plugin:\n  platforms:\n    ohos:\n');
      Directory(generated.path).createSync(recursive: true);

      await preserveCheckedInOhosScaffold(
        package: 'examples/flutter_via_create',
        originalPackageDir: original.path,
        generatedPackageDir: generated.path,
      );

      expect(
        File('${generated.path}/ohos/marker.txt').readAsStringSync(),
        'root-ohos',
      );
      expect(
        File('${generated.path}/rust_builder/ohos/marker.txt')
            .readAsStringSync(),
        'builder-ohos',
      );
      expect(
        File('${generated.path}/rust_builder/pubspec.yaml').readAsStringSync(),
        'plugin:\n  platforms:\n    ohos:\n',
      );
    },
  );

  test('preserveCheckedInOhosScaffold restores integrate OHOS files', () async {
    final tempDir = Directory.systemTemp.createTempSync(
      'calivene-preserve-integrate-ohos-',
    );
    addTearDown(() => tempDir.deleteSync(recursive: true));

    final original = Directory('${tempDir.path}/original');
    final generated = Directory('${tempDir.path}/generated');
    Directory('${original.path}/ohos').createSync(recursive: true);
    File('${original.path}/ohos/ohos_device_smoke_main.dart')
        .writeAsStringSync('void main() {}');
    Directory(generated.path).createSync(recursive: true);

    await preserveCheckedInOhosScaffold(
      package: 'examples/flutter_via_integrate',
      originalPackageDir: original.path,
      generatedPackageDir: generated.path,
    );

    expect(
      File('${generated.path}/ohos/ohos_device_smoke_main.dart')
          .readAsStringSync(),
      'void main() {}',
    );
  });

  test(
    'checked-in OHOS restore rejects source symlink before mutation',
    () async {
      if (Platform.isWindows) return;

      final tempDir = Directory.systemTemp.createTempSync(
        'calivene-preserve-ohos-symlink-',
      );
      addTearDown(() => tempDir.deleteSync(recursive: true));

      final original = Directory('${tempDir.path}/original');
      final generated = Directory('${tempDir.path}/generated');
      final linkedOhos = Directory('${tempDir.path}/linked-ohos');
      original.createSync(recursive: true);
      linkedOhos.createSync(recursive: true);
      Link('${original.path}/ohos').createSync(linkedOhos.path);
      File('${generated.path}/ohos/original.txt')
        ..createSync(recursive: true)
        ..writeAsStringSync('original-ohos');

      await expectLater(
        preserveCheckedInOhosScaffold(
          package: 'examples/flutter_via_integrate',
          originalPackageDir: original.path,
          generatedPackageDir: generated.path,
        ),
        throwsUnimplementedError,
      );

      expect(
        File('${generated.path}/ohos/original.txt').readAsStringSync(),
        'original-ohos',
      );
    },
  );

  test('OHOS composition keeps generated OHOS files', () async {
    final tempDir = Directory.systemTemp.createTempSync(
      'calivene-retain-ohos-',
    );
    addTearDown(() => tempDir.deleteSync(recursive: true));

    final original = Directory('${tempDir.path}/original');
    final generated = Directory('${tempDir.path}/generated');
    File('${original.path}/generic.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original');
    File('${original.path}/ohos/removed.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('removed');
    File('${original.path}/rust_builder/ohos/marker.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original-ohos');
    File('${original.path}/rust_builder/pubspec.yaml')
      ..createSync(recursive: true)
      ..writeAsStringSync('original-pubspec');
    File('${generated.path}/generic.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated');
    File('${generated.path}/ohos/marker.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated-ohos');
    File('${generated.path}/rust_builder/ohos/marker.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated-builder-ohos');
    File('${generated.path}/rust_builder/pubspec.yaml')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated-pubspec');

    await restoreOriginalPackageWithGeneratedOhosScaffold(
      package: 'examples/flutter_via_integrate',
      originalPackageDir: original.path,
      generatedPackageDir: generated.path,
      temporaryDirectory: tempDir.path,
    );

    expect(
      File('${generated.path}/generic.txt').readAsStringSync(),
      'original',
    );
    expect(
      File('${generated.path}/ohos/marker.txt').readAsStringSync(),
      'generated-ohos',
    );
    expect(File('${generated.path}/ohos/removed.txt').existsSync(), isFalse);
    expect(
      File('${generated.path}/rust_builder/ohos/marker.txt').readAsStringSync(),
      'generated-builder-ohos',
    );
    expect(
      File('${generated.path}/rust_builder/pubspec.yaml').readAsStringSync(),
      'generated-pubspec',
    );
    expect(
      Directory('${tempDir.path}/generated_package').existsSync(),
      isFalse,
    );
    expect(Directory('${tempDir.path}/staged_ohos').existsSync(), isFalse);
    expect(
      Directory('${tempDir.path}/original_ohos_backup').existsSync(),
      isFalse,
    );
  });

  for (final app in ['create', 'integrate']) {
    test('Native Assets $app keeps OHOS sources and drops node modules', () async {
      final tempDir = Directory.systemTemp.createTempSync(
        'calivene-retain-ohos-node-modules-',
      );
      addTearDown(() => tempDir.deleteSync(recursive: true));

      final original = Directory('${tempDir.path}/original');
      final generated = Directory('${tempDir.path}/generated');
      File('${original.path}/generic.txt')
        ..createSync(recursive: true)
        ..writeAsStringSync('original');
      File('${generated.path}/ohos/scaffold.txt')
        ..createSync(recursive: true)
        ..writeAsStringSync('generated-ohos');
      File('${generated.path}/ohos/node_modules/flutter-hvigor-plugin/index.js')
        ..createSync(recursive: true)
        ..writeAsStringSync('generated-dependency');

      await restoreOriginalPackageWithGeneratedOhosScaffold(
        package: 'examples/flutter_via_${app}_native_assets',
        originalPackageDir: original.path,
        generatedPackageDir: generated.path,
        temporaryDirectory: tempDir.path,
      );

      expect(
        File('${generated.path}/ohos/scaffold.txt').readAsStringSync(),
        'generated-ohos',
      );
      expect(
        Directory('${generated.path}/ohos/node_modules').existsSync(),
        false,
      );
    });
  }

  test('OHOS composition rejects missing source before package swap', () async {
    final tempDir = Directory.systemTemp.createTempSync(
      'calivene-retain-ohos-missing-source-',
    );
    addTearDown(() => tempDir.deleteSync(recursive: true));

    final original = Directory('${tempDir.path}/original');
    final generated = Directory('${tempDir.path}/generated');
    File('${original.path}/generic.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original');
    File('${original.path}/ohos/original.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original-ohos');
    File('${original.path}/rust_builder/ohos/original.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original-builder-ohos');
    File('${original.path}/rust_builder/pubspec.yaml')
      ..createSync(recursive: true)
      ..writeAsStringSync('original-pubspec');
    File('${generated.path}/ohos/generated.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated-ohos');

    await expectLater(
      restoreOriginalPackageWithGeneratedOhosScaffold(
        package: 'examples/flutter_via_integrate',
        originalPackageDir: original.path,
        generatedPackageDir: generated.path,
        temporaryDirectory: tempDir.path,
      ),
      throwsStateError,
    );

    expect(File('${original.path}/generic.txt').readAsStringSync(), 'original');
    expect(
      File('${generated.path}/ohos/generated.txt').readAsStringSync(),
      'generated-ohos',
    );
    expect(Directory('${tempDir.path}/staged_ohos').existsSync(), isFalse);
  });

  test('restoreOriginalPackageWithGeneratedOhosScaffold rejects nested source symlink', () async {
    if (Platform.isWindows) return;

    final tempDir = Directory.systemTemp.createTempSync(
      'calivene-retain-ohos-nested-symlink-',
    );
    addTearDown(() => tempDir.deleteSync(recursive: true));

    final original = Directory('${tempDir.path}/original');
    final generated = Directory('${tempDir.path}/generated');
    final linkedDirectory = Directory('${tempDir.path}/linked-directory');
    File('${original.path}/generic.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original');
    File('${original.path}/ohos/original.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original-ohos');
    Directory('${generated.path}/ohos').createSync(recursive: true);
    linkedDirectory.createSync(recursive: true);
    Link('${generated.path}/ohos/nested-link').createSync(linkedDirectory.path);

    await expectLater(
      restoreOriginalPackageWithGeneratedOhosScaffold(
        package: 'examples/flutter_via_create_native_assets',
        originalPackageDir: original.path,
        generatedPackageDir: generated.path,
        temporaryDirectory: tempDir.path,
      ),
      throwsUnimplementedError,
    );

    expect(File('${original.path}/generic.txt').readAsStringSync(), 'original');
    expect(Link('${generated.path}/ohos/nested-link').existsSync(), isTrue);
    expect(Directory('${tempDir.path}/staged_ohos').existsSync(), isFalse);
  });

  test('restoreOriginalPackageWithGeneratedOhosScaffold rejects invalid destination before overlay', () async {
    final tempDir = Directory.systemTemp.createTempSync(
      'calivene-retain-ohos-rollback-',
    );
    addTearDown(() => tempDir.deleteSync(recursive: true));

    final original = Directory('${tempDir.path}/original');
    final generated = Directory('${tempDir.path}/generated');
    File('${original.path}/generic.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original');
    File('${original.path}/ohos/original.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original-ohos');
    File('${original.path}/rust_builder')
      ..createSync(recursive: true)
      ..writeAsStringSync('blocks-overlay');
    File('${generated.path}/ohos/generated.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated-ohos');
    File('${generated.path}/rust_builder/ohos/generated.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated-builder-ohos');
    File('${generated.path}/rust_builder/pubspec.yaml')
      ..createSync(recursive: true)
      ..writeAsStringSync('generated-pubspec');

    await expectLater(
      restoreOriginalPackageWithGeneratedOhosScaffold(
        package: 'examples/flutter_via_integrate',
        originalPackageDir: original.path,
        generatedPackageDir: generated.path,
        temporaryDirectory: tempDir.path,
      ),
      throwsStateError,
    );

    expect(File('${original.path}/generic.txt').readAsStringSync(), 'original');
    expect(
      File('${generated.path}/ohos/generated.txt').readAsStringSync(),
      'generated-ohos',
    );
    expect(
      File('${original.path}/rust_builder').readAsStringSync(),
      'blocks-overlay',
    );
    expect(Directory('${tempDir.path}/staged_ohos').existsSync(), isFalse);
  });

  test('failed OHOS generation restores the original package', () async {
    final tempDir = Directory.systemTemp.createTempSync(
      'calivene-restore-failed-ohos-generation-',
    );
    addTearDown(() => tempDir.deleteSync(recursive: true));

    final original = Directory('${tempDir.path}/original');
    final generated = Directory('${tempDir.path}/generated');
    File('${original.path}/marker.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('original');
    File('${generated.path}/marker.txt')
      ..createSync(recursive: true)
      ..writeAsStringSync('failed-generated');

    await restoreOriginalPackageAfterFailedOhosGeneration(
      originalPackageDir: original.path,
      generatedPackageDir: generated.path,
      temporaryDirectory: tempDir.path,
    );

    expect(File('${generated.path}/marker.txt').readAsStringSync(), 'original');
    expect(original.existsSync(), isFalse);
    expect(
      Directory('${tempDir.path}/failed_generated_package').existsSync(),
      isFalse,
    );
  });

  test('OHOS composition rejects unconfigured packages', () async {
    await expectLater(
      restoreOriginalPackageWithGeneratedOhosScaffold(
        package: 'examples/flutter_package_native_assets',
        originalPackageDir: '/unused/original',
        generatedPackageDir: '/unused/generated',
        temporaryDirectory: '/unused/temporary',
      ),
      throwsStateError,
    );
  });
}
