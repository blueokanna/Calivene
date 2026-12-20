import 'package:calivene_hooks/calivene_hooks.dart';

void main(List<String> args) async {
  await build(args, (input, output) async {
    await const CaliveneNativeAssetsBuilder(
      cratePath: 'REPLACE_ME_RUST_CRATE_DIR',
    ).run(input: input, output: output);
  });
}
