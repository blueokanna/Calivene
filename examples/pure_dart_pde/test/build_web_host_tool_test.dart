// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

@TestOn('vm')
import 'dart:io';

import 'package:calivene/src/cli/build_web/executor.dart';
import 'package:calivene/src/cli/run_command.dart';
import 'package:test/test.dart';

void main() {
  test(
    'build-web permits installing a host tool in the wasm-pack environment',
    () async {
      final temp = await Directory.systemTemp.createTemp('calivene_host_tool_');
      addTearDown(() => temp.delete(recursive: true));
      final source = Directory('${temp.path}/source');
      await Directory('${source.path}/src').create(recursive: true);
      await File('${source.path}/Cargo.toml').writeAsString('''
[package]
name = "calivene-host-tool"
version = "0.1.0"
edition = "2021"

[workspace]
''');
      await File('${source.path}/src/main.rs')
          .writeAsString('fn main() { println!("host-tool-ready"); }');

      var installed = false;
      await executeBuildWeb(
        BuildWebArgs(
          output: 'web',
          release: false,
          verbose: false,
          rustCrateDir: 'rust',
          cargoBuildArgs: const [],
          wasmBindgenArgs: const [],
          wasmPackRustupToolchain:
              Platform.environment['CALIVENE_WASM_TOOLCHAIN'] ??
              Platform.environment['RUSTUP_TOOLCHAIN'] ??
              'stable',
          wasmPackRustflags: null,
          dartCompileJsEntrypoint: null,
          dartCompileWasmEntrypoint: null,
        ),
        runCommandImpl:
            (
              command,
              arguments, {
              pwd,
              env,
              shell = true,
              silent = false,
              checkExitCode,
              printCommandInStderr = false,
              removedParentEnvKeys = const [],
              timeout,
            }) async {
              if (command == 'wasm-pack') {
                final result = await runCommand(
                  'cargo',
                  [
                    'install',
                    '--offline',
                    '--path',
                    source.path,
                    '--root',
                    temp.path,
                  ],
                  pwd: source.path,
                  env: env,
                  removedParentEnvKeys: removedParentEnvKeys,
                  timeout: const Duration(minutes: 1),
                );
                installed = true;
                return result;
              }
              if (arguments.contains('wasm-pack')) {
                return const RunCommandOutput(
                  stdout: '',
                  stderr: '',
                  exitCode: 0,
                );
              }
              return runCommand(command, arguments, pwd: pwd);
            },
      );

      expect(installed, isTrue);
      final executable = Platform.isWindows
          ? 'calivene-host-tool.exe'
          : 'calivene-host-tool';
      final output = await runCommand('${temp.path}/bin/$executable', []);
      expect(output.stdout.trim(), 'host-tool-ready');
    },
    timeout: const Timeout(Duration(minutes: 2)),
  );
}
