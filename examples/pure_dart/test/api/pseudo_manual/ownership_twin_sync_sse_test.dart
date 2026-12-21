// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `ownership_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/ownership_twin_sync_sse.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';

import '../../test_utils.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  addTestsIdentityFunctionCall(borrowStringTwinSyncSse, ['a']);
  addTestsIdentityFunctionCall(borrowStrTwinSyncSse, ['a']);
  addTestsIdentityFunctionCall(borrowI32TwinSyncSse, [100]);
  addTestsIdentityFunctionCall(borrowSliceU8TwinSyncSse, [
    [10, 20, 30],
  ]);
  addTestsIdentityFunctionCall(borrowSliceStringTwinSyncSse, [
    ['a', 'b'],
  ]);
  addTestsIdentityFunctionCall(borrowStructTwinSyncSse, [
    SimpleStructForBorrowTwinSyncSse(one: 'a'),
  ]);
}
