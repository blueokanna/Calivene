import 'dart:io';

import 'package:path/path.dart' as path;

// Only internal generation runs on a recent enough SDK for build_cli 2.3.
const _kBuildCliDependency = 'build_cli: ^2.3.2';
const _kDisabledBuildCliDependency = '  # $_kBuildCliDependency';
const _kBuildCliPackages = ['frb_dart', 'frb_utils'];

Future<void> withBuildCliEnabled({
  required String repoRootPath,
  required Future<void> Function() action,
}) async {
  final originalContents = <File, String?>{
    for (final package in _kBuildCliPackages)
      File(path.join(repoRootPath, package, 'pubspec.yaml')): null,
  };
  for (final pubspec in originalContents.keys) {
    final contents = pubspec.readAsStringSync();
    if (!contents.contains(_kDisabledBuildCliDependency)) {
      throw StateError(
        'Expected disabled build_cli state not found in ${pubspec.path}.',
      );
    }
    originalContents[pubspec] = contents;
  }

  try {
    for (final entry in originalContents.entries) {
      entry.key.writeAsStringSync(
        entry.value!
            .replaceFirst(
              _kDisabledBuildCliDependency,
              '  $_kBuildCliDependency',
            )
            // Only ffigen 23 shares build_cli's cli_util dependency. Keep
            // ffigen 20 for normal development with the Dart 3.9 runtime.
            .replaceFirst('  ffigen: ^20.1.1', '  ffigen: ^23.0.0'),
      );
    }
    await action();
  } finally {
    for (final entry in originalContents.entries) {
      entry.key.writeAsStringSync(entry.value!);
    }
  }
}
