// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/ownership.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';

import '../test_utils.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  addTestsIdentityFunctionCall(borrowStringTwinNormal, ['a']);
  addTestsIdentityFunctionCall(borrowStrTwinNormal, ['a']);
  addTestsIdentityFunctionCall(borrowI32TwinNormal, [100]);
  addTestsIdentityFunctionCall(borrowSliceU8TwinNormal, [
    [10, 20, 30],
  ]);
  addTestsIdentityFunctionCall(borrowSliceStringTwinNormal, [
    ['a', 'b'],
  ]);
  addTestsIdentityFunctionCall(borrowStructTwinNormal, [
    SimpleStructForBorrowTwinNormal(one: 'a'),
  ]);
}
