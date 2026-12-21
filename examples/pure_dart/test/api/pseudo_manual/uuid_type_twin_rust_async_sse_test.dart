// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `uuid_type_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/uuid_type_twin_rust_async_sse.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';
import 'package:uuid/uuid.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('Uuid', () async {
    final uuid = Uuid();
    final id = uuid.v4obj();
    final output = await handleUuidTwinRustAsyncSse(id: id);
    expect(id, output);
  });

  test('Vec<Uuid>', () async {
    final uuid = Uuid();
    final ids = List<UuidValue>.from([
      uuid.v4obj(),
      uuid.v1obj(),
      uuid.v4obj(),
    ]);
    final outputs = await handleUuidsTwinRustAsyncSse(ids: ids);
    expect(ids, outputs);
  });

  test('nested uuid types', () async {
    final uuid = Uuid();
    final id = uuid.v4obj();
    // final ids =
    //     List<UuidValue>.from([uuid.v4obj(), uuid.v1obj(), uuid.v4obj()]);
    final wrapper = FeatureUuidTwinRustAsyncSse(one: id);
    final outputs = await handleNestedUuidsTwinRustAsyncSse(ids: wrapper);
    expect(wrapper.one, outputs.one);
    // expect(wrapper.many, outputs.many);
  });
}
