// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `tuple_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/tuple_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test("dart call tuples", () async {
    expect(await testTupleTwinRustAsync(), ('John', 0));
    expect(await testTupleTwinRustAsync(value: ('Bob', 42)), ('Hello Bob', 43));
  });

  test("dart call optional f32 tuple returns record", () async {
    expect(await returnOptionalF32TupleTwinRustAsync(), (1.25, 2.5));
  });
}
