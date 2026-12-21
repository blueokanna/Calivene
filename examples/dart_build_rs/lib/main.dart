import 'package:calivene_example_dart_build_rs/src/rust/api/minimal.dart';
import 'package:calivene_example_dart_build_rs/src/rust/calivene_generated.dart';

// If you are developing a binary program, you may want to put it in `bin/something.dart`
Future<void> main() async {
  await RustLib.init();
  print('Call Rust and get: 100+200 = ${await minimalAdder(a: 100, b: 200)}');
}
