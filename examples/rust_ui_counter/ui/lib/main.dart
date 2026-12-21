// ignore: deprecated_member_use
import 'package:flutter/material.dart';
import 'package:calivene_example_rust_ui_counter/src/rust/app.dart';
import 'package:calivene_example_rust_ui_counter/src/rust/calivene_generated.dart';
import 'package:styled_widget/styled_widget.dart';

void main() => runRustApp(body: body, state: RustState.new);

Widget body(RustState state) {
  return [
    Text('Count: ${state.count}'),
    TextButton(onPressed: state.increment, child: Text('+1')),
  ].toColumn().padding(all: 16);
}
