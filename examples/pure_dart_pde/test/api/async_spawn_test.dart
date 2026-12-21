// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

import 'package:calivene_example_pure_dart_pde/src/rust/api/async_spawn.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call simpleUseAsyncSpawn', () async {
    expect(await simpleUseAsyncSpawn(arg: 'a'), 'aa');
  });

  test('dart call simpleUseAsyncSpawnBlocking', () async {
    expect(await simpleUseAsyncSpawnBlocking(arg: 'a'), 'aa');
  });

  test('dart call simpleUseAsyncSpawnLocal', () async {
    expect(await simpleUseAsyncSpawnLocal(arg: 'a').first, 'aa');
  });
}
