import 'dart:async';

import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> testExecutable(FutureOr<void> Function() testMain) async {
  tearDownAll(RustLib.dispose);
  await testMain();
}
