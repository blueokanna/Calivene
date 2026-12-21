import 'structs.dart';

const _githubHostedDesktopImages = [
  'windows-2025',
  'macos-15-intel',
  'ubuntu-24.04',
];

const _exampleDartPackages = [
  'examples--dart_minimal',
  'examples--pure_dart',
  'examples--pure_dart_pde',
];

const _kDartSanitizers = ['asan', 'msan', 'lsan', 'tsan'];

const _flutterNativePackages = [
  'examples--flutter_via_create',
  'examples--flutter_via_create_native_assets',
  'examples--flutter_package--example',
  'examples--flutter_package_native_assets--example',
  'examples--rust_ui_counter--ui',
  'examples--rust_ui_todo_list--ui',
];

final kCiJobs = [
  const CiJob('security_audit'),
  const CiJob('deploy_website'),
  const CiJob('lint_rust_primary'),
  const CiJob('lint_dart_primary'),
  const CiJob('lint_rust_feature_flag'),
  CiJob(
    'generate_run_calivene_codegen_command_generate',
    matrix: CiMatrix([
      for (final image in _githubHostedDesktopImages)
        for (final package in [
          'examples--dart_minimal',
          'examples--pure_dart',
          'examples--pure_dart_pde',
          'examples--dart_build_rs',
          'examples--deliberate_bad',
          'examples--integrate_third_party',
          'examples--flutter_via_create',
          'examples--flutter_via_integrate',
          'examples--flutter_package',
          'examples--flutter_via_create_native_assets',
          'examples--flutter_via_integrate_native_assets',
          'examples--flutter_package_native_assets',
          'examples--rust_ui_counter--ui',
          'examples--rust_ui_todo_list--ui',
        ])
          if (!_isExcludedGenerateCommandGenerate(
            image: image,
            package: package,
          ))
            {'image': image, 'package': package},
    ]),
  ),
  const CiJob('generate_run_calivene_codegen_command_generate_from_scratch'),
  CiJob(
    'generate_run_calivene_codegen_command_integrate',
    matrix: CiMatrix([
      for (final image in ['macos-15-intel', 'windows-2025', 'ubuntu-24.04'])
        for (final package in [
          'examples--flutter_via_create',
          'examples--flutter_via_integrate',
          'examples--flutter_package',
          'examples--flutter_via_create_native_assets',
          'examples--flutter_via_integrate_native_assets',
          'examples--flutter_package_native_assets',
        ])
          {'image': image, 'package': package, 'platforms': 'default'},
      {
        'image': 'ubuntu-24.04',
        'package': 'examples--flutter_via_create',
        'platforms': 'ohos',
      },
    ]),
  ),
  const CiJob('generate_apple_scaffold'),
  const CiJob('generate_internal'),
  CiJob(
    'bench_dart_native',
    matrix: CiMatrix([
      for (final image in _githubHostedDesktopImages) {'image': image},
    ]),
  ),
  const CiJob('bench_upload'),
  CiJob(
    'build_flutter',
    matrix: CiMatrix([
      for (final info in [
        for (final package in [
          'examples--flutter_via_create',
          'examples--flutter_via_create_native_assets',
        ])
          for (final target in [
            {'image': 'windows-2025', 'target': 'windows'},
            {'image': 'windows-11-arm', 'target': 'windows'},
            {'image': 'macos-15-intel', 'target': 'macos'},
            {'image': 'ubuntu-latest', 'target': 'linux'},
            {'image': 'ubuntu-latest', 'target': 'android-aab'},
            {'image': 'ubuntu-latest', 'target': 'android-apk'},
            {'image': 'macos-15-intel', 'target': 'ios'},
          ])
            {
              ...target,
              'package': package,
              'package_path': package.replaceAll('--', '/'),
            },
        {
          'image': 'ubuntu-latest',
          'target': 'ohos',
          'package': 'examples--flutter_via_create',
          'package_path': 'examples/flutter_via_create',
        },
        {
          'image': 'ubuntu-latest',
          'target': 'ohos',
          'package': 'examples--flutter_via_integrate',
          'package_path': 'examples/flutter_via_integrate',
          'prepare_ohos_package': 'examples--flutter_via_integrate',
        },
      ])
        {'info': info},
    ]),
  ),
  const CiJob('test_build_runner_preservation'),
  CiJob(
    'test_mimic_quickstart',
    matrix: CiMatrix([
      for (final image in ['windows-2025', 'macos-15-intel', 'ubuntu-latest'])
        for (final integrationBackend in ['cargokit', 'native-assets'])
          if (!(image == 'macos-15-intel' &&
              integrationBackend == 'native-assets'))
            {'image': image, 'integration_backend': integrationBackend},
    ]),
  ),
  CiJob(
    'test_rust',
    matrix: CiMatrix([
      for (final info in [
        {'image': 'macos-15-intel', 'version': ''},
        {'image': 'windows-2025', 'version': ''},
        {'image': 'ubuntu-latest', 'version': ''},
        {'image': 'ubuntu-latest', 'version': 'nightly'},
        {'image': 'ubuntu-latest', 'version': '1.88.0'},
      ])
        {'info': info},
    ]),
  ),
  CiJob(
    'test_dart_native',
    matrix: CiMatrix([
      for (final image in _githubHostedDesktopImages)
        for (final package in [
          'dart',
          'tools--dev',
          ..._exampleDartPackages,
          'examples--dart_build_rs',
        ])
          if (!_isExcludedTestDartNative(image: image, package: package))
            {'image': image, 'package': package},
    ]),
  ),
  const CiJob(
    'test_dart_minimum',
    matrix: CiMatrix([
      {'package': 'dart', 'dart': '3.10.0'},
    ]),
  ),
  const CiJob(
    'test_flutter_minimum',
    matrix: CiMatrix([
      {'package': 'examples/flutter_via_create', 'flutter': '3.41.0'},
      {
        'package': 'examples/flutter_via_create_native_assets',
        'flutter': '3.47.0',
      },
    ]),
  ),
  CiJob(
    'test_dart_web',
    matrix: CiMatrix([
      for (final package in ['dart', ..._exampleDartPackages])
        for (final wasm in [false, true]) {'package': package, 'wasm': wasm},
    ]),
  ),
  CiJob(
    'test_dart_valgrind',
    matrix: CiMatrix([
      for (final package in _exampleDartPackages) {'package': package},
    ]),
  ),
  CiJob(
    'test_dart_sanitizer',
    matrix: CiMatrix([
      for (final sanitizer in _kDartSanitizers)
        for (final package in _exampleDartPackages)
          {'sanitizer': sanitizer, 'package': package},
      for (final sanitizer in _kDartSanitizers)
        {'sanitizer': sanitizer, 'package': 'examples--deliberate_bad'},
    ]),
  ),
  CiJob(
    'test_flutter_native_android',
    matrix: CiMatrix([
      for (final package in _flutterNativePackages)
        {'package': package, 'device': 'pixel', 'api-level': 35},
    ]),
  ),
  CiJob(
    'test_flutter_native_ios',
    matrix: CiMatrix([
      for (final package in _flutterNativePackages)
        {'package': package, 'device': 'iPhone 17 Pro Max Simulator (26.5)'},
    ]),
  ),
  CiJob(
    'test_flutter_native_desktop',
    matrix: CiMatrix([
      for (final info in [
        for (final package in _flutterNativePackages)
          ..._flutterDesktopPackageEntries(package),
        ..._linuxFlutterDesktopPackageEntries([
          'examples--flutter_via_integrate',
          'examples--flutter_via_integrate_native_assets',
          'examples--gallery',
          'examples--integrate_third_party',
        ]),
      ])
        {'info': info},
    ]),
  ),
  CiJob(
    'test_flutter_web',
    matrix: CiMatrix([
      for (final package in [
        'examples--flutter_via_create',
        'examples--flutter_via_create_native_assets',
        'examples--gallery',
      ])
        for (final wasm in [false, true]) {'package': package, 'wasm': wasm},
    ]),
  ),
  CiJob(
    'test_flutter_quickstart_smoke',
    matrix: CiMatrix([
      for (final info in [
        for (final package in [
          'examples--flutter_via_create',
          'examples--flutter_via_create_native_assets',
        ])
          ..._quickstartSmokeEntries(package),
      ])
        {'info': info},
    ]),
  ),
  const CiJob('misc_codecov'),
];

bool _isExcludedGenerateCommandGenerate({
  required String image,
  required String package,
}) =>
    (image == 'windows-2025' || image == 'macos-15-intel') &&
    {
      'examples--deliberate_bad',
      'examples--integrate_third_party',
      'examples--flutter_via_integrate',
      'examples--flutter_via_integrate_native_assets',
    }.contains(package);

bool _isExcludedTestDartNative({
  required String image,
  required String package,
}) =>
    (image == 'windows-2025' || image == 'macos-15-intel') &&
    package == 'tools--dev';

List<Map<String, Object?>> _flutterDesktopPackageEntries(String package) => [
  {'image': 'windows-2025', 'platform': 'windows', 'package': package},
  {'image': 'macos-15-intel', 'platform': 'macos', 'package': package},
  {'image': 'ubuntu-latest', 'platform': 'linux', 'package': package},
];

List<Map<String, Object?>> _linuxFlutterDesktopPackageEntries(
  List<String> packages,
) => [
  for (final package in packages)
    {'image': 'ubuntu-latest', 'platform': 'linux', 'package': package},
];

List<Map<String, Object?>> _quickstartSmokeEntries(String package) {
  final packagePath = package.replaceAll('--', '/');
  return [
    {
      'image': 'ubuntu-latest',
      'platform': 'web',
      'target': 'web',
      'device': 'chrome',
      'package': package,
      'package_path': packagePath,
    },
    {
      'image': 'ubuntu-latest',
      'platform': 'android',
      'target': 'android',
      'device': 'pixel',
      'api-level': 35,
      'package': package,
      'package_path': packagePath,
    },
    {
      'image': 'macos-latest',
      'platform': 'ios',
      'target': 'ios',
      'device': 'iPhone 17 Pro Max Simulator (26.5)',
      'package': package,
      'package_path': packagePath,
    },
    {
      'image': 'ubuntu-latest',
      'platform': 'linux',
      'target': 'desktop',
      'device': 'linux',
      'package': package,
      'package_path': packagePath,
    },
    if (package == 'examples--flutter_via_create')
      {
        'image': 'ubuntu-latest',
        'platform': 'nixos',
        'target': 'desktop',
        'device': 'linux',
        'package': package,
        'package_path': packagePath,
      },
    {
      // Homebrew builds no bottles for Intel macOS, and the OCR tools this
      // target installs through it fail to compile from source there.
      'image': 'macos-15',
      'platform': 'macos',
      'target': 'desktop',
      'device': 'macos',
      'package': package,
      'package_path': packagePath,
    },
    {
      'image': 'windows-2025',
      'platform': 'windows',
      'target': 'desktop',
      'device': 'windows',
      'package': package,
      'package_path': packagePath,
    },
  ];
}
