import 'dart:collection';
import 'dart:typed_data' hide Int64List, Uint64List;

import 'package:calivene/src/generalized_typed_data/common.dart';

class _Int64OrUint64List extends TypedList<BigInt, BigInt> {
  @override
  final List<BigInt> inner;

  /// {@macro calivene.only_for_generated_code}
  _Int64OrUint64List.raw(this.inner);

  /// {@macro calivene.internal}
  Uint8List? get hostBytes {
    final list = inner;
    return list is _HostInt64View ? list.bytes : null;
  }

  @override
  BigInt inner2outer(BigInt value) => value;

  @override
  BigInt outer2inner(Object? value) {
    if (value is int) return BigInt.from(value);
    if (value is BigInt) return value;
    throw ArgumentError.value(value);
  }
}

/// A list whose elements are Int64
class Int64List extends _Int64OrUint64List {
  /// {@macro calivene.only_for_generated_code}
  Int64List.raw(super.inner) : super.raw();

  /// Construct a list
  factory Int64List(int length) =>
      Int64List.raw(List.filled(length, BigInt.zero));

  /// Construct a list
  factory Int64List.fromList(List<int> list) =>
      Int64List.raw(list.map(BigInt.from).toList());

  /// Views bytes containing signed integers in host byte order.
  Int64List.fromHostBytes(Uint8List bytes)
    : this.raw(_HostInt64View(bytes, signed: true));

  // /// Construct a list
  // factory Int64List.view(ByteBuffer buffer, [int offset = 0, int? length]) =>
  //     Int64List.from(BigInt64Array.view(buffer, offset, length));
  //
  // /// Construct a list
  // factory Int64List.sublistView(TypedData array,
  //         [int offset = 0, int? length]) =>
  //     Int64List.from(BigInt64Array.sublistView(array, offset, length));
}

/// A list whose elements are Uint64
class Uint64List extends _Int64OrUint64List {
  /// {@macro calivene.only_for_generated_code}
  Uint64List.raw(super.inner) : super.raw();

  /// Construct a list
  factory Uint64List(int length) =>
      Uint64List.raw(List.filled(length, BigInt.zero));

  /// Construct a list
  factory Uint64List.fromList(List<int> list) =>
      Uint64List.raw(list.map(BigInt.from).toList());

  /// Views bytes containing unsigned integers in host byte order.
  Uint64List.fromHostBytes(Uint8List bytes)
    : this.raw(_HostInt64View(bytes, signed: false));

  // /// Construct a list
  // factory Uint64List.view(ByteBuffer buffer, [int offset = 0, int? length]) =>
  //     Uint64List.from(BigUint64Array.view(buffer, offset, length));
  //
  // /// Construct a list
  // factory Uint64List.sublistView(TypedData array,
  //         [int offset = 0, int? length]) =>
  //     Uint64List.from(BigUint64Array.sublistView(array, offset, length));
}

class _HostInt64View extends ListBase<BigInt> {
  _HostInt64View(Uint8List bytes, {required this.signed})
    : _data = ByteData.sublistView(bytes),
      length = bytes.lengthInBytes ~/ 8 {
    if (bytes.lengthInBytes % 8 != 0) {
      throw ArgumentError('The byte length must be a multiple of eight');
    }
  }

  final ByteData _data;
  final bool signed;

  Uint8List get bytes => Uint8List.sublistView(_data);

  @override
  final int length;

  @override
  set length(int value) => throw UnsupportedError('Fixed-length integer view');

  @override
  BigInt operator [](int index) {
    RangeError.checkValidIndex(index, this);
    final offset = index * 8;
    return signed
        ? byteDataGetInt64(_data, offset, Endian.host)
        : byteDataGetUint64(_data, offset, Endian.host);
  }

  @override
  void operator []=(int index, BigInt value) {
    RangeError.checkValidIndex(index, this);
    byteDataSetInt64(_data, index * 8, value.toSigned(64), Endian.host);
  }
}

/// {@macro calivene.internal}
void byteDataSetInt64FromInt(
  ByteData data,
  int offset,
  int value,
  Endian endian,
) => byteDataSetInt64(data, offset, BigInt.from(value), endian);

/// {@macro calivene.internal}
int byteDataGetInt64AsInt(ByteData data, int offset, Endian endian) =>
    byteDataGetInt64(data, offset, endian).toInt();

/// {@macro calivene.internal}
void byteDataSetUint64(
  ByteData byteData,
  int byteOffset,
  BigInt value,
  Endian endian,
) => byteDataSetInt64(byteData, byteOffset, value.toSigned(64), endian);

/// {@macro calivene.internal}
void byteDataSetInt64(
  ByteData byteData,
  int byteOffset,
  BigInt value,
  Endian endian,
) {
  // Quite hacky, should improve if used frequently in the future
  // Or use `fixnum` https://pub.dev/documentation/fixnum/latest/fixnum/Int64/toBytes.html
  // Related: https://github.com/dart-lang/sdk/issues/10275
  final lo = (value & BigInt.from(0xffffffff)).toInt();
  final hi = (value >> 32).toInt();
  if (endian == Endian.little) {
    byteData.setInt32(byteOffset, lo, endian);
    byteData.setInt32(byteOffset + 4, hi, endian);
  } else if (endian == Endian.big) {
    byteData.setInt32(byteOffset, hi, endian);
    byteData.setInt32(byteOffset + 4, lo, endian);
  } else {
    throw UnimplementedError("Unknown endian");
  }
}

/// {@macro calivene.internal}
BigInt byteDataGetUint64(ByteData byteData, int byteOffset, Endian endian) {
  final lo = BigInt.from(byteData.getUint32(byteOffset, endian));
  final hi = BigInt.from(byteData.getUint32(byteOffset + 4, endian));
  if (endian == Endian.little) {
    return lo + (hi << 32);
  } else if (endian == Endian.big) {
    return (lo << 32) + hi;
  } else {
    throw UnimplementedError("Unknown endian");
  }
}

/// {@macro calivene.internal}
BigInt byteDataGetInt64(ByteData byteData, int byteOffset, Endian endian) {
  return byteDataGetUint64(byteData, byteOffset, endian).toSigned(64);
}
