import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';
import 'package:calivene/src/cli/build_web/executor.dart';
import 'package:meta/meta.dart';
import 'package:path/path.dart' as path;

part 'entrypoint.g.dart';

/// {@macro calivene.cli}
class BuildWebCommand extends _$ConfigCommand<void> {
  @override
  String get name => 'build-web';

  @override
  String get description => 'Build for web platform';

  @override
  Future<void> run() async {
    await executeBuildWeb(parseBuildWebConfigToArgs(_options));
  }
}

/// {@template calivene.cli}
/// This is mainly used for cli, not for direct function call.
/// {@endtemplate}
@CliOptions(createCommand: true)
class Config {
  /// {@macro calivene.cli}
  @CliOption(help: 'Root folder of dart package')
  late String? dartRoot;

  /// {@macro calivene.cli}
  @CliOption(
    abbr: 'c',
    help: 'Directory of the rust package',
    defaultsTo: 'rust',
  )
  late String rustRoot;

  /// {@macro calivene.cli}
  @CliOption(abbr: 'o', help: 'Output path', valueHelp: 'PKG')
  late String? output;

  /// {@macro calivene.cli}
  @CliOption(help: 'Compile in release mode', negatable: false)
  late bool release;

  /// {@macro calivene.cli}
  @CliOption(abbr: 'v', help: 'Display more verbose information')
  late bool verbose;

  /// {@macro calivene.cli}
  @CliOption(help: 'Arguments passed to cargo-build')
  late List<String> cargoBuildArgs;

  /// {@macro calivene.cli}
  @CliOption(help: 'Arguments passed to wasm-bindgen')
  late List<String> wasmBindgenArgs;

  /// {@macro calivene.cli}
  @CliOption(
    help:
        'Override RUSTUP_TOOLCHAIN environment variable when running wasm-pack',
  )
  late String? wasmPackRustupToolchain;

  /// {@macro calivene.cli}
  @CliOption(
    help:
        'Override WebAssembly target Rust compiler flags when running wasm-pack',
  )
  late String? wasmPackRustflags;

  /// {@macro calivene.cli}
  @CliOption(
    help:
        'If specified, compile Dart into JavaScript and use this option as entrypoint',
  )
  late String? dartCompileJsEntrypoint;

  /// {@macro calivene.cli}
  @CliOption(
    help:
        'If specified, compile Dart into WebAssembly and use this option as entrypoint',
  )
  late String? dartCompileWasmEntrypoint;

  /// {@macro calivene.cli}
  @CliOption(
    help:
        'Do not automatically install missing tools (wasm-pack, wasm-bindgen-cli)',
    negatable: false,
  )
  late bool skipToolInstall;

  // migrate to `wasmPackArgs`
  // /// {@macro calivene.cli}
  // @CliOption(
  //   help: 'A comma-separated list of features to pass to `cargo build`.',
  // )
  // late String? features;
  //
  // /// {@macro calivene.cli}
  // @CliOption(
  //   help: 'Whether to disable all features, useful with --features',
  //   negatable: false,
  // )
  // late bool noDefaultFeatures;

  // migrate to `wasmPackArgs`
  // /// {@macro calivene.cli}
  // @CliOption(
  //   help: 'Enable the weak references proposal\n'
  //       'Requires wasm-bindgen in path',
  // )
  // late bool weakRefs;
  //
  // /// {@macro calivene.cli}
  // @CliOption(
  //   help: 'Enable the reference types proposal\n'
  //       'Requires wasm-bindgen in path',
  // )
  // late bool referenceTypes;
}

/// Converts parsed CLI configuration to executor arguments.
@visibleForTesting
BuildWebArgs parseBuildWebConfigToArgs(Config config) {
  return BuildWebArgs(
    output: config.output ?? _fallbackOutput(dartRoot: config.dartRoot ?? '.'),
    release: config.release,
    verbose: config.verbose,
    rustCrateDir: config.rustRoot,
    cargoBuildArgs: config.cargoBuildArgs,
    wasmBindgenArgs: config.wasmBindgenArgs,
    wasmPackRustupToolchain: config.wasmPackRustupToolchain,
    wasmPackRustflags: config.wasmPackRustflags,
    dartCompileJsEntrypoint: config.dartCompileJsEntrypoint,
    dartCompileWasmEntrypoint: config.dartCompileWasmEntrypoint,
    skipToolInstall: config.skipToolInstall,
  );
}

String _fallbackOutput({required String dartRoot}) =>
    path.join(dartRoot, 'web');
