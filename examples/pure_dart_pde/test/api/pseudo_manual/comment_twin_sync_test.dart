// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `comment_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/comment_twin_sync.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

import '../../test_utils.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  // do not care too much about the function results, since we are
  // considering the `code comments` feature here, instead of actual function execution logic.
  test('can call the functions', () async {
    await futurizeVoidTwinSync(functionWithCommentsSlashStarStarTwinSync());
    await futurizeVoidTwinSync(
      functionWithCommentsTripleSlashMultiLineTwinSync(),
    );
    await futurizeVoidTwinSync(
      functionWithCommentsTripleSlashSingleLineTwinSync(),
    );
    await futurizeVoidTwinSync(
      StructWithCommentsTwinSync(fieldWithComments: 42)
          .instanceMethodTwinSync(),
    );
    await futurizeVoidTwinSync(
      StructWithCommentsTwinSync.staticMethodTwinSync(),
    );
  });
}
