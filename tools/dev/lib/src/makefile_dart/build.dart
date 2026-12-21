import 'dart:ffi' show Abi;
import 'dart:io';

import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/makefile_dart/generate.dart';
import 'package:calivene_internal/src/makefile_dart/misc.dart';
import 'package:calivene_internal/src/makefile_dart/ohos_build.dart';
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';
import 'package:io/io.dart';
import 'package:path/path.dart' as path;

part 'build.g.dart';

List<Command<void>> createCommands() {
  return [
    SimpleConfigCommand(
      'build-flutter',
      buildFlutter,
      _$populateBuildFlutterConfigParser,
      _$parseBuildFlutterConfigResult,
    ),
  ];
}

enum BuildTarget {
  windows,
  macos,
  linux,
  androidAab,
  androidApk,
  ios,
  ohos,
  web,
  webWasm,
}

@CliOptions()
class BuildFlutterConfig {
  @CliOption(
    defaultsTo: 'examples/flutter_via_create',
    convert: convertConfigPackage,
  )
  final String package;
  final BuildTarget target;

  const BuildFlutterConfig({required this.package, required this.target});
}

Future<void> buildFlutter(BuildFlutterConfig config) async {
  final (arguments, artifactDirectory) = switch (config.target) {
    BuildTarget.windows => ('windows', windowsBuildBundlePath(Abi.current())),
    BuildTarget.macos => ('macos', 'build/macos/Build/Products/Release'),
    BuildTarget.linux => (
      'linux',
      linuxBuildBundlePathForTesting(
        machineArchitecture: currentMachineArchitectureForTesting(),
      ),
    ),
    BuildTarget.androidAab => ('appbundle', 'build/app/outputs/bundle/release'),
    BuildTarget.androidApk => ('apk', 'build/app/outputs/apk/release'),
    BuildTarget.ios => ('ipa --no-codesign', 'build/ios/archive'),
    BuildTarget.ohos => (null, 'build/ohos/hap'),
    BuildTarget.web => ('web', 'build/web'),
    BuildTarget.webWasm => ('web --wasm', 'build/web'),
  };

  if (config.target == BuildTarget.web ||
      config.target == BuildTarget.webWasm) {
    final rustPackage =
        kBuildWebPackageReplacer[config.package] ?? config.package;
    final webOutput = path.relative(
      path.join(config.package, 'web'),
      from: rustPackage,
    );
    await executeCaliveneCodegen(
      'build-web --release --output "$webOutput"',
      relativePwd: rustPackage,
      coverage: false,
      coverageName: 'BuildFlutterWeb',
    );
  }
  if (arguments == null) {
    await buildOhos(config.package);
  } else {
    await exec(
      'flutter build $arguments --verbose',
      relativePwd: config.package,
    );
  }

  final source = path.join(exec.pwd!, config.package, artifactDirectory);
  if (!await Directory(source).exists()) {
    throw StateError('Missing Flutter build output at $source');
  }
  final output = Directory(
    path.join(exec.pwd!, 'target', 'build_flutter_output'),
  );
  await output.parent.create(recursive: true);
  final staging = await output.parent.createTemp('build_flutter_staging_');
  try {
    await copyPath(source, staging.path);
    if (await output.exists()) await output.delete(recursive: true);
    await staging.rename(output.path);
  } finally {
    if (await staging.exists()) await staging.delete(recursive: true);
  }
}

String windowsBuildBundlePath(Abi abi) => switch (abi) {
  Abi.windowsX64 => 'build/windows/x64/runner/Release',
  Abi.windowsArm64 => 'build/windows/arm64/runner/Release',
  _ => throw UnsupportedError('Unsupported Windows ABI: $abi'),
};

String linuxBuildBundlePathForTesting({required String machineArchitecture}) =>
    'build/linux/${_linuxFlutterArchitecture(machineArchitecture)}/release/bundle';

String currentMachineArchitectureForTesting() {
  try {
    final result = Process.runSync('uname', ['-m']);
    if (result.exitCode != 0) {
      throw StateError(
        'Failed to detect machine architecture: ${result.stderr}',
      );
    }

    return (result.stdout as String).trim();
  } on ProcessException catch (error) {
    throw StateError(
      'Failed to run "uname" to detect machine architecture: ${error.message}',
    );
  }
}

String _linuxFlutterArchitecture(String machineArchitecture) =>
    switch (machineArchitecture) {
      'x86_64' || 'amd64' => 'x64',
      'aarch64' || 'arm64' => 'arm64',
      'riscv64' => 'riscv64',
      _ => throw UnsupportedError(
        'Unsupported Linux machine architecture: $machineArchitecture',
      ),
    };
