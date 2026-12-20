/// Copied and modified from https://github.com/flutter/flutter/blob/master/packages/flutter/lib/src/foundation/serialization.dart
library;

import 'dart:typed_data';

import 'package:flutter_rust_bridge/src/generalized_typed_data/generalized_typed_data.dart';

/// Read-only buffer for reading sequentially from a [ByteData] instance.
///
/// The byte order used is [Endian.host] throughout.
class ReadBuffer {
  /// Creates a [ReadBuffer] for reading from the specified [data].
  ReadBuffer(this.data, {bool copyLists = true}) : _copyLists = copyLists;

  /// The underlying data being read.
  final ByteData data;
  final bool _copyLists;

  /// The position to read next.
  int _position = 0;

  /// Whether the buffer has data remaining to read.
  bool get hasRemaining => _position < data.lengthInBytes;

  /// Reads a Uint8 from the buffer.
  int getUint8() {
    return data.getUint8(_position++);
  }

  /// Reads a Uint16 from the buffer.
  int getUint16({Endian? endian}) {
    final int value = data.getUint16(_position, endian ?? Endian.host);
    _position += 2;
    return value;
  }

  /// Reads a Uint32 from the buffer.
  int getUint32({Endian? endian}) {
    final int value = data.getUint32(_position, endian ?? Endian.host);
    _position += 4;
    return value;
  }

  // /// Reads a Uint64 from the buffer.
  // int getUint64({Endian? endian}) => getBigUint64(endian: endian).toInt();

  /// Reads a Uint64 from the buffer.
  BigInt getBigUint64({Endian? endian}) {
    final value = byteDataGetUint64(data, _position, endian ?? Endian.host);
    _position += 8;
    return value;
  }

  // NOTE ADD some of these functions
  /// Reads an Int8 from the buffer.
  int getInt8({Endian? endian}) {
    return data.getInt8(_position++);
  }

  /// Reads an Int16 from the buffer.
  int getInt16({Endian? endian}) {
    final int value = data.getInt16(_position, endian ?? Endian.host);
    _position += 2;
    return value;
  }

  /// Reads an Int32 from the buffer.
  int getInt32({Endian? endian}) {
    final int value = data.getInt32(_position, endian ?? Endian.host);
    _position += 4;
    return value;
  }

  /// Reads an Int64 from the buffer.
  int getInt64({Endian? endian}) => getBigInt64(endian: endian).toInt();

  /// Reads an Int64 from the buffer.
  BigInt getBigInt64({Endian? endian}) {
    final value = byteDataGetInt64(data, _position, endian ?? Endian.host);
    _position += 8;
    return value;
  }

  /// Reads a Float32 from the buffer.
  double getFloat32({Endian? endian}) {
    // _alignTo(4);
    final double value = data.getFloat32(_position, endian ?? Endian.host);
    _position += 4;
    return value;
  }

  /// Reads a Float64 from the buffer.
  double getFloat64({Endian? endian}) {
    // _alignTo(8);
    final double value = data.getFloat64(_position, endian ?? Endian.host);
    _position += 8;
    return value;
  }

  /// Reads the given number of Uint8s from the buffer.
  Uint8List getUint8List(int length) {
    return _readListBytes(length, 1);
  }

  Uint8List _readListBytes(int length, int elementSize) {
    RangeError.checkValueInInterval(
      length,
      0,
      (data.lengthInBytes - _position) ~/ elementSize,
      'length',
    );
    final end = _position + length * elementSize;
    final view = Uint8List.sublistView(data, _position, end);
    _position = end;
    // A synchronous FFI result is freed when the call returns. Asynchronous
    // messages keep their buffer alive through the returned typed data view.
    if (_copyLists || view.offsetInBytes % elementSize != 0) {
      return Uint8List.fromList(view);
    }
    return view;
  }

  /// Reads the given number of Uint16s from the buffer.
  Uint16List getUint16List(int length) {
    return Uint16List.sublistView(_readListBytes(length, 2));
  }

  /// Reads the given number of Uint32s from the buffer.
  Uint32List getUint32List(int length) {
    return Uint32List.sublistView(_readListBytes(length, 4));
  }

  /// Reads the given number of Uint64s from the buffer.
  Uint64List getUint64List(int length) {
    final ans = Uint64List(length);
    for (var i = 0; i < length; ++i) {
      ans[i] = getBigUint64();
    }
    return ans;
  }

  /// Reads the given number of Int8s from the buffer.
  Int8List getInt8List(int length) {
    return Int8List.sublistView(_readListBytes(length, 1));
  }

  /// Reads the given number of Int16s from the buffer.
  Int16List getInt16List(int length) {
    return Int16List.sublistView(_readListBytes(length, 2));
  }

  /// Reads the given number of Int32s from the buffer.
  Int32List getInt32List(int length) {
    return Int32List.sublistView(_readListBytes(length, 4));
  }

  /// Reads the given number of Int64s from the buffer.
  Int64List getInt64List(int length) {
    final ans = Int64List(length);
    for (var i = 0; i < length; ++i) {
      ans[i] = getBigInt64();
    }
    return ans;
  }

  /// Reads the given number of Float32s from the buffer
  Float32List getFloat32List(int length) {
    return Float32List.sublistView(_readListBytes(length, 4));
  }

  /// Reads the given number of Float64s from the buffer.
  Float64List getFloat64List(int length) {
    return Float64List.sublistView(_readListBytes(length, 8));
  }

  // NOTE MODIFIED try remove this to simplify rust side
  // void _alignTo(int alignment) {
  //   final int mod = _position % alignment;
  //   if (mod != 0) {
  //     _position += alignment - mod;
  //   }
  // }
}
