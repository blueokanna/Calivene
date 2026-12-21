// ignore: deprecated_member_use
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:calivene_example_rust_ui_todo_list/main.dart' as app;
import 'package:calivene_example_rust_ui_todo_list/src/rust/app.dart';
import 'package:calivene_example_rust_ui_todo_list/src/rust/calivene_generated.dart';
import 'package:integration_test/integration_test.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  testWidgets('Rust keeps edits, completion filters and deletion in sync', (
    tester,
  ) async {
    tester.testTextInput.register();
    addTearDown(tester.testTextInput.unregister);
    late RustState state;
    await runRustApp(body: app.body, state: () => state = RustState());
    await tester.pumpAndSettle();
    final field = find.byType(TextField);
    for (final text in ['Build', '验证']) {
      await tester.enterText(field, text);
      await tester.testTextInput.receiveAction(TextInputAction.done);
      await tester.pumpAndSettle();
      expect(tester.widget<TextField>(field).controller!.text, isEmpty);
      expect(find.text(text), findsOneWidget);
    }

    await tester.tap(find.byType(Checkbox).first);
    await tester.pumpAndSettle();
    await tester.tap(find.text('active'));
    await tester.pumpAndSettle();
    expect(find.text('Build'), findsNothing);
    expect(find.text('验证'), findsOneWidget);
    await tester.tap(find.text('completed'));
    await tester.pumpAndSettle();
    expect(find.text('Build'), findsOneWidget);
    expect(find.text('验证'), findsNothing);

    final removedId = state.filteredItems().single.id;
    await tester.tap(find.byIcon(Icons.close));
    await tester.pumpAndSettle();
    state.toggle(id: removedId);
    await tester.tap(find.text('all'));
    await tester.pumpAndSettle();
    expect(find.text('Build'), findsNothing);
    expect(find.text('验证'), findsOneWidget);
    expect(state.filteredItems().single.completed, isFalse);
    await tester.pumpWidget(const SizedBox.shrink());
    expect(state.isDisposed, isTrue);
  });
}
