// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `optional_primitive_misc_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene/calivene_for_generated.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/optional_primitive_misc_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call optional primitiveTypes', () async {
    expect(
      await primitiveOptionalTypesTwinRustAsync(
        myI32: null,
        myI64: null,
        myF64: null,
        myBool: null,
      ),
      0,
    );
    expect(
      await primitiveOptionalTypesTwinRustAsync(
        myI32: 0,
        myI64: PlatformInt64Util.from(0),
        myF64: 0,
        myBool: false,
      ),
      4,
    );
    expect(
      await primitiveOptionalTypesTwinRustAsync(
        myI32: 123,
        myI64: PlatformInt64Util.from(123),
        myF64: 123,
        myBool: true,
      ),
      4,
    );
  });
}
