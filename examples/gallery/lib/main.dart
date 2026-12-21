// ignore: deprecated_member_use
import 'package:flutter/material.dart';
import 'package:calivene_example_gallery/src/examples/mandelbrot.dart';
import 'package:calivene_example_gallery/src/rust/calivene_generated.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      theme: ThemeData(
        colorScheme: const ColorScheme.light(
          surface: Colors.white,
          primary: Colors.blue,
        ),
      ),
      home: const Scaffold(body: MandelbrotPageBody()),
    );
  }
}
