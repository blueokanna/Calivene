// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

import 'package:calivene_example_pure_dart_pde/src/rust/api/external_impl.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('SimpleTranslatableExternalStructWithMethod', () async {
    expect(
      await SimpleTranslatableExternalStructWithMethod(a: 'hello')
          .simpleExternalMethod(),
      'hello',
    );
  });

  test('SimpleTranslatableExternalStructWithMethod', () async {
    expect(
      await SimpleTranslatableExternalStructWithMethod(a: 'hello')
          .simpleExternalMethod(),
      'hello',
    );
  });
}
