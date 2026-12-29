@TestOn('browser')
library;

import 'dart:js_interop';
import 'dart:typed_data';

import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/generalized_typed_data/generalized_typed_data.dart'
    as bridge;
import 'package:calivene/src/generalized_uint8list/adapted_uint8list.dart';
import 'package:calivene/src/platform_types/_web.dart';
import 'package:calivene/src/third_party/flutter_foundation_serialization/read_buffer.dart';
import 'package:calivene/src/third_party/flutter_foundation_serialization/write_buffer.dart';
import 'package:mocktail/mocktail.dart';
import 'package:test/test.dart';

void main() {
  test('scalar views follow resizes and expire on transfer', () {
    final writer = WriteBuffer(binding: _binding(), startCapacity: 1)
      ..putUint8(123)
      ..putInt16(-31, endian: Endian.big)
      ..putUint16(65000)
      ..putInt32(-12345678)
      ..putUint32(0xfffffff0)
      ..putInt64(-1000001)
      ..putBigUint64((BigInt.one << 64) - BigInt.one)
      ..putFloat32(1.5)
      ..putFloat64(-3.25);
    final raw = writer.intoRaw();
    // ignore: invalid_runtime_check_with_js_interop_types
    final bytes = wireSyncRust2DartSseAsUint8ListView(raw.ptr as JSUint8Array);
    final reader = ReadBuffer(ByteData.sublistView(bytes, 0, raw.dataLen));
    expect(reader.getUint8(), 123);
    expect(reader.getInt16(endian: Endian.big), -31);
    expect(reader.getUint16(), 65000);
    expect(reader.getInt32(), -12345678);
    expect(reader.getUint32(), 0xfffffff0);
    expect(reader.getInt64(), -1000001);
    expect(reader.getBigUint64(), (BigInt.one << 64) - BigInt.one);
    expect(reader.getFloat32(), 1.5);
    expect(reader.getFloat64(), -3.25);
    expect(reader.hasRemaining, isFalse);
    expect(() => writer.putUint8(0), throwsStateError);
    expect(() => writer.putInt32(0), throwsStateError);
    expect(() => writer.putUint8List(Uint8List(0)), throwsStateError);
    expect(writer.dispose, throwsStateError);
    final disposed = WriteBuffer(binding: _binding())..dispose();
    expect(() => disposed.putFloat64(0), throwsStateError);
  });

  test('AdaptedUint8List forwards range writes and validates bounds', () {
    final list = AdaptedUint8List(3, _binding());

    list.setRange(1, 3, Uint8List.fromList([4, 5]));

    expect(() => list[3] = 6, throwsRangeError);
    expect(() => list.resize(0x100000001), throwsRangeError);
    expect(
      () => list.setRange(2, 4, Uint8List.fromList([6, 7])),
      throwsRangeError,
    );
    expect(
      wireSyncRust2DartSseAsUint8ListView(list.intoRaw().ptr),
      Uint8List.fromList([0, 4, 5]),
    );
    expect(list.length, 0);
    expect(() => list[0] = 6, throwsStateError);
    expect(() => list.resize(1), throwsStateError);
    expect(list.intoRaw, throwsStateError);
    expect(list.dispose, throwsStateError);
    final disposed = AdaptedUint8List(1, _binding())..dispose();
    expect(() => borrowBufferBytes(disposed), throwsStateError);
    expect(disposed.dispose, throwsStateError);
  });

  test('SSE encodes 64-bit views and lists with identical bytes', () {
    final storage = Uint8List(24);
    final bytes = Uint8List.sublistView(storage, 4, 20);
    final signed = bridge.Int64List.fromHostBytes(bytes);
    signed[0] = -(BigInt.one << 63);
    signed[1] = -BigInt.one;
    final unsigned = bridge.Uint64List.fromHostBytes(bytes);
    final signedList = bridge.Int64List(signed.length)..setAll(0, signed);
    final unsignedList = bridge.Uint64List(unsigned.length)
      ..setAll(0, unsigned);

    final writer = WriteBuffer(binding: _binding())
      ..putUint8(17)
      ..putInt64List(signedList)
      ..putUint64List(unsignedList)
      ..putInt64List(signed)
      ..putUint64List(unsigned);
    final raw = writer.intoRaw();
    // This test runs only where the platform buffer pointer is a JSUint8Array.
    // ignore: invalid_runtime_check_with_js_interop_types
    final ptr = raw.ptr as JSUint8Array;
    expect(wireSyncRust2DartSseAsUint8ListView(ptr).sublist(0, raw.dataLen), [
      17,
      ...bytes,
      ...bytes,
      ...bytes,
      ...bytes,
    ]);
  });
}

GeneralizedCaliveneRustBinding _binding() => _Binding();

class _Binding extends Mock implements GeneralizedCaliveneRustBinding {}
