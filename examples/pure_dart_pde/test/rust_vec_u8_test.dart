// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// ignore_for_file: invalid_use_of_internal_member

@TestOn('vm')
library;

import 'dart:ffi';
import 'dart:typed_data';

import 'package:calivene/src/generalized_uint8list/rust_vec_u8.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

Future<void> main() async {
  await RustLib.init();
  final binding =
      (RustLib.instance.api as RustLibApiImpl).generalizedCaliveneRustBinding;

  test('RustVecU8 rejects invalid lengths before FFI and releases once', () {
    for (final length in [-1, 0x80000000, 0x100000001]) {
      expect(() => RustVecU8(length, binding), throwsRangeError);
    }
    final vec = RustVecU8(10, binding);
    vec[0] = 42;
    expect(() => vec.resize(0x100000001), throwsRangeError);
    expect(vec.length, 10);
    expect(borrowBufferBytes(vec).getUint8(0), 42);
    vec.dispose();
    expect(vec.length, 0);
    expect(vec.dispose, throwsStateError);
    expect(() => vec[0] = 7, throwsStateError);
    expect(() => borrowBufferBytes(vec), throwsStateError);
    expect(vec.intoRaw, throwsStateError);
  });

  test('RustVecU8 hands off the resized allocation exactly once', () {
    final vec = RustVecU8(1, binding)..[0] = 42;
    vec.resize(4);
    final raw = vec.intoRaw();
    try {
      expect(raw.ptr.asTypedList(raw.length), [42, 0, 0, 0]);
      expect(() => vec.resize(2), throwsStateError);
      expect(() => vec.setRange(0, 1, Uint8List(1)), throwsStateError);
      expect(vec.dispose, throwsStateError);
      expect(vec.intoRaw, throwsStateError);
    } finally {
      binding.rustVecU8Free(raw.ptr, raw.length);
    }
  });
}
