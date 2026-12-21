// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `dart_dynamic_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sse", "sync sse", "rustAsync sse"], "skipPde": true}

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/dart_dynamic_twin_rust_async.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call return_dart_dynamic', () async {
    final data = await returnDartDynamicTwinRustAsync();
    expect(data, ['foo']);
  });
}
