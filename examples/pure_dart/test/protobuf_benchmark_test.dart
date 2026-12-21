// CALIVENE_INTERNAL_GENERATOR: {"skipPde":true}

import 'package:calivene_example_pure_dart/src/rust/api/pseudo_manual/benchmark_api.dart';
import 'package:calivene_example_pure_dart/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

import '../benchmark/src/protobuf_for_benchmark/protobuf_for_benchmark.pb.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('Rust and Dart agree on recursive Protobuf message presence', () async {
    final bytes = await benchmarkBinaryTreeOutputProtobufTwinNormal(depth: 5);
    final tree = BinaryTreeProtobuf.fromBuffer(bytes);
    void check(BinaryTreeProtobuf node, int depth) {
      expect(node.name, 'HelloWorld');
      expect(node.hasLeft(), depth > 0);
      expect(node.hasRight(), depth > 0);
      if (depth > 0) {
        check(node.left, depth - 1);
        check(node.right, depth - 1);
      }
    }

    check(tree, 5);
    await benchmarkBinaryTreeInputProtobufTwinNormal(raw: tree.writeToBuffer());
  });

  test(
    'Rust Protobuf byte fields survive Dart decoding and encoding',
    () async {
      final bytes = await benchmarkBlobOutputProtobufTwinNormal(size: 257);
      final blob = BlobProtobuf.fromBuffer(bytes);
      for (final field in [blob.first, blob.second, blob.third]) {
        expect(field, hasLength(257));
      }
      expect(blob.writeToBuffer(), bytes);
      await benchmarkBlobInputProtobufTwinNormal(raw: blob.writeToBuffer());
    },
  );
}
