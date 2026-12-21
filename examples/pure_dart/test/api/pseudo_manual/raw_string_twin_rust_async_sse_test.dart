// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `raw_string_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/raw_string_twin_rust_async_sse.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('test dart raw string in struct', () async {
    final output = await testRawStringItemStructTwinRustAsyncSse();
    expect(output, isA<RawStringItemStructTwinRustAsyncSse>());
    expect(output.type, "test");
  });

  // test('test dart raw string in struct with raw func', () async {
  //   final output = await testRawStringItemStructWithRawStringInFunc("not a type ;')");
  //   expect(output.type, "not a type ;')");
  // });

  test('test dart test more than just one raw string struct', () async {
    final output = await testMoreThanJustOneRawStringStructTwinRustAsyncSse();
    expect(output, isA<MoreThanJustOneRawStringStructTwinRustAsyncSse>());
    expect(output.regular, "regular");
    expect(output.type, "type");
    expect(output.async_, true);
    expect(output.another, "another");
  });
}
