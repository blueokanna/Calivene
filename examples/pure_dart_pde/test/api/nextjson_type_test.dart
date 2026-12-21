// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/nextjson_type.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('nextjson::Value null', () async {
    final output = await handleNextJsonValueTwinNormal(val: null);
    expect(output, isNull);
  });

  test('nextjson::Value number', () async {
    final output = await handleNextJsonValueTwinNormal(val: 42);
    expect(output, 42);
  });

  test('nextjson::Value string', () async {
    final output = await handleNextJsonValueTwinNormal(val: 'hello');
    expect(output, 'hello');
  });

  test('nextjson::Value bool', () async {
    final output = await handleNextJsonValueTwinNormal(val: true);
    expect(output, true);
  });

  test('nextjson::Value list', () async {
    final input = [1, 'two', null, true];
    final output = await handleNextJsonValueTwinNormal(val: input);
    expect(output, input);
  });

  test('nextjson::Value map', () async {
    final input = {
      'name': 'Alice',
      'age': 30,
      'active': true,
      'tags': ['a', 'b'],
    };
    final output = await handleNextJsonValueTwinNormal(val: input);
    expect(output, input);
  });

  test('Option<nextjson::Value> some', () async {
    final output = await handleOptionNextJsonValueTwinNormal(
      val: {'key': 'value'},
    );
    expect(output, {'key': 'value'});
  });

  test('Option<nextjson::Value> none', () async {
    final output = await handleOptionNextJsonValueTwinNormal(val: null);
    expect(output, isNull);
  });

  test('Vec<nextjson::Value>', () async {
    final input = [
      42,
      'hello',
      {'nested': true},
    ];
    final output = await handleVecNextJsonValueTwinNormal(val: input);
    expect(output, input);
  });

  test('HashMap<String, nextjson::Value>', () async {
    final input = {
      'num': 1,
      'str': 'hello',
      'obj': {'a': true},
    };
    final output = await handleMapNextJsonValueTwinNormal(val: input);
    expect(output, input);
  });

  test('nextjson::Value nested struct', () async {
    final data = {
      'key': 'value',
      'nested': {'a': 1},
    };
    final wrapper = FeatureNextJsonTwinNormal(data: data);
    final output = await handleNestedNextJsonValueTwinNormal(wrapper: wrapper);
    expect(output.data, data);
  });
}
