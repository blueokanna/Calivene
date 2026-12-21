@TestOn('browser')
library;

import 'package:calivene/calivene_for_generated_web.dart';
import 'package:test/test.dart';

@JS('BigInt64Array')
extension type _JSBigInt64Array(JSObject _) implements JSObject {}

@JS('BigUint64Array')
extension type _JSBigUint64Array(JSObject _) implements JSObject {}

void main() {
  test('DCO primitive integer decoder accepts integral JavaScript numbers', () {
    expect(dcoDecodePrimitiveInt(42.0), 42);
  });

  test('DCO string decoder accepts JavaScript strings without dartify', () {
    expect(dcoDecodeString('hello'.toJS), 'hello');
  });

  test('DCO string decoder rejects JavaScript integer character codes', () {
    expect(() => dcoDecodeString(65.toJS), throwsException);
  });

  test('DCO decodes JavaScript arrays and preserves Dart lists', () {
    final values = [1, 2, 3];
    expect(dcoDecodeList(values.jsify()), values);
    expect(dcoDecodeList(values), same(values));
  });

  test('SSE converts JavaScript bytes and preserves Dart buffers', () {
    final bytes = Uint8List.fromList([0, 255]);
    expect(
      maybeDartify(bytes.toJS),
      isA<Uint8List>().having((value) => value.toList(), 'bytes', [0, 255]),
    );
    expect(maybeDartify(bytes), same(bytes));
    expect(maybeDartify(null), isNull);
  });

  test('CST int64 list encoder emits BigInt64Array', () {
    final encoded = cstEncodeInt64List([BigInt.from(-1), BigInt.zero]);

    expect(encoded.isA<_JSBigInt64Array>(), isTrue);
  });

  test('CST uint64 list encoder emits BigUint64Array', () {
    final encoded = cstEncodeUint64List([
      BigInt.zero,
      BigInt.parse('18446744073709551615'),
    ]);

    expect(encoded.isA<_JSBigUint64Array>(), isTrue);
  });
}
