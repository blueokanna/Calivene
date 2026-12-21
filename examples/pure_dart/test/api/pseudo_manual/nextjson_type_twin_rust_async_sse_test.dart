// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `nextjson_type_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/nextjson_type_twin_rust_async_sse.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('nextjson::Value null', () async {
    final output = await handleNextJsonValueTwinRustAsyncSse(val: null);
    expect(output, isNull);
  });

  test('nextjson::Value number', () async {
    final output = await handleNextJsonValueTwinRustAsyncSse(val: 42);
    expect(output, 42);
  });

  test('nextjson::Value string', () async {
    final output = await handleNextJsonValueTwinRustAsyncSse(val: 'hello');
    expect(output, 'hello');
  });

  test('nextjson::Value bool', () async {
    final output = await handleNextJsonValueTwinRustAsyncSse(val: true);
    expect(output, true);
  });

  test('nextjson::Value list', () async {
    final input = [1, 'two', null, true];
    final output = await handleNextJsonValueTwinRustAsyncSse(val: input);
    expect(output, input);
  });

  test('nextjson::Value map', () async {
    final input = {
      'name': 'Alice',
      'age': 30,
      'active': true,
      'tags': ['a', 'b'],
    };
    final output = await handleNextJsonValueTwinRustAsyncSse(val: input);
    expect(output, input);
  });

  test('Option<nextjson::Value> some', () async {
    final output = await handleOptionNextJsonValueTwinRustAsyncSse(
      val: {'key': 'value'},
    );
    expect(output, {'key': 'value'});
  });

  test('Option<nextjson::Value> none', () async {
    final output = await handleOptionNextJsonValueTwinRustAsyncSse(val: null);
    expect(output, isNull);
  });

  test('Vec<nextjson::Value>', () async {
    final input = [
      42,
      'hello',
      {'nested': true},
    ];
    final output = await handleVecNextJsonValueTwinRustAsyncSse(val: input);
    expect(output, input);
  });

  test('HashMap<String, nextjson::Value>', () async {
    final input = {
      'num': 1,
      'str': 'hello',
      'obj': {'a': true},
    };
    final output = await handleMapNextJsonValueTwinRustAsyncSse(val: input);
    expect(output, input);
  });

  test('nextjson::Value nested struct', () async {
    final data = {
      'key': 'value',
      'nested': {'a': 1},
    };
    final wrapper = FeatureNextJsonTwinRustAsyncSse(data: data);
    final output = await handleNestedNextJsonValueTwinRustAsyncSse(
      wrapper: wrapper,
    );
    expect(output.data, data);
  });
}
