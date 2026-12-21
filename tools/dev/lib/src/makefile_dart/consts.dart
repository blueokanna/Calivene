import 'dart:convert';
import 'dart:io';

import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';

const kRustRootPackage = '.';
const kRustPackageName = 'calivene';
const kCodegenCargoFlags =
    '--no-default-features --features codegen --bin calivene_codegen';

const kRustPackagesAllowWeb = [
  kRustRootPackage,
  'examples/dart_minimal/rust',
  'examples/pure_dart/rust',
  'examples/pure_dart_pde/rust',
  'examples/dart_build_rs/rust',
  'examples/deliberate_bad/rust',
  'examples/integrate_third_party/rust',
  'examples/flutter_via_create/rust',
  'examples/flutter_via_integrate/rust',
  'examples/flutter_package/rust',
  'examples/flutter_via_create_native_assets/rust',
  'examples/flutter_via_integrate_native_assets/rust',
  'examples/flutter_package_native_assets/rust',
  'examples/rust_ui_counter',
  'examples/rust_ui_todo_list',
  'examples/gallery/rust',
];

const kRustPackagesDisallowWeb = ['examples/native_symbol_prefix/rust'];

const kRustPackages = [...kRustPackagesAllowWeb, ...kRustPackagesDisallowWeb];

enum IntegrateExampleBackend { cargokit, nativeAssets }

enum IntegrateExampleRecipe { createApp, integrateApp, createPlugin }

class IntegrateExamplePackage {
  final String package;
  final IntegrateExampleRecipe recipe;
  final IntegrateExampleBackend backend;

  const IntegrateExamplePackage({
    required this.package,
    required this.recipe,
    required this.backend,
  });
}

const kDartExampleIntegratePackageConfigs = [
  IntegrateExamplePackage(
    package: 'examples/flutter_via_create',
    recipe: IntegrateExampleRecipe.createApp,
    backend: IntegrateExampleBackend.cargokit,
  ),
  IntegrateExamplePackage(
    package: 'examples/flutter_via_integrate',
    recipe: IntegrateExampleRecipe.integrateApp,
    backend: IntegrateExampleBackend.cargokit,
  ),
  IntegrateExamplePackage(
    package: 'examples/flutter_package',
    recipe: IntegrateExampleRecipe.createPlugin,
    backend: IntegrateExampleBackend.cargokit,
  ),
  IntegrateExamplePackage(
    package: 'examples/flutter_via_create_native_assets',
    recipe: IntegrateExampleRecipe.createApp,
    backend: IntegrateExampleBackend.nativeAssets,
  ),
  IntegrateExamplePackage(
    package: 'examples/flutter_via_integrate_native_assets',
    recipe: IntegrateExampleRecipe.integrateApp,
    backend: IntegrateExampleBackend.nativeAssets,
  ),
  IntegrateExamplePackage(
    package: 'examples/flutter_package_native_assets',
    recipe: IntegrateExampleRecipe.createPlugin,
    backend: IntegrateExampleBackend.nativeAssets,
  ),
];

const kDartExampleIntegratePackages = [
  'examples/flutter_via_create',
  'examples/flutter_via_integrate',
  'examples/flutter_package',
  'examples/flutter_via_create_native_assets',
  'examples/flutter_via_integrate_native_assets',
  'examples/flutter_package_native_assets',
];

const kDartExamplePackages = [
  'examples/native_symbol_prefix',
  'examples/dart_minimal',
  'examples/pure_dart',
  'examples/pure_dart_pde',
  'examples/dart_build_rs',
  'examples/deliberate_bad',
  'examples/integrate_third_party',
  'examples/rust_ui_counter/ui',
  'examples/rust_ui_todo_list/ui',
  ...kDartExampleIntegratePackages,
  'examples/gallery',
];

const kDartNonExamplePackages = ['dart', 'tools/dev'];

const kDartPublishedPackages = ['dart'];

const kDartPanaExitCodeThresholdByPackage = {'dart': 0};

const kDartBuildRunnerPackages = ['dart', 'tools/dev'];

const kDartPackages = [...kDartNonExamplePackages, ...kDartExamplePackages];

enum DartMode { dart, flutter }

const kDartModeOfPackage = {
  'dart': DartMode.dart,
  'tools/dev': DartMode.dart,
  'examples/dart_minimal': DartMode.dart,
  'examples/native_symbol_prefix': DartMode.dart,
  'examples/pure_dart': DartMode.dart,
  'examples/pure_dart_pde': DartMode.dart,
  'examples/dart_build_rs': DartMode.dart,
  'examples/deliberate_bad': DartMode.dart,
  'examples/integrate_third_party': DartMode.flutter,
  'examples/flutter_via_create': DartMode.flutter,
  'examples/flutter_via_integrate': DartMode.flutter,
  'examples/flutter_package': DartMode.flutter,
  'examples/flutter_package/example': DartMode.flutter,
  'examples/flutter_via_create_native_assets': DartMode.flutter,
  'examples/flutter_via_integrate_native_assets': DartMode.flutter,
  'examples/flutter_package_native_assets': DartMode.flutter,
  'examples/flutter_package_native_assets/example': DartMode.flutter,
  'examples/rust_ui_counter/ui': DartMode.flutter,
  'examples/rust_ui_todo_list/ui': DartMode.flutter,
  'examples/gallery': DartMode.flutter,
};

const kBuildWebPackageReplacer = {
  'examples/flutter_package/example': 'examples/flutter_package',
  'examples/flutter_package_native_assets/example':
      'examples/flutter_package_native_assets',
};

final exec = SimpleExecutor(
  env: {'CARGO_TERM_COLOR': 'always'},
  // Use project root directory
  pwd: Directory.current.parent.parent.uri.toFilePath(),
);

/// Normally, `dart pub get` will be run automatically when executing `dart test` and so on.
/// But there seems to be a bug currently.
/// Temporary workaround before https://github.com/dart-lang/sdk/issues/54160 is fixed.
Future<void> runPubGetIfNotRunYet(String package) async {
  final mode = kDartModeOfPackage[package]!;

  await _runPubGetIfNotRunYetRaw(package, mode);

  for (final extraPackage in [
    '$package/rust_builder/cargokit/build_tool',
    '$package/cargokit/build_tool',
  ]) {
    await _runPubGetIfNotRunYetRaw(extraPackage, DartMode.dart);
  }
}

Future<void> _runPubGetIfNotRunYetRaw(String package, DartMode mode) async {
  final dirPackage = '${exec.pwd}/$package';
  if ((await Directory(dirPackage).exists()) &&
      await shouldRunPubGetForTesting(dirPackage)) {
    await runPubGet(package, mode);
  }
}

Future<bool> shouldRunPubGetForTesting(String packageDirectoryPath) async {
  final packageDirectory = Directory(packageDirectoryPath);
  final dartTool = Directory('${packageDirectory.path}/.dart_tool');
  if (!await dartTool.exists()) return true;

  final packageConfig = File('${dartTool.path}/package_config.json');
  if (!await packageConfig.exists()) return true;

  final packageConfigJson = jsonDecode(await packageConfig.readAsString());
  if (packageConfigJson is! Map<String, Object?>) return true;

  final packages = packageConfigJson['packages'];
  if (packages is! List) return true;

  return packages.any(
    (package) =>
        package is Map<String, Object?> &&
        _isPackageConfigRootMissing(
          rootUriText: package['rootUri'],
          packageConfigDirectoryUri: packageConfig.parent.uri,
        ),
  );
}

bool _isPackageConfigRootMissing({
  required Object? rootUriText,
  required Uri packageConfigDirectoryUri,
}) {
  if (rootUriText is! String) return false;

  final rootUri = Uri.parse(rootUriText);
  if (rootUri.scheme.isNotEmpty && rootUri.scheme != 'file') return false;

  final resolvedRootUri = packageConfigDirectoryUri.resolveUri(rootUri);
  if (resolvedRootUri.scheme != 'file') return false;

  return !Directory.fromUri(resolvedRootUri).existsSync();
}

Future<void> runPubGet(String package, DartMode mode) async {
  final cmd = switch (mode) {
    DartMode.dart => 'dart',
    DartMode.flutter => 'flutter',
  };
  await exec('$cmd pub get', relativePwd: package);
}
