import 'dart:convert';
import 'dart:io';
import 'dart:isolate';

import 'package:wasd/wasm.dart';

Map<String, dynamic> decodeYaml(String source, {String? path}) {
  final value = _decode(source, toml: false, path: path);
  if (value is! Map<String, dynamic>) {
    throw FormatException('${path ?? 'YAML'} must contain a mapping');
  }
  return value;
}

Map<String, dynamic> decodeToml(String source, {String? path}) =>
    _decode(source, toml: true, path: path) as Map<String, dynamic>;

Module _loadModule() {
  // Standalone AOT executables have no package resolver. Distribute the
  // module alongside the executable in that case.
  final uri =
      Isolate.resolvePackageUriSync(
        Uri.parse('package:calivene_config/calivene_config.wasm'),
      ) ??
      Platform.script.resolve('calivene_config.wasm');
  final bytes = File.fromUri(uri).readAsBytesSync();
  return Module(bytes.buffer);
}

final _module = _loadModule();
Instance? _instance;

Object? _decode(String source, {required bool toml, String? path}) {
  final label = path ?? (toml ? 'TOML' : 'YAML');
  const maxBytes = 4 * 1024 * 1024;
  if (source.length > maxBytes) {
    throw FormatException('$label exceeds the 4 MiB build configuration limit');
  }
  final input = utf8.encode(source);
  if (input.length > maxBytes) {
    throw FormatException('$label exceeds the 4 MiB build configuration limit');
  }
  final exports = (_instance ??= Instance(_module)).exports;
  int call(String name, List<int> args) =>
      (exports[name]!.ref as WasmFunction)(args) as int;
  final memory = exports['memory']!.ref as Memory;
  try {
    final address = call('prepare', [input.length]);
    memory.buffer.asUint8List(address, input.length).setAll(0, input);
    final size = call('decode', [toml ? 1 : 0]).toSigned(32);
    final result = call('result_ptr', const []);
    // Rust allocations can grow memory and invalidate the input view.
    final output = utf8.decode(memory.buffer.asUint8List(result, size.abs()));
    if (size < 0) throw FormatException('$label: $output');
    return jsonDecode(output);
  } on FormatException {
    rethrow;
  } catch (error) {
    // Traps can interrupt allocator bookkeeping. Discard the instance.
    _instance = null;
    throw FormatException('Cannot decode $label with NextJson: $error');
  }
}
