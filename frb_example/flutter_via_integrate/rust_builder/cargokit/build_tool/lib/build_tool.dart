/// This is copied from Cargokit (which is the official way to use it currently)
/// Details: https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/integrate/02-builtin.md

import 'src/build_tool.dart' as build_tool;

Future<void> runMain(List<String> args) async {
  return build_tool.runMain(args);
}
