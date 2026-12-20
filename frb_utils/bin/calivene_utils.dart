import 'package:args/command_runner.dart';
import 'package:calivene_utils/src/commands/serve_web_command.dart';
import 'package:calivene_utils/src/commands/test_web_command.dart';

Future<void> main(List<String> args) async {
  final runner =
      CommandRunner<void>('calivene_utils', '') //
        ..addCommand(ServeWebCommand())
        ..addCommand(TestWebCommand());
  await runner.run(args);
}
