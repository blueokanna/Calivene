// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `uuid_type_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/uuid_type_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';
import 'package:uuid/uuid.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('Uuid', () async {
    final uuid = Uuid();
    final id = uuid.v4obj();
    final output = await handleUuidTwinRustAsync(id: id);
    expect(id, output);
  });

  test('Vec<Uuid>', () async {
    final uuid = Uuid();
    final ids = List<UuidValue>.from([
      uuid.v4obj(),
      uuid.v1obj(),
      uuid.v4obj(),
    ]);
    final outputs = await handleUuidsTwinRustAsync(ids: ids);
    expect(ids, outputs);
  });

  test('nested uuid types', () async {
    final uuid = Uuid();
    final id = uuid.v4obj();
    // final ids =
    //     List<UuidValue>.from([uuid.v4obj(), uuid.v1obj(), uuid.v4obj()]);
    final wrapper = FeatureUuidTwinRustAsync(one: id);
    final outputs = await handleNestedUuidsTwinRustAsync(ids: wrapper);
    expect(wrapper.one, outputs.one);
    // expect(wrapper.many, outputs.many);
  });
}
