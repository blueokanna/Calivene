// This is copied from Cargokit (which is the official way to use it currently)
// Details: https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/integrate/02-builtin.md

import 'dart:convert';
import 'dart:io';

final _dart = Platform.resolvedExecutable;
final _tool = Directory.fromUri(Platform.script.resolve('build_tool/'));
final _runner = File(Platform.isWindows ? 'bin/runner.exe' : 'bin/runner');
final _kernel = File('bin/runner.dill');
final _module = File('bin/calivene_config.wasm');

Future<void> main(List<String> args) async {
  final temp = Platform.environment['CARGOKIT_TOOL_TEMP_DIR'];
  if (temp == null || temp.isEmpty) {
    throw StateError('CARGOKIT_TOOL_TEMP_DIR is required');
  }
  Directory.current = Directory(temp)..createSync(recursive: true);
  final lock = File('.runner.lock').openSync(mode: FileMode.append);
  late final File runner;
  try {
    lock.lockSync(FileLock.blockingExclusive);
    runner = await _prepare();
  } finally {
    lock.closeSync();
  }
  exitCode = runner == _runner
      ? await _run(runner.absolute.path, args)
      : await _run(_dart, [runner.path, ...args]);
}

// Only the tool and its SDK are cached. Each invocation reads the project's
// manifest, build flags and precompiled binary settings from disk.
String _inputs() {
  final files = [
    File.fromUri(_tool.uri.resolve('pubspec.yaml')),
    File.fromUri(_tool.uri.resolve('calivene_config/pubspec.yaml')),
  ];
  for (final name in ['lib/', 'calivene_config/lib/']) {
    final dir = Directory.fromUri(_tool.uri.resolve(name));
    for (final file in dir.listSync(recursive: true, followLinks: false)) {
      if (file is File &&
          (file.path.endsWith('.dart') || file.path.endsWith('.wasm'))) {
        files.add(file);
      }
    }
  }
  files.sort((a, b) => a.path.compareTo(b.path));
  final inputs = <Object>[_dart, Platform.version, _tool.path];
  for (final file in [File.fromUri(Platform.script), ...files]) {
    final stat = file.statSync();
    inputs.add([file.path, stat.modified.microsecondsSinceEpoch, stat.size]);
  }
  return jsonEncode(inputs);
}

Future<File> _prepare() async {
  final marker = File('.runner.inputs');
  final inputs = _inputs();
  if (marker.existsSync() && marker.readAsStringSync() == inputs) {
    if (_runner.existsSync() && _module.existsSync()) return _runner;
    if (_kernel.existsSync()) return _kernel;
  }
  if (marker.existsSync()) marker.deleteSync();
  for (final file in [_runner, _kernel]) {
    if (file.existsSync()) file.deleteSync();
  }
  _runner.parent.createSync(recursive: true);
  File('pubspec.yaml').writeAsStringSync('''
name: build_tool_runner
publish_to: none
environment:
  sdk: ^3.11.0
dependencies:
  build_tool:
    path: ${jsonEncode(_tool.path)}
''');
  const entry = 'bin/build_tool_runner.dart';
  File(entry).writeAsStringSync('''
import 'package:build_tool/build_tool.dart' as tool;
Future<void> main(List<String> args) => tool.runMain(args);
''');
  await _require(['pub', 'get']);
<<<<<<< HEAD
  final status =
      await _run(_dart, ['compile', 'exe', entry, '-o', _runner.path]);
=======
  final status = await _run(_dart, [
    'compile',
    'exe',
    entry,
    '-o',
    _runner.path,
  ]);
>>>>>>> 78158d4b119426ff0cd964b929a59442950173f6
  if (status == 0) {
    File.fromUri(_tool.uri.resolve('calivene_config/lib/calivene_config.wasm'))
        .copySync(_module.path);
  } else {
    if (_runner.existsSync()) _runner.deleteSync();
    stderr.writeln('AOT compilation failed. Using the Dart kernel runner.');
    await _require(['compile', 'kernel', entry, '-o', _kernel.path]);
  }
  marker.writeAsStringSync(inputs);
  return status == 0 ? _runner : _kernel;
}

Future<void> _require(List<String> args) async {
  final status = await _run(_dart, args);
  if (status != 0)
    throw ProcessException(_dart, args, 'CargoKit bootstrap failed', status);
}

Future<int> _run(String executable, List<String> args) async {
<<<<<<< HEAD
  final process = await Process.start(executable, args,
      mode: ProcessStartMode.inheritStdio);
=======
  final process = await Process.start(
    executable,
    args,
    mode: ProcessStartMode.inheritStdio,
  );
>>>>>>> 78158d4b119426ff0cd964b929a59442950173f6
  return process.exitCode;
}
