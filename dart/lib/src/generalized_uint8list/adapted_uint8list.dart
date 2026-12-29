import 'dart:js_interop';
import 'dart:typed_data';

import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/generalized_uint8list/generalized_uint8list.dart';

/// Thin adapter to let [Uint8List] match interface of [BaseGeneralizedUint8List]
class AdaptedUint8List implements BaseGeneralizedUint8List<JSUint8Array> {
  Uint8List? _inner;

  Uint8List get _bytes =>
      _inner ?? (throw StateError('The Web buffer has been released.'));

  /// {@macro calivene.internal}
  AdaptedUint8List(int length, GeneralizedCaliveneRustBinding binding)
    : _inner = Uint8List(checkedWireBufferLength(length));

  @override
  int get length => _inner?.length ?? 0;

  @override
  void operator []=(int index, int value) => _bytes[index] = value;

  @override
  void dispose() {
    if (_inner == null) throw StateError('The Web buffer has been released.');
    _inner = null;
  }

  @override
  BaseGeneralizedUint8ListRaw<JSUint8Array> intoRaw() {
    final bytes = _bytes;
    final result = (ptr: bytes.toJS, length: bytes.length);
    _inner = null;
    return result;
  }

  @override
  void resize(int newLen) {
    final old = _bytes;
    _inner = Uint8List(checkedWireBufferLength(newLen))
      ..setRange(0, newLen < old.length ? newLen : old.length, old);
  }

  @override
  void setRange(int start, int end, Uint8List data) =>
      _bytes.setRange(start, end, data);
}

/// Internal serializer view. Discard before resizing or releasing the buffer.
ByteData borrowBufferBytes(AdaptedUint8List buffer) =>
    ByteData.sublistView(buffer._bytes);
