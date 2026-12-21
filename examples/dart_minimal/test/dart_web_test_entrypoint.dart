import 'package:calivene_internal/web_test.dart';

import 'minimal_test.dart' as minimal_test;

Future<void> main() async {
  await dartWebTestEntrypoint(() async {
    await minimal_test.main();
  });
}
