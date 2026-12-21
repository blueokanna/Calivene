// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

import 'package:calivene_example_pure_dart_pde/src/rust/api/dart_code.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('TranslatableStructWithDartCodeTwinNormal', () async {
    final one = TranslatableStructWithDartCodeTwinNormal(a: 100);
    final two = TranslatableStructWithDartCodeTwinNormal(a: 100);
    expect(one.hashCode, two.hashCode);
    expect(one == two, true);
    expect(one.toString(), 'custom-translatable(100)');
    expect(one.dartCodeMethod(), 200);
    expect(await one.normalMethodTwinNormal(), 200);
  });

  test('OpaqueStructWithDartCodeTwinNormal', () async {
    expect(OpaqueStructWithDartCodeTwinNormal.dartCodeGetter, 123);
  });
}
