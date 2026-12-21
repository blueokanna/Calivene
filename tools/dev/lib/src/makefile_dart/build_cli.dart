import 'dart:io';

import 'package:path/path.dart' as path;

// Only internal generation runs on a recent enough SDK for build_cli 2.3.
const _kBuildCliDependency = 'build_cli: ^2.3.2';
const _kDisabledBuildCliDependency = '  # $_kBuildCliDependency';

Future<void> withBuildCliEnabled({
  required String repoRootPath,
  required Future<void> Function() action,
}) async {
  final pubspec = File(path.join(repoRootPath, 'dart', 'pubspec.yaml'));
  final originalContents = pubspec.readAsStringSync();
  if (!originalContents.contains(_kDisabledBuildCliDependency)) {
    throw StateError(
      'Expected disabled build_cli state not found in ${pubspec.path}.',
    );
  }

  try {
    pubspec.writeAsStringSync(
      originalContents.replaceFirst(
        _kDisabledBuildCliDependency,
        '  $_kBuildCliDependency',
      ),
    );
    await action();
  } finally {
    pubspec.writeAsStringSync(originalContents);
  }
}
