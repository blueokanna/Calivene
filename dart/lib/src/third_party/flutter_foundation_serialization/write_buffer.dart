/// Copied and modified from https://github.com/flutter/flutter/blob/master/packages/flutter/lib/src/foundation/serialization.dart
library;

import 'dart:math' as math;
import 'dart:typed_data';

import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/generalized_typed_data/generalized_typed_data.dart';
import 'package:calivene/src/generalized_uint8list/generalized_uint8list.dart';

// NOTE MAIN MODIFICATION:
// * Uint8List -> BaseGeneralizedUint8List
/// Write-only buffer for incrementally building a [ByteData] instance.
///
/// A WriteBuffer instance can be used only once. Attempts to reuse will result
/// in [StateError]s being thrown.
///
/// The byte order used is [Endian.host] throughout.
class WriteBuffer {
  /// Creates an interface for incrementally building a [ByteData] instance.
  /// [startCapacity] determines the start size of the [WriteBuffer] in bytes.
  /// The closer that value is to the real size used, the better the
  /// performance.
  factory WriteBuffer({
    int startCapacity = 8,
    required GeneralizedCaliveneRustBinding binding,
  }) {
    if (startCapacity < 1) {
      throw RangeError.range(
        startCapacity,
        1,
        maxWireBufferLength,
        'startCapacity',
      );
    }
    return WriteBuffer._(PlatformGeneralizedUint8List(startCapacity, binding));
  }

  WriteBuffer._(this._buffer);

  final PlatformGeneralizedUint8List _buffer;
  int _currentSize = 0;
  bool _isDone = false;
  ByteData? _scalarView;

  void _checkOpen() {
    if (_isDone) throw StateError('The $runtimeType has released its buffer.');
  }

  // The underlying native pointer can move on growth. Acquire the view after
  // reserving space and discard it before any operation that invalidates it.
  ByteData _scalar(int width) {
    _checkOpen();
    final end = _currentSize + width;
    if (end > _buffer.length) _resize(end);
    return _scalarView ??= borrowBufferBytes(_buffer);
  }

  void _append(Uint8List data) {
    _checkOpen();
    final int newSize = _currentSize + data.length;
    if (newSize > _buffer.length) {
      _resize(newSize);
    }
    _buffer.setRange(_currentSize, newSize, data);
    _currentSize = newSize;
  }

  void _resize(int minimum) {
    final doubleLength = math.min(_buffer.length * 2, maxWireBufferLength);
    final newLength = math.max(minimum, doubleLength);
    _scalarView = null;
    _buffer.resize(newLength);
  }

  /// Write a Uint8 into the buffer.
  void putUint8(int byte) {
    _checkOpen();
    if (_currentSize == _buffer.length) _resize(_currentSize + 1);
    _buffer[_currentSize] = byte;
    _currentSize++;
  }

  /// Write a Uint16 into the buffer.
  void putUint16(int value, {Endian? endian}) {
    _scalar(2).setUint16(_currentSize, value, endian ?? Endian.host);
    _currentSize += 2;
  }

  /// Write a Uint32 into the buffer.
  void putUint32(int value, {Endian? endian}) {
    _scalar(4).setUint32(_currentSize, value, endian ?? Endian.host);
    _currentSize += 4;
  }

  /// Write a Uint64 into the buffer.
  void putBigUint64(BigInt value, {Endian? endian}) {
    byteDataSetUint64(_scalar(8), _currentSize, value, endian ?? Endian.host);
    _currentSize += 8;
  }

  /// Write an Int8 into the buffer.
  void putInt8(int value) => putUint8(value);

  /// Write an Int16 into the buffer.
  void putInt16(int value, {Endian? endian}) {
    _scalar(2).setInt16(_currentSize, value, endian ?? Endian.host);
    _currentSize += 2;
  }

  /// Write an Int32 into the buffer.
  void putInt32(int value, {Endian? endian}) {
    _scalar(4).setInt32(_currentSize, value, endian ?? Endian.host);
    _currentSize += 4;
  }

  /// Write an Int64 into the buffer.
  void putInt64(int value, {Endian? endian}) {
    byteDataSetInt64FromInt(
      _scalar(8),
      _currentSize,
      value,
      endian ?? Endian.host,
    );
    _currentSize += 8;
  }

  /// Write an Int64 into the buffer.
  void putBigInt64(BigInt value, {Endian? endian}) {
    byteDataSetInt64(_scalar(8), _currentSize, value, endian ?? Endian.host);
    _currentSize += 8;
  }

  /// Write a Float32 into the buffer.
  void putFloat32(double value, {Endian? endian}) {
    _scalar(4).setFloat32(_currentSize, value, endian ?? Endian.host);
    _currentSize += 4;
  }

  /// Write an Float64 into the buffer.
  void putFloat64(double value, {Endian? endian}) {
    _scalar(8).setFloat64(_currentSize, value, endian ?? Endian.host);
    _currentSize += 8;
  }

  /// Write all the values from a [Uint8List] into the buffer.
  void putUint8List(Uint8List list) {
    _append(list);
  }

  /// Write all the values from an [Uint16List] into the buffer.
  void putUint16List(Uint16List list) {
    _append(Uint8List.sublistView(list));
  }

  /// Write all the values from an [Uint32List] into the buffer.
  void putUint32List(Uint32List list) {
    _append(Uint8List.sublistView(list));
  }

  /// Write all the values from an [Uint64List] into the buffer.
  void putUint64List(Uint64List list) {
    _checkOpen();
    final bytes = list.hostBytes;
    if (bytes != null) {
      _append(bytes);
      return;
    }
    for (final value in list) {
      putBigUint64(value);
    }
  }

  /// Write all the values from an [Int8List] into the buffer.
  void putInt8List(Int8List list) {
    _append(Uint8List.sublistView(list));
  }

  /// Write all the values from an [Int16List] into the buffer.
  void putInt16List(Int16List list) {
    _append(Uint8List.sublistView(list));
  }

  /// Write all the values from an [Int32List] into the buffer.
  void putInt32List(Int32List list) {
    _append(Uint8List.sublistView(list));
  }

  /// Write all the values from an [Int64List] into the buffer.
  void putInt64List(Int64List list) {
    _checkOpen();
    final bytes = list.hostBytes;
    if (bytes != null) {
      _append(bytes);
      return;
    }
    for (final value in list) {
      putBigInt64(value);
    }
  }

  /// Write all the values from a [Float32List] into the buffer.
  void putFloat32List(Float32List list) {
    _append(Uint8List.sublistView(list));
  }

  /// Write all the values from a [Float64List] into the buffer.
  void putFloat64List(Float64List list) {
    _append(Uint8List.sublistView(list));
  }

  /// NOTE: We do not call `resize()` to shrink the buffer (which makes the
  /// API nicer since there is no need to pass around the extra size variable).
  /// This is to avoid overhead.
  ///
  /// Details:
  /// The internal implementation of `resize` (to shrink) contains a
  /// call to the Rust `std::Vec::shrink_to_fit`.
  /// By looking at source, we see it eventually calls `Allocator::shrink`.
  /// The default implementation even do alloc-copy-dealloc which contains
  /// a memory copy. Other implementations may be faster, but still
  /// it is overhead.
  WriteBufferRaw intoRaw() {
    _checkOpen();
    _scalarView = null;
    final raw = _buffer.intoRaw();
    _isDone = true;
    return (ptr: raw.ptr, rustVecLen: raw.length, dataLen: _currentSize);
  }

  /// Releases the buffer, rejecting repeated disposal or prior ownership transfer.
  void dispose() {
    _checkOpen();
    _isDone = true;
    _scalarView = null;
    _buffer.dispose();
  }
}

/// {@macro calivene.internal}
typedef WriteBufferRaw = ({
  PlatformGeneralizedUint8ListPtr ptr,
  int rustVecLen,
  int dataLen,
});
