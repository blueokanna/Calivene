// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `simple_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/simple_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call simpleAdder', () async {
    expect(await simpleAdderTwinRustAsync(a: 42, b: 100), 142);
  });
}
