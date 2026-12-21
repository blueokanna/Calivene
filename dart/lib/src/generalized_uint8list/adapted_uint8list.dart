import 'dart:js_interop';
import 'dart:typed_data';

import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/generalized_uint8list/generalized_uint8list.dart';

/// Thin adapter to let [Uint8List] match interface of [BaseGeneralizedUint8List]
class AdaptedUint8List implements BaseGeneralizedUint8List<JSUint8Array> {
  Uint8List _inner;

  /// {@macro calivene.internal}
  AdaptedUint8List(int length, GeneralizedCaliveneRustBinding binding)
    : _inner = Uint8List(length);

  @override
  int get length => _inner.length;

  @override
  void operator []=(int index, int value) => _inner[index] = value;

  @override
  void dispose() {}

  @override
  BaseGeneralizedUint8ListRaw<JSUint8Array> intoRaw() =>
      (ptr: _inner.toJS, length: _inner.length);

  @override
  void resize(int newLen) {
    final old = _inner;
    _inner = Uint8List(newLen);
    _inner.setRange(0, old.length, old);
  }

  @override
  void setRange(int start, int end, Uint8List data) =>
      _inner.setRange(start, end, data);
}
