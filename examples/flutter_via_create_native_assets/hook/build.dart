import 'package:calivene/native_assets.dart';

void main(List<String> args) async {
  await build(args, (input, output) async {
    await const CaliveneNativeAssetsBuilder(
      cratePath: 'rust',
    ).run(input: input, output: output);
  });
}
