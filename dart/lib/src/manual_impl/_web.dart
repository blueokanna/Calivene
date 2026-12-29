import 'dart:js_interop';

import 'package:calivene/src/generalized_typed_data/_web.dart';
import 'package:calivene/src/platform_types/_web.dart';
import 'package:calivene/src/platform_utils/_web.dart';

/// {@macro calivene.internal}
List<dynamic> wireSyncRust2DartDcoIntoDart(WireSyncRust2DartDco syncReturn) =>
    dcoDecodeList(syncReturn);

/// {@macro calivene.only_for_generated_code}
int dcoDecodePrimitiveInt(Object? raw) {
  if (raw is int) return raw;
  if (raw is double && raw.isFinite && raw == raw.truncateToDouble()) {
    return raw.toInt();
  }
  throw Exception(
    'dcoDecodePrimitiveInt see unexpected type=${raw.runtimeType} value=$raw',
  );
}

/// {@macro calivene.only_for_generated_code}
String dcoDecodeString(Object? raw) {
  if (raw is String) return raw;
  final value = raw.jsify();
  if (value.isA<JSString>()) return (value as JSString).toDart;
  throw Exception(
    'dcoDecodeString see unexpected type=${raw.runtimeType} value=$raw',
  );
}

/// {@macro calivene.only_for_generated_code}
List<dynamic> dcoDecodeList(Object? raw) {
  if (raw is List<dynamic>) return raw;
  final dartified = maybeDartify(raw);
  if (dartified is List<dynamic>) return dartified;
  throw Exception(
    'dcoDecodeList see unexpected type=${raw.runtimeType} value=$raw',
  );
}

/// {@macro calivene.only_for_generated_code}
BigInt dcoDecodeI64(Object? raw) => jsBigIntToDartBigInt(raw);

/// {@macro calivene.only_for_generated_code}
BigInt dcoDecodeU64(Object? raw) => jsBigIntToDartBigInt(raw);

/// {@macro calivene.only_for_generated_code}
Int64List dcoDecodeInt64List(Object? raw) =>
    Int64List.raw(_toListBigInt(dcoDecodeList(raw)));

/// {@macro calivene.only_for_generated_code}
Uint64List dcoDecodeUint64List(Object? raw) =>
    Uint64List.raw(_toListBigInt(dcoDecodeList(raw)));

List<BigInt> _toListBigInt(List<dynamic> raw) =>
    raw.map((x) => jsBigIntToDartBigInt(x!)).toList();

/// {@macro calivene.only_for_generated_code}
JSAny cstEncodeInt64List(List<BigInt> raw) =>
    _JSBigInt64Array(_cstEncodeBigIntList(raw));

/// {@macro calivene.only_for_generated_code}
JSAny cstEncodeUint64List(List<BigInt> raw) =>
    _JSBigUint64Array(_cstEncodeBigIntList(raw));

JSArray<JSBigInt> _cstEncodeBigIntList(List<BigInt> raw) =>
    raw.map((value) => castNativeBigInt(value) as JSBigInt).toList().toJS;

@JS('BigInt64Array')
extension type _JSBigInt64Array._(JSObject _) implements JSObject {
  external factory _JSBigInt64Array(JSArray<JSBigInt> values);
}

@JS('BigUint64Array')
extension type _JSBigUint64Array._(JSObject _) implements JSObject {
  external factory _JSBigUint64Array(JSArray<JSBigInt> values);
}

/// {@macro calivene.only_for_generated_code}
BigInt sseEncodeCastedPrimitiveI64(int raw) => BigInt.from(raw);

const _maxExactInteger = 9007199254740991;
final _maxExactTimestamp = BigInt.from(_maxExactInteger);
final _minExactTimestamp = -_maxExactTimestamp;
final _microsecondsPerMillisecond = BigInt.from(
  Duration.microsecondsPerMillisecond,
);

/// {@macro calivene.only_for_generated_code}
BigInt sseEncodeTimestamp(DateTime value) {
  final micros = value.microsecondsSinceEpoch;
  if (micros >= -_maxExactInteger && micros <= _maxExactInteger) {
    return BigInt.from(micros);
  }
  // Dart2JS stores epoch milliseconds and the microsecond remainder separately.
  return BigInt.from(value.millisecondsSinceEpoch) *
          _microsecondsPerMillisecond +
      BigInt.from(value.microsecond);
}

/// {@macro calivene.only_for_generated_code}
DateTime sseDecodeTimestamp(BigInt value) {
  if (value >= _minExactTimestamp && value <= _maxExactTimestamp) {
    return DateTime.fromMicrosecondsSinceEpoch(value.toInt(), isUtc: true);
  }
  final remainder = value % _microsecondsPerMillisecond;
  final millis = (value - remainder) ~/ _microsecondsPerMillisecond;
  final base = DateTime.fromMillisecondsSinceEpoch(millis.toInt(), isUtc: true);
  return remainder == BigInt.zero
      ? base
      : base.add(Duration(microseconds: remainder.toInt()));
}

/// {@macro calivene.only_for_generated_code}
BigInt sseEncodeCastedPrimitiveU64(int raw) => BigInt.from(raw);
