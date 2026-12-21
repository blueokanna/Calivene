import 'package:args/command_runner.dart';
import 'package:calivene/src/cli/build_web/entrypoint.dart';

Future<void> main(List<String> args) async {
  final runner =
      CommandRunner<void>(
          'calivene',
          'This is usually not directly called. Please use `calivene_codegen` instead.',
        ) //
        ..addCommand(BuildWebCommand());
  await runner.run(args);
}
