// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene/calivene.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/api/simple.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main() async {
  final customHandler = _MyHandler();
  await RustLib.init(handler: customHandler);

  test('can use custom handler', () async {
    expect(customHandler.logs, <String>[
      'executeNormal init_app',
      'executeNormal my_init_one',
      'executeNormal my_init_two',
      'executeNormal calivene_internal_init_logger',
    ]);
    expect(await simpleAdderTwinNormal(a: 1, b: 2), 3);
    expect(customHandler.logs, [
      'executeNormal init_app',
      'executeNormal my_init_one',
      'executeNormal my_init_two',
      'executeNormal calivene_internal_init_logger',
      'executeNormal simple_adder_twin_normal',
    ]);
  });
}

class _MyHandler extends BaseHandler {
  final logs = <String>[];

  @override
  Future<S> executeNormal<S, E extends Object>(NormalTask<S, E> task) {
    logs.add('executeNormal ${task.constMeta.debugName}');
    return super.executeNormal(task);
  }
}
