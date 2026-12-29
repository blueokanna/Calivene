import 'dart:io';

import 'package:calivene_internal/src/makefile_dart/generate.dart';
import 'package:calivene_internal/src/makefile_dart/integrate_apple_scaffold.dart';
import 'package:test/test.dart';

void main() {
  test('CargoKit adds optional CocoaPods settings exactly once', () {
    final root = Directory.systemTemp.createTempSync('calivene_pods_');
    addTearDown(() => root.deleteSync(recursive: true));
    ensureMacosPodIncludes(root.path);
    expect(root.listSync(), isEmpty);
    final dir = Directory('${root.path}/macos/Flutter')
      ..createSync(recursive: true);
    const config = '#include "ephemeral/Flutter-Generated.xcconfig"\r\n';
    const base = 'Pods/Target Support Files/Pods-Runner/Pods-Runner';
    const release = '#include "$base.release.xcconfig"\n';
    final debugFile = File('${dir.path}/Flutter-Debug.xcconfig')
      ..writeAsStringSync(config);
    final releaseFile = File('${dir.path}/Flutter-Release.xcconfig')
      ..writeAsStringSync(release);
    ensureMacosPodIncludes(root.path);
    ensureMacosPodIncludes(root.path);
    expect(
      debugFile.readAsStringSync(),
      '#include? "$base.debug.xcconfig"\r\n$config',
    );
    expect(releaseFile.readAsStringSync(), release);
  });

  test('integrate apple scaffold packages are explicit', () {
    expect(integrateAppleScaffoldSourceOfTruthPackages(), [
      'examples/flutter_via_create',
      'examples/flutter_via_create_native_assets',
      'examples/flutter_via_integrate',
      'examples/flutter_via_integrate_native_assets',
      'examples/flutter_package',
      'examples/flutter_package_native_assets',
    ]);
  });

  test('integrate apple scaffold generation does not compare OHOS', () {
    final config = generateAppleScaffoldPackageConfig(
      'examples/flutter_via_create',
    );

    expect(config.setExitIfChanged, isFalse);
    expect(config.package, 'examples/flutter_via_create');
    expect(config.coverage, isFalse);
    expect(config.includeOhos, isFalse);
    expect(config.skipCheckedInAppleScaffold, isTrue);
  });

  test('integrate apple scaffold source of truth is explicit for flutter_via_create', () {
    for (final package in [
      'examples/flutter_via_create',
      'examples/flutter_via_create_native_assets',
    ]) {
      expect(integrateAppleScaffoldSourceOfTruthPaths(package), [
        '.metadata',
        'ios',
        'macos/Podfile',
      ], reason: package);

      expect(
        integrateAppleScaffoldSourceOfTruthAssetPaths(
          repoRootPath: '/workspace/calivene/',
          package: package,
        ).map((file) => file.replaceAll('\\', '/')),
        [
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/.metadata',
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/ios',
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/macos/Podfile',
        ],
        reason: package,
      );
    }
  });

  test('integrate apple scaffold source of truth is explicit for flutter_via_integrate', () {
    for (final package in [
      'examples/flutter_via_integrate',
      'examples/flutter_via_integrate_native_assets',
    ]) {
      expect(integrateAppleScaffoldSourceOfTruthPaths(package), [
        '.metadata',
        'ios',
        'macos/Podfile',
      ], reason: package);

      expect(
        integrateAppleScaffoldSourceOfTruthAssetPaths(
          repoRootPath: '/workspace/calivene/',
          package: package,
        ).map((file) => file.replaceAll('\\', '/')),
        [
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/.metadata',
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/ios',
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/macos/Podfile',
        ],
        reason: package,
      );
    }
  });

  test('integrate apple scaffold source of truth is explicit for flutter_package', () {
    for (final package in [
      'examples/flutter_package',
      'examples/flutter_package_native_assets',
    ]) {
      expect(integrateAppleScaffoldSourceOfTruthPaths(package), [
        '.metadata',
        'pubspec.yaml',
        'example/ios',
        'example/macos/Podfile',
      ], reason: package);

      expect(
        integrateAppleScaffoldSourceOfTruthAssetPaths(
          repoRootPath: '/workspace/calivene/',
          package: package,
        ).map((file) => file.replaceAll('\\', '/')),
        [
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/.metadata',
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/pubspec.yaml',
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/example/ios',
          '/workspace/calivene/tools/dev/assets/apple_scaffold/$package/example/macos/Podfile',
        ],
        reason: package,
      );
    }
  });

  test(
    'integrate apple scaffold source of truth is empty for unrelated package',
    () {
      expect(
        integrateAppleScaffoldSourceOfTruthPaths('examples/gallery'),
        isEmpty,
      );

      expect(
        integrateAppleScaffoldSourceOfTruthAssetPaths(
          repoRootPath: '/workspace/calivene/',
          package: 'examples/gallery',
        ),
        isEmpty,
      );
    },
  );

  test('copyDirectoryRecursive preserves dotfiles and nested workspace files', () {
    final tempDir = Directory.systemTemp.createTempSync(
      'calivene-copy-recursive-',
    );
    addTearDown(() => tempDir.deleteSync(recursive: true));

    final source = Directory('${tempDir.path}/source');
    final destination = Directory('${tempDir.path}/destination');
    Directory('${source.path}/.xcodeproj/project.xcworkspace/xcshareddata')
        .createSync(recursive: true);
    File('${source.path}/.gitignore').writeAsStringSync('DerivedData\n');
    File(
      '${source.path}/.xcodeproj/project.xcworkspace/xcshareddata/WorkspaceSettings.xcsettings',
    ).writeAsStringSync('<plist/>');

    copyDirectoryRecursive(source: source, destination: destination);

    expect(
      File('${destination.path}/.gitignore').readAsStringSync(),
      'DerivedData\n',
    );
    expect(
      File(
        '${destination.path}/.xcodeproj/project.xcworkspace/xcshareddata/WorkspaceSettings.xcsettings',
      ).readAsStringSync(),
      '<plist/>',
    );
  });
}
