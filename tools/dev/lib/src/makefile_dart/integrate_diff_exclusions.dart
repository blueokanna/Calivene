import 'package:meta/meta.dart';

const kIntegrateDiffExcludedPaths = <String>[
  'examples/flutter_via_create/macos/Flutter/Flutter-Debug.xcconfig',
  'examples/flutter_via_create/macos/Flutter/Flutter-Release.xcconfig',
  'examples/flutter_via_integrate/macos/Flutter/Flutter-Debug.xcconfig',
  'examples/flutter_via_integrate/macos/Flutter/Flutter-Release.xcconfig',
  'examples/flutter_package/example/macos/Flutter/Flutter-Debug.xcconfig',
  'examples/flutter_package/example/macos/Flutter/Flutter-Release.xcconfig',
  'examples/flutter_via_create_native_assets/macos/Flutter/Flutter-Debug.xcconfig',
  'examples/flutter_via_create_native_assets/macos/Flutter/Flutter-Release.xcconfig',
  'examples/flutter_via_integrate_native_assets/macos/Flutter/Flutter-Debug.xcconfig',
  'examples/flutter_via_integrate_native_assets/macos/Flutter/Flutter-Release.xcconfig',
  'examples/flutter_package_native_assets/example/macos/Flutter/Flutter-Debug.xcconfig',
  'examples/flutter_package_native_assets/example/macos/Flutter/Flutter-Release.xcconfig',
];

String integrateDiffExclusionArgs(
  String package, {
  required bool needCompareOhos,
}) {
  final paths = _integrateSetExitIfChangedExcludedPathsByPackage(
    needCompareOhos: needCompareOhos,
  )[package];
  if (paths == null) return '';
  return gitExcludePathspecArgs(paths);
}

Map<String, List<String>> _integrateSetExitIfChangedExcludedPathsByPackage({
  required bool needCompareOhos,
}) => <String, List<String>>{
  'examples/flutter_via_create': _flutterViaCreateExclusions(
    'examples/flutter_via_create',
    needCompareOhos: needCompareOhos,
    hasRustBuilder: true,
  ),
  'examples/flutter_via_create_native_assets': _flutterViaCreateExclusions(
    'examples/flutter_via_create_native_assets',
    needCompareOhos: needCompareOhos,
    hasRustBuilder: false,
  ),
  for (final package in [
    'examples/flutter_via_integrate',
    'examples/flutter_via_integrate_native_assets',
  ])
    package: [
      '$package/macos/Flutter/Flutter-Debug.xcconfig',
      '$package/macos/Flutter/Flutter-Release.xcconfig',
      // The OHOS Flutter fork resolves different dependency versions, so only
      // the OHOS comparison skips lockfile drift; ordinary runs still check it.
      if (needCompareOhos) '$package/pubspec.lock',
    ],
  for (final package in [
    'examples/flutter_package',
    'examples/flutter_package_native_assets',
  ])
    package: [
      '$package/example/macos/Flutter/Flutter-Debug.xcconfig',
      '$package/example/macos/Flutter/Flutter-Release.xcconfig',
      if (needCompareOhos) '$package/example/pubspec.lock',
    ],
};

List<String> _flutterViaCreateExclusions(
  String package, {
  required bool needCompareOhos,
  required bool hasRustBuilder,
}) => [
  '$package/macos/Flutter/Flutter-Debug.xcconfig',
  '$package/macos/Flutter/Flutter-Release.xcconfig',
  '$package/pubspec.lock',
  '$package/pubspec.yaml',
  if (needCompareOhos) '$package/android/',
  if (needCompareOhos) '$package/macos/',
  if (needCompareOhos) '$package/windows/',
  // The example's device types intentionally differ from the Flutter scaffold.
  if (needCompareOhos && package == 'examples/flutter_via_create') ...[
    '$package/ohos/entry/src/main/module.json5',
  ],
  if (!needCompareOhos) '$package/ohos/',
  if (!needCompareOhos && hasRustBuilder) '$package/rust_builder/ohos/',
  if (!needCompareOhos && hasRustBuilder) '$package/rust_builder/pubspec.yaml',
];

@visibleForTesting
String integrateDiffExclusionArgsForTesting(
  String package, {
  required bool needCompareOhos,
}) => integrateDiffExclusionArgs(package, needCompareOhos: needCompareOhos);

String gitExcludePathspecArgs(Iterable<String> paths) {
  return paths.map((path) => "':(exclude)$path'").join(' ');
}
