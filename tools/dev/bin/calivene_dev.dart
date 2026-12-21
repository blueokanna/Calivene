import 'package:args/command_runner.dart';
import 'package:calivene_internal/src/commands/serve_web_command.dart';
import 'package:calivene_internal/src/commands/test_web_command.dart';
import 'package:calivene_internal/src/makefile_dart/bench.dart' as bench;
import 'package:calivene_internal/src/makefile_dart/build.dart' as build;
import 'package:calivene_internal/src/makefile_dart/generate.dart' as generate;
import 'package:calivene_internal/src/makefile_dart/lint.dart' as lint;
import 'package:calivene_internal/src/makefile_dart/misc.dart' as misc;
import 'package:calivene_internal/src/makefile_dart/ohos_device_smoke.dart'
    as ohos_device_smoke;
import 'package:calivene_internal/src/makefile_dart/post_release.dart'
    as post_release;
import 'package:calivene_internal/src/makefile_dart/release.dart' as release;
import 'package:calivene_internal/src/makefile_dart/released_version.dart'
    as released_version;
import 'package:calivene_internal/src/makefile_dart/test.dart' as test;
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';

Future<void> main(List<String> args) async {
  final runner =
      CommandRunner<void>('calivene_dev', '') //
        ..addCommand(ServeWebCommand())
        ..addCommand(TestWebCommand())
        ..addCommands(generate.createCommands())
        ..addCommands(lint.createCommands())
        ..addCommands(test.createCommands())
        ..addCommands(bench.createCommands())
        ..addCommands(misc.createCommands())
        ..addCommands(release.createCommands())
        ..addCommands(released_version.createCommands())
        ..addCommands(post_release.createCommands())
        ..addCommands(ohos_device_smoke.createCommands())
        ..addCommands(build.createCommands());
  await runner.run(args);
}
