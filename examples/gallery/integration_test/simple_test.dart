import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter_test/flutter_test.dart';
import 'package:calivene_example_gallery/main.dart';
import 'package:calivene_example_gallery/src/ignore_me/mandelbrot_related.dart';
import 'package:calivene_example_gallery/src/rust/api/mandelbrot.dart' as api;
import 'package:calivene_example_gallery/src/rust/calivene_generated.dart';
import 'package:integration_test/integration_test.dart';

Future<void> main() async {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  test('renders every row with uneven and surplus worker counts', () async {
    Future<Uint8List> render(int workers) => api.drawMandelbrot(
      imageSize: const api.Size(width: 17, height: 11),
      zoomPoint: examplePoint,
      scale: 1,
      numThreads: workers,
    );

    final single = await render(1);
    final codec = await ui.instantiateImageCodec(single);
    addTearDown(codec.dispose);
    final frame = await codec.getNextFrame();
    addTearDown(frame.image.dispose);
    expect((frame.image.width, frame.image.height), (17, 11));
    expect(await render(3), single);
    expect(await render(16), single);
  });

  testWidgets('can see page', (WidgetTester tester) async {
    await tester.pumpWidget(const MyApp());
    await tester.pumpAndSettle();
    expect(find.byType(MandelbrotPageUI), findsOneWidget);
  });
}
