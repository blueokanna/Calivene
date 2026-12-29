import 'dart:ffi';

import 'package:calivene/src/dart_c_object_into_dart/_io.dart';
import 'package:calivene/src/platform_types/_io.dart';
import 'package:calivene/src/generalized_typed_data/_io.dart';
import 'dart:typed_data' as $data;

/// Generates the dynamic Dart object from either an FFI struct or a JS value
///
/// {@macro calivene.internal}
List<dynamic> wireSyncRust2DartDcoIntoDart(WireSyncRust2DartDco syncReturn) =>
    dartCObjectIntoDart(syncReturn.ref);

/// {@macro calivene.only_for_generated_code}
int dcoDecodePrimitiveInt(Object? raw) => raw as int;

/// {@macro calivene.only_for_generated_code}
String dcoDecodeString(Object? raw) => raw as String;

/// {@macro calivene.only_for_generated_code}
List<dynamic> dcoDecodeList(Object? raw) => raw as List<dynamic>;

/// {@macro calivene.only_for_generated_code}
int dcoDecodeI64(Object? raw) => raw as int;

/// {@macro calivene.only_for_generated_code}
BigInt dcoDecodeU64(Object? raw) => BigInt.from(raw as int).toUnsigned(64);

/// {@macro calivene.only_for_generated_code}
Int64List dcoDecodeInt64List($data.Int64List raw) => Int64List.raw(raw);

/// {@macro calivene.only_for_generated_code}
Uint64List dcoDecodeUint64List($data.Uint64List raw) => Uint64List.raw(raw);

/// {@macro calivene.only_for_generated_code}
int sseEncodeCastedPrimitiveI64(int raw) => raw;

/// {@macro calivene.only_for_generated_code}
int sseEncodeTimestamp(DateTime value) => value.microsecondsSinceEpoch;

/// {@macro calivene.only_for_generated_code}
DateTime sseDecodeTimestamp(int value) =>
    DateTime.fromMicrosecondsSinceEpoch(value, isUtc: true);

/// {@macro calivene.only_for_generated_code}
BigInt sseEncodeCastedPrimitiveU64(int raw) => BigInt.from(raw);
