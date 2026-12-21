import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';
import 'package:calivene_internal/src/dart_web_test_utils/run_test.dart';

part 'test_web_command.g.dart';

class TestWebCommand extends _$TestWebConfigCommand<void> {
  @override
  String get name => 'test-web';

  @override
  String get description => 'Build and run a Dart test entrypoint in Chrome.';

  @override
  Future<void> run() async {
    await executeTestWeb(_options);
  }
}

@CliOptions(createCommand: true)
class TestWebConfig {
  @CliOption(help: 'Dart file to be tested')
  late String entrypoint;

  @CliOption(help: 'Make the browser headless', defaultsTo: true)
  late bool headless;

  @CliOption(help: 'Rust feature flags to set during build')
  late List<String> rustFeatures;

  @CliOption(help: 'Compile the Dart test entrypoint with dart2wasm')
  late bool wasm;
}
