import 'dart:ffi' as ffi;
import 'dart:typed_data';

import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/generalized_uint8list/generalized_uint8list.dart';

/// The Rust `std::Vec<u8>` on the Dart side.
/// Must call `dispose` manually, otherwise the memory will be leaked.
class RustVecU8 implements BaseGeneralizedUint8List<ffi.Pointer<ffi.Uint8>> {
  /// Null = already disposed (to avoid accidential double free)
  ffi.Pointer<ffi.Uint8>? _ptr;

  /// {@macro calivene.internal}
  @override
  int get length => _length;
  int _length;

  /// {@macro calivene.internal}
  final GeneralizedCaliveneRustBinding binding;

  Uint8List? _cachedView;

  /// {@macro calivene.internal}
  RustVecU8(this._length, this.binding) : _ptr = binding.rustVecU8New(_length) {
    _computeCachedView();
  }

  /// {@macro calivene.internal}
  @override
  void resize(int newLen) {
    _ptr = binding.rustVecU8Resize(_ptr!, _length, newLen);
    _length = newLen;
    _computeCachedView();
  }

  /// {@macro calivene.internal}
  @override
  BaseGeneralizedUint8ListRaw<ffi.Pointer<ffi.Uint8>> intoRaw() {
    final ptr = _ptr!;
    final length = _length;
    _forget();
    return (ptr: ptr, length: length);
  }

  /// {@macro calivene.internal}
  @override
  void dispose() {
    // Set ptr to null before calling free to avoid potential
    // double-free when error happens
    final ptr = _ptr!;
    final length = _length;
    _forget();
    binding.rustVecU8Free(ptr, length);
  }

  void _forget() {
    _ptr = null;
    _length = 0;
    _cachedView = null;
  }

  /// {@macro calivene.internal}
  @override
  void operator []=(int index, int value) {
    _cachedView![index] = value;
  }

  /// {@macro calivene.internal}
  @override
  void setRange(int start, int end, Uint8List data) {
    _cachedView!.setRange(start, end, data);
  }

  void _computeCachedView() {
    _cachedView = _ptr!.asTypedList(length);
  }
}
