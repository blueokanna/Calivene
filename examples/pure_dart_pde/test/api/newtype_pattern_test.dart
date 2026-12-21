// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene/calivene_for_generated.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/api/newtype_pattern.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('dart call handleNewtype', () async {
    final newtypeResp = await handleNewtypeTwinNormal(
      arg: NewTypeIntTwinNormal(field0: PlatformInt64Util.from(42)),
    );
    expect(newtypeResp.field0.toInt(), 84);
  });
}
