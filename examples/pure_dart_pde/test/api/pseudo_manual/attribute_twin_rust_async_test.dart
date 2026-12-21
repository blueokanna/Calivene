// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `attribute_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/attribute_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart check that non-final field is modifiable', () {
    var customized = CustomizedTwinRustAsync(
      finalField: "finalField",
      nonFinalField: "nonFinalField",
    );
    expect(customized.nonFinalField, "nonFinalField");
    customized.nonFinalField = "changed";
    expect(customized.nonFinalField, "changed");
  });

  test('dart call next_user_id to test metadata annotations', () async {
    UserIdTwinRustAsync userId = UserIdTwinRustAsync(value: 11);
    expect(
      await nextUserIdTwinRustAsync(userId: userId),
      UserIdTwinRustAsync(value: 12),
    );
  });
}
