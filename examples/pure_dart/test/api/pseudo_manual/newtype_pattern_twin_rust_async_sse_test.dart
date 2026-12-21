// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `newtype_pattern_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

import 'package:calivene/calivene_for_generated.dart';
import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/newtype_pattern_twin_rust_async_sse.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call handleNewtype', () async {
    final newtypeResp = await handleNewtypeTwinRustAsyncSse(
      arg: NewTypeIntTwinRustAsyncSse(field0: PlatformInt64Util.from(42)),
    );
    expect(newtypeResp.field0.toInt(), 84);
  });
}
