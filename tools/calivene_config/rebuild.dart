import 'dart:convert';
import 'dart:io';

const _wasm = 'calivene_config.wasm';

void main(List<String> args) {
  final check = args.length == 1 && args.single == '--check';
  if (!check && args.isNotEmpty) {
    stderr.writeln('Usage: dart tools/calivene_config/rebuild.dart [--check]');
    exit(64);
  }
  final package = Platform.script.resolve('./');
  final root = Directory.fromUri(package.resolve('../../'));
  final files = Process.runSync('git', [
    'ls-files',
    '--',
    '*/cargokit/build_tool/pubspec.yaml',
  ], workingDirectory: root.path);
  if (files.exitCode != 0) throw StateError(files.stderr.toString());
  final paths = const LineSplitter().convert(files.stdout as String);
  if (paths.isEmpty) throw StateError('No CargoKit packages found');
  if (!check) _build(package);

  for (final name in [
    'pubspec.yaml',
    'lib/calivene_config.dart',
    'lib/$_wasm',
  ]) {
    final source = File.fromUri(package.resolve(name)).readAsBytesSync();
    for (final path in paths) {
      final tool = root.uri.resolve(path);
      final target = File.fromUri(tool.resolve('calivene_config/$name'));
      if (target.existsSync() && _equal(source, target.readAsBytesSync()))
        continue;
      if (check) {
        stderr.writeln('Out of date: ${target.path}');
        exitCode = 1;
      } else {
        target.parent.createSync(recursive: true);
        target.writeAsBytesSync(source);
      }
    }
  }
  stdout.writeln('Checked ${paths.length} CargoKit packages');
}

bool _equal(List<int> a, List<int> b) {
  if (a.length != b.length) return false;
  for (var i = 0; i < a.length; i++) {
    if (a[i] != b[i]) return false;
  }
  return true;
}

void _build(Uri package) {
  final rust = Directory.fromUri(package.resolve('rust/'));
  final env = Platform.environment;
  final home = env[Platform.isWindows ? 'USERPROFILE' : 'HOME'];
  final cargo = env['CARGO_HOME'] ?? '$home${Platform.pathSeparator}.cargo';
  final flags = [
    '-Clink-arg=--max-memory=67108864',
    '--remap-path-prefix=$cargo=cargo',
    '--remap-path-prefix=${Directory.fromUri(package.resolve('../../')).path}=calivene/',
  ];
  final build = Process.runSync(
    'cargo',
    [
      '+1.88.0',
      'build',
      '--locked',
      '--release',
      '--target',
      'wasm32-unknown-unknown',
      '--target-dir',
      'target',
    ],
    workingDirectory: rust.path,
    environment: {'CARGO_ENCODED_RUSTFLAGS': flags.join('\x1f')},
  );
  stderr.write(build.stderr);
  if (build.exitCode != 0) exit(build.exitCode);
  File.fromUri(
    rust.uri.resolve('target/wasm32-unknown-unknown/release/$_wasm'),
  ).copySync(File.fromUri(package.resolve('lib/$_wasm')).path);
}
