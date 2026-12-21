// CALIVENE_INTERNAL_GENERATOR: {"skipPde":true}

import 'package:calivene/calivene_for_generated.dart';
import 'package:calivene_example_pure_dart/src/rust/api/attribute.dart';
import 'package:calivene_example_pure_dart/src/rust/api/structure.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main() async {
  await RustLib.init();

  test('C and Dart keyword fields survive a native round trip', () async {
    final input = StructWithDartKeywordFieldTwinNormal(
      class_: -42,
      interface_: PlatformInt64Util.from(0x100000001),
    );
    expect(
      await funcForStructWithDartKeywordFieldTwinNormal(arg: input),
      input,
    );
  });

  test('an omitted argument uses the default declared in Rust', () async {
    expect(await nextUserIdTwinNormal(), const UserIdTwinNormal(value: 1));
  });
}
