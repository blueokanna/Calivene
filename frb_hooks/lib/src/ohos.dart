part of 'native_assets_builder.dart';

/// Whether Flutter requested an OHOS code asset, including the Linux alias
/// used by the OHOS Flutter 3.41 fork with the OpenHarmony SDK compiler.
bool isOhosBuild(BuildInput input) {
  if (!input.config.buildCodeAssets) return false;
  // Hosted code_assets cannot decode OS.ohos yet. Read only this field raw.
  final config = input.config.json;
  if (config case {'extensions': {'code_assets': {'target_os': final os}}}) {
    if (os == 'ohos') return true;
    if (os == 'linux') {
      final compiler = input.config.code.cCompiler?.compiler;
      if (compiler == null) return false;
      final sdk = compiler.resolve('../../');
      return RegExp(
            r'/openharmony/native/llvm/bin/clang(?:\.exe)?$',
            caseSensitive: false,
          ).hasMatch(compiler.path) ||
          ['aarch64', 'x86_64'].any(
            (arch) => Directory.fromUri(
              sdk.resolve('sysroot/usr/lib/$arch-linux-ohos/'),
            ).existsSync(),
          );
    }
  }
  return false;
}

extension on CaliveneNativeAssetsBuilder {
  Future<void> _buildOhos(
    BuildInput input,
    BuildOutputBuilder output,
    Logger? logger,
  ) async {
    final code = input.config.code;
    final arch = switch (code.targetArchitecture) {
      Architecture.arm64 => 'aarch64',
      Architecture.x64 => 'x86_64',
      final other => throw UnsupportedError(
        'Unsupported OHOS architecture $other. Use arm64 or x64.',
      ),
    };
    if (code.linkModePreference == LinkModePreference.static) {
      throw UnsupportedError('OHOS requires a bundled dynamic library.');
    }
    final triple = '$arch-unknown-linux-ohos';
    final env = {...Platform.environment, ...extraCargoEnvironmentVariables};
    final home = env['NIX_FRB_OHOS_SDK_HOME'] ?? env['OHOS_SDK_HOME'];
    final sdk =
        code.cCompiler?.compiler.resolve('../../') ??
        (home == null || home.trim().isEmpty
            ? null
            : Directory(home).absolute.uri);
    if (sdk == null) {
      throw StateError(
        'Set NIX_FRB_OHOS_SDK_HOME to the OHOS SDK native directory or use CargoKit.',
      );
    }
    final environment = _ohosEnvironment(sdk, triple, '$arch-linux-ohos', env);
    final crate = Directory.fromUri(input.packageRoot.resolve('$cratePath/'));
    final manifest = File.fromUri(crate.uri.resolve('Cargo.toml'));
    if (!manifest.existsSync()) {
      throw StateError('Missing Cargo manifest at ${manifest.path}');
    }
    final args = [
      'build',
      '--lib',
      '--message-format=json-render-diagnostics',
      if (buildMode == CaliveneBuildMode.release) '--release',
      '--target',
      triple,
      '--target-dir',
      input.outputDirectory.resolve('target/').toFilePath(),
      if (!enableDefaultFeatures) '--no-default-features',
      if (features.isNotEmpty) ...['--features', features.join(',')],
      ...extraCargoBuildArgs,
    ];
    logger?.info('Building ${manifest.path} for $triple');
    final result = await Process.run(
      'cargo',
      args,
      workingDirectory: crate.path,
      environment: {
        if (env['NIX_FRB_RUSTUP_TOOLCHAIN'] case final toolchain?)
          'RUSTUP_TOOLCHAIN': toolchain,
        ...extraCargoEnvironmentVariables,
        ...environment,
      },
      stdoutEncoding: utf8,
      stderrEncoding: utf8,
    );
    if (result.exitCode != 0) {
      throw ProcessException(
        'cargo',
        args,
        '${result.stderr}',
        result.exitCode,
      );
    }
    final library = _ohosLibrary(result.stdout as String, manifest);
    output.dependencies.addAll([crate.uri, library.uri]);
    for (final routing in assetRouting) {
      output.assets.code.add(
        CodeAsset(
          package: input.packageName,
          name: assetName,
          linkMode: DynamicLoadingBundled(),
          file: library.uri,
        ),
        routing: routing,
      );
    }
  }
}

Map<String, String> _ohosEnvironment(
  Uri sdk,
  String triple,
  String clangTarget,
  Map<String, String> env,
) {
  final exe = Platform.isWindows ? '.exe' : '';
  String tool(String name) => sdk.resolve('llvm/bin/$name$exe').toFilePath();
  final sysroot = Directory.fromUri(sdk.resolve('sysroot/'));
  for (final entry in [
    sysroot,
    File(tool('clang')),
    File(tool('clang++')),
    File(tool('llvm-ar')),
  ]) {
    if (!entry.existsSync()) {
      throw StateError(
        'Missing OHOS SDK component ${entry.path}. Check the SDK native directory.',
      );
    }
  }
  final prefix = 'CARGO_TARGET_${triple.toUpperCase().replaceAll('-', '_')}';
  const separator = '\u001f';
  final flags =
      env['CARGO_ENCODED_RUSTFLAGS']?.split(separator) ??
      (env['RUSTFLAGS'] ?? env['${prefix}_RUSTFLAGS'] ?? '').split(
        RegExp(r'\s+'),
      );
  return {
    '${prefix}_LINKER': tool('clang'),
    'CARGO_ENCODED_RUSTFLAGS': [
      ...flags.where((arg) => arg.isNotEmpty),
      '-Clink-arg=--target=$clangTarget',
      '-Clink-arg=-fuse-ld=lld',
      '-Clink-arg=--sysroot=${sysroot.path}',
    ].join(separator),
    'CC_$triple': tool('clang'),
    'CXX_$triple': tool('clang++'),
    'AR_$triple': tool('llvm-ar'),
  };
}

File _ohosLibrary(String stdout, File manifest) {
  for (final line in const LineSplitter().convert(stdout)) {
    if (jsonDecode(line) case {
      'reason': 'compiler-artifact',
      'manifest_path': final String path,
      'target': {'crate_types': final List<Object?> types},
      'filenames': final List<Object?> files,
    }) {
      if (!types.contains('cdylib') ||
          !FileSystemEntity.identicalSync(path, manifest.path)) {
        continue;
      }
      for (final file in files.whereType<String>()) {
        if (file.endsWith('.so') && File(file).existsSync()) return File(file);
      }
    }
  }
  throw StateError(
    'Cargo did not produce an OHOS .so for ${manifest.path}. Include cdylib in [lib].crate-type.',
  );
}
