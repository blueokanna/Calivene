// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `external_type_in_crate_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/external_type_in_crate_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/auxiliary/sample_types.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call useImportedStruct()', () async {
    expect(
      await useImportedStructTwinRustAsync(myStruct: MyStruct(content: false)),
      false,
    );
    expect(
      await useImportedStructTwinRustAsync(myStruct: MyStruct(content: true)),
      true,
    );
  });

  test('dart call useImportedEnum()', () async {
    expect(await useImportedEnumTwinRustAsync(myEnum: MyEnum.false_), false);
    expect(await useImportedEnumTwinRustAsync(myEnum: MyEnum.true_), true);
  });

  test('resolve module for old module system', () async {
    final o = await callOldModuleSystemTwinRustAsync();
    expect(o.field, 2);
  });

  test('resolve module for new module system', () async {
    final n = await callNewModuleSystemTwinRustAsync();
    expect(n.field, 1);
  });
}
