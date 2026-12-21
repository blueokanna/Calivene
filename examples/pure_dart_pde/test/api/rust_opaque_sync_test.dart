// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sync sse", "rustAsync sse", "sync moi", "rustAsync moi", "sync sse moi", "rustAsync sse moi"], "enableAll": true}

import 'package:calivene_example_pure_dart_pde/src/rust/api/rust_opaque.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/api/rust_opaque_sync.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('create', () {
    var data = syncCreateOpaqueTwinNormal();
    data.dispose();
  });

  test('option', () async {
    var x = syncOptionRustOpaqueTwinNormal();
    expect(x, isNotNull);
    x!.dispose();
  });

  test('nonclone', () async {
    var data = syncCreateNonCloneTwinNormal();
    var data2 = await runNonCloneTwinNormal(clone: data);
    expect(data2, "content");
    data.dispose();
  });

  // test('check generator', () {
  //   expect(
  //       caliveneSyncGeneratorTestTwinNormal().runtimeType ==
  //           CaliveneOpaqueSyncReturnTwinNormal,
  //       isTrue);
  // });
}
