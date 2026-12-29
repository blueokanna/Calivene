import 'dart:typed_data';

/// Both native FFI and the Wasm bridge accept signed 32-bit byte counts.
const maxWireBufferLength = 0x7fffffff;

/// Check the full Dart integer before passing it to a narrowing FFI call.
int checkedWireBufferLength(int length) =>
    RangeError.checkValueInInterval(length, 0, maxWireBufferLength, 'length');

/// {@macro calivene.internal}
typedef BaseGeneralizedUint8ListRaw<PtrType> = ({PtrType ptr, int length});

/// {@macro calivene.internal}
abstract interface class BaseGeneralizedUint8List<PtrType> {
  /// {@macro calivene.internal}
  int get length;

  /// {@macro calivene.internal}
  void resize(int newLen);

  /// {@macro calivene.internal}
  void dispose();

  /// {@macro calivene.internal}
  void operator []=(int index, int value);

  /// {@macro calivene.internal}
  void setRange(int start, int end, Uint8List data);

  /// {@macro calivene.internal}
  BaseGeneralizedUint8ListRaw<PtrType> intoRaw();
}
