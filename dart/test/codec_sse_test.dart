import 'dart:typed_data';

import 'package:calivene/src/codec/base.dart';
import 'package:calivene/src/codec/sse.dart';
import 'package:calivene/src/exceptions.dart';
import 'package:calivene/src/generalized_typed_data/generalized_typed_data.dart';
import 'package:calivene/src/manual_impl/manual_impl.dart';
import 'package:test/test.dart';

void main() {
  final codec = SseCodec<int, _DecodedError>(
    decodeSuccessData: (deserializer) => deserializer.buffer.getInt32(),
    decodeErrorData: (deserializer) =>
        _DecodedError(deserializer.buffer.getInt32()),
  );

  test('SseCodec decodes successful values', () {
    expect(codec.decodeObject(_message(action: 0, value: 42)), 42);
  });

  test('SseCodec throws decoded errors', () {
    expect(
      () => codec.decodeObject(_message(action: 1, value: -7)),
      throwsA(isA<_DecodedError>().having((error) => error.value, 'value', -7)),
    );
  });

  test('SseCodec signals stream closure', () {
    expect(
      () => codec.decodeObject(_message(action: 2)),
      throwsA(isA<CloseStreamException>()),
    );
  });

  test('SseCodec decodes panic text', () {
    final bytes = ByteData(1 + 4 + 5)
      ..setUint8(0, 3)
      ..setInt32(1, 5, Endian.host);
    bytes.buffer.asUint8List(5, 5).setAll(0, 'panic'.codeUnits);

    expect(
      () => codec.decodeObject(bytes.buffer.asUint8List()),
      throwsA(
        isA<PanicException>().having(
          (error) => error.message,
          'message',
          'panic',
        ),
      ),
    );
  });

  test('SseCodec rejects trailing bytes', () {
    final bytes = ByteData(10)
      ..setUint8(0, 0)
      ..setInt32(1, 1, Endian.host)
      ..setUint8(9, 99);

    expect(
      () => codec.decodeObject(bytes.buffer.asUint8List()),
      throwsA(isA<FormatException>()),
    );
  });

  test('SSE preserves signed epoch microseconds at Dart calendar edges', () {
    const maxMillis = 8640000000000000;
    for (final (millis, micros) in [
      (-maxMillis, 0),
      (-maxMillis, 1),
      (-9007199254741, 8),
      (-1, 999),
      (0, 0),
      (9007199254740, 993),
      (maxMillis - 1, 999),
      (maxMillis, 0),
    ]) {
      final original = DateTime.fromMillisecondsSinceEpoch(
        millis,
        isUtc: true,
      ).add(Duration(microseconds: micros));
      final exact =
          BigInt.from(millis) * BigInt.from(1000) + BigInt.from(micros);
      final wire = sseEncodeTimestamp(original);
      expect(wire.toString(), exact.toString());
      final decoded = sseDecodeTimestamp(wire);
      expect(decoded.isUtc, isTrue);
      expect(decoded.millisecondsSinceEpoch, millis);
      expect(decoded.microsecond, micros);
    }
  });

  test('SseCodec decodes only the window exposed by the input view', () {
    final bytes = Uint8List(12)..setAll(3, _message(action: 0, value: 42));
    expect(codec.decodeObject(Uint8List.sublistView(bytes, 3, 8)), 42);
  });

  test('SseCodec asynchronous byte lists retain the message buffer', () {
    final listCodec = SseCodec<Uint8List, Object>(
      decodeSuccessData: (deserializer) => deserializer.buffer.getUint8List(2),
      decodeErrorData: null,
    );
    final bytes = Uint8List.fromList([0, 12, 24]);
    final decoded = listCodec.decodeObject(bytes);
    expect(decoded, [12, 24]);
    expect(decoded.offsetInBytes, bytes.offsetInBytes + 1);
    bytes[2] = 48;
    expect(decoded, [12, 48]);
  });

  test(
    'Small fields detach from large backing buffers, including subviews',
    () {
      final bytes = Uint8List(1 << 20)..setAll(4, [12, 24]);
      final small = SseDeserializer(
        ByteData.sublistView(bytes, 4, 6),
        copyLists: false,
      ).buffer;
      final id = small.getUint8List(2);
      expect(id.buffer.lengthInBytes, 2);
      final large = SseDeserializer(
        ByteData.sublistView(bytes),
        copyLists: false,
      ).buffer;
      expect(large.getUint8List(0).buffer.lengthInBytes, 0);
      expect(large.getUint8List(65536).buffer.lengthInBytes, 65536);
      final blob = large.getUint8List(65537);
      bytes[4] = 99;
      bytes[65536] = 42;
      expect(id, [12, 24]);
      expect(blob.first, 42);
    },
  );

  test('General lists reject negative and excessively large counts', () {
    for (final count in [-1, 65537, 0x7fffffff]) {
      final bytes = ByteData(4)..setInt32(0, count, Endian.host);
      expect(
        SseDeserializer(bytes).buffer.getListLength,
        throwsFormatException,
      );
    }
    final bytes = ByteData(4)..setInt32(0, 65536, Endian.host);
    expect(SseDeserializer(bytes).buffer.getListLength(), 65536);
    final nested = SseDeserializer(
      ByteData(8)
        ..setInt32(0, 65536, Endian.host)
        ..setInt32(4, 65536, Endian.host),
    ).buffer;
    expect(nested.getListLength(), 65536);
    expect(nested.getListLength, throwsFormatException);
    final large = ByteData(100004)..setInt32(0, 100000, Endian.host);
    expect(SseDeserializer(large).buffer.getListLength(), 100000);
  });

  test(
    'Aligned 64-bit results share storage only when borrowing is enabled',
    () {
      final bytes = ByteData(16);
      final maxUnsigned = (BigInt.one << 64) - BigInt.one;
      final minSigned = -(BigInt.one << 63);
      byteDataSetUint64(bytes, 0, maxUnsigned, Endian.host);
      byteDataSetInt64(bytes, 8, minSigned, Endian.host);

      final borrowed = SseDeserializer(bytes, copyLists: false).buffer;
      final owned = SseDeserializer(bytes).buffer;
      final borrowedUnsigned = borrowed.getUint64List(1);
      final borrowedSigned = borrowed.getInt64List(1);
      final ownedUnsigned = owned.getUint64List(1);
      final ownedSigned = owned.getInt64List(1);

      expect(borrowedUnsigned.single, maxUnsigned);
      expect(borrowedSigned.single, minSigned);
      borrowedUnsigned[0] = BigInt.from(42);
      byteDataSetInt64(bytes, 8, -BigInt.one, Endian.host);
      expect(byteDataGetUint64(bytes, 0, Endian.host), BigInt.from(42));
      expect(borrowedSigned.single, -BigInt.one);
      expect(ownedUnsigned.single, maxUnsigned);
      expect(ownedSigned.single, minSigned);
    },
  );

  test('Unaligned 64-bit reads preserve payload boundaries', () {
    final bytes = ByteData(10)..setUint8(9, 42);
    byteDataSetInt64(bytes, 1, -BigInt.one, Endian.host);
    final buffer = SseDeserializer(bytes, copyLists: false).buffer;
    buffer.getUint8();

    expect(() => buffer.getInt64List(2), throwsRangeError);
    expect(buffer.getInt64List(1).single, -BigInt.one);
    expect(buffer.getUint8(), 42);
    expect(buffer.hasRemaining, isFalse);
  });

  test('SseCodec fallback reports DCO panic messages', () {
    expect(
      () => codec.decodeObject(<dynamic>[3, 'worker panic']),
      throwsA(
        isA<PanicException>().having(
          (error) => error.message,
          'message',
          'worker panic',
        ),
      ),
    );
  });

  test('SseCodec rejects errors without an error decoder', () {
    final codecWithoutError = SseCodec<int, _DecodedError>(
      decodeSuccessData: (deserializer) => deserializer.buffer.getInt32(),
      decodeErrorData: null,
    );

    expect(
      () => codecWithoutError.decodeObject(_message(action: 1, value: 9)),
      throwsA(
        isA<Exception>().having(
          (error) => error.toString(),
          'message',
          contains('no decodeErrorData'),
        ),
      ),
    );
  });
}

Uint8List _message({required int action, int? value}) {
  final bytes = ByteData(value == null ? 1 : 5)..setUint8(0, action);
  if (value != null) {
    bytes.setInt32(1, value, Endian.host);
  }
  return bytes.buffer.asUint8List();
}

class _DecodedError implements Exception {
  final int value;

  const _DecodedError(this.value);
}
