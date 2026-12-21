// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `primitive_misc_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene/calivene_for_generated.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/primitive_misc_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

// NOTE majority of tests are in `pseudo_manual/*`
Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call primitiveTypes', () async {
    expect(
      await primitiveTypesTwinRustAsync(
        myI32: 123,
        myI64: PlatformInt64Util.from(10000000000000),
        myF64: 12345678901234567890.123,
        myBool: true,
      ),
      42,
    );
  });

  test('dart call primitiveU32', () async {
    expect(await primitiveU32TwinRustAsync(myU32: 0xff112233), 0xfe112233);
  });
}
