// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `external_type_in_crate_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/external_type_in_crate_twin_rust_async_sse.dart';
import 'package:calivene_example_pure_dart/src/rust/auxiliary/sample_types.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call useImportedStruct()', () async {
    expect(
      await useImportedStructTwinRustAsyncSse(
        myStruct: MyStruct(content: false),
      ),
      false,
    );
    expect(
      await useImportedStructTwinRustAsyncSse(
        myStruct: MyStruct(content: true),
      ),
      true,
    );
  });

  test('dart call useImportedEnum()', () async {
    expect(await useImportedEnumTwinRustAsyncSse(myEnum: MyEnum.false_), false);
    expect(await useImportedEnumTwinRustAsyncSse(myEnum: MyEnum.true_), true);
  });

  test('resolve module for old module system', () async {
    final o = await callOldModuleSystemTwinRustAsyncSse();
    expect(o.field, 2);
  });

  test('resolve module for new module system', () async {
    final n = await callNewModuleSystemTwinRustAsyncSse();
    expect(n.field, 1);
  });
}
