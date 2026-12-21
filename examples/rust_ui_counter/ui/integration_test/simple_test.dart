import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:calivene_example_rust_ui_counter/main.dart' as app;
import 'package:calivene_example_rust_ui_counter/src/rust/app.dart';
import 'package:calivene_example_rust_ui_counter/src/rust/calivene_generated.dart';
import 'package:integration_test/integration_test.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  testWidgets('Rust mutations update the counter and unmount releases state', (
    tester,
  ) async {
    late RustState state;
    await runRustApp(body: app.body, state: () => state = RustState());
    await tester.pumpAndSettle();
    expect(find.text('Count: 100'), findsOneWidget);

    for (final count in [101, 102]) {
      await tester.tap(find.text('+1'));
      await tester.pumpAndSettle();
      expect(find.text('Count: $count'), findsOneWidget);
    }

    await tester.pumpWidget(const SizedBox.shrink());
    expect(state.isDisposed, isTrue);
  });
}
