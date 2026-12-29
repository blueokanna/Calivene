import 'dart:ffi' as ffi;
import 'dart:typed_data';

import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/generalized_uint8list/generalized_uint8list.dart';

/// The Rust `std::Vec<u8>` on the Dart side.
/// Must call `dispose` manually, otherwise the memory will be leaked.
class RustVecU8 implements BaseGeneralizedUint8List<ffi.Pointer<ffi.Uint8>> {
  // A null pointer field marks disposal or an ownership transfer.
  ffi.Pointer<ffi.Uint8>? _ptr;

  ffi.Pointer<ffi.Uint8> get _ownedPtr =>
      _ptr ?? (throw StateError('The Rust vector has been released.'));

  /// {@macro calivene.internal}
  @override
  int get length => _length;
  int _length;

  /// {@macro calivene.internal}
  final GeneralizedCaliveneRustBinding binding;

  Uint8List? _cachedView;

  Uint8List get _bytes =>
      _cachedView ?? (throw StateError('The Rust vector has been released.'));

  /// {@macro calivene.internal}
  RustVecU8(this._length, this.binding)
    : _ptr = binding.rustVecU8New(checkedWireBufferLength(_length)) {
    try {
      _cachedView = _ownedPtr.asTypedList(_length);
    } catch (_) {
      // A failed constructor cannot return the owner to its caller.
      dispose();
      rethrow;
    }
  }

  /// {@macro calivene.internal}
  @override
  void resize(int newLen) {
    final resized = binding.rustVecU8Resize(
      _ownedPtr,
      _length,
      checkedWireBufferLength(newLen),
    );
    // After a successful resize only the new allocation is valid. Keep its
    // ownership for caller cleanup if constructing the replacement view fails.
    _cachedView = null;
    _ptr = resized;
    _length = newLen;
    _cachedView = resized.asTypedList(newLen);
  }

  /// {@macro calivene.internal}
  @override
  BaseGeneralizedUint8ListRaw<ffi.Pointer<ffi.Uint8>> intoRaw() {
    final ptr = _ownedPtr;
    final length = _length;
    _forget();
    return (ptr: ptr, length: length);
  }

  /// {@macro calivene.internal}
  @override
  void dispose() {
    // Set ptr to null before calling free to avoid potential
    // double-free when error happens
    final ptr = _ownedPtr;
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
    _bytes[index] = value;
  }

  /// {@macro calivene.internal}
  @override
  void setRange(int start, int end, Uint8List data) {
    _bytes.setRange(start, end, data);
  }
}

/// Internal serializer view. Discard before resizing or releasing the vector.
ByteData borrowBufferBytes(RustVecU8 buffer) =>
    ByteData.sublistView(buffer._bytes);
