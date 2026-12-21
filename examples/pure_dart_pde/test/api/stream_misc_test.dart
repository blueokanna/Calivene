// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sync sse", "rustAsync sse"]}

import 'package:calivene_example_pure_dart_pde/src/rust/api/stream_misc.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call funcStreamRealisticTwinNormal', () async {
    final stream = funcStreamRealisticTwinNormal(arg: 'hello');
    var cnt = 0;
    await for (final value in stream) {
      print("output from func_stream's stream: $value");
      cnt++;
    }
    expect(cnt, 10);
  });

  test('streamSinkDartAsyncTwinNormal', () async {
    final stream = await streamSinkDartAsyncTwinNormal();
    expect(await stream.toList(), [100]);
  });
}
