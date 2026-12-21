// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `tuple_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/tuple_twin_rust_async_sse.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test("dart call tuples", () async {
    expect(await testTupleTwinRustAsyncSse(), ('John', 0));
    expect(await testTupleTwinRustAsyncSse(value: ('Bob', 42)), (
      'Hello Bob',
      43,
    ));
  });

  test("dart call optional f32 tuple returns record", () async {
    expect(await returnOptionalF32TupleTwinRustAsyncSse(), (1.25, 2.5));
  });
}
