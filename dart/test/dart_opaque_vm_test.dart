@TestOn('vm')
library;

import 'dart:ffi';

import 'package:calivene/src/dart_opaque/dart_opaque.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:mocktail/mocktail.dart';
import 'package:test/test.dart';

void main() {
  test('encodeDartOpaque forwards object and handler port', () {
    final binding = _Binding();
    final pointer = Pointer<Void>.fromAddress(789);
    final object = Object();
    when(
      () => binding.dartOpaqueDart2RustEncode(object, 11),
    ).thenReturn(pointer);

    expect(encodeDartOpaque(object, 11, binding), same(pointer));
    verify(() => binding.dartOpaqueDart2RustEncode(object, 11)).called(1);
  });
}

class _Binding extends Mock implements GeneralizedCaliveneRustBinding {}
