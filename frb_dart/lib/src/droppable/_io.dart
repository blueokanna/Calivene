import 'dart:ffi' as ffi;

/// {@macro calivene.internal}
class DroppableBase implements ffi.Finalizable {}

/// {@macro calivene.internal}
typedef CrossPlatformFinalizer = ffi.NativeFinalizer;

/// {@macro calivene.internal}
typedef CrossPlatformFinalizerArg = ffi.Pointer<ffi.NativeFinalizerFunction>;

/// {@macro calivene.internal}
extension ExtFinalizer on ffi.NativeFinalizer {
  /// {@macro calivene.internal}
  void attachCrossPlatform(
    ffi.Finalizable value,
    ffi.Pointer<ffi.Void> token, {
    Object? detach,
    int? externalSizeOnNative,
  }) =>
      attach(value, token, detach: detach, externalSize: externalSizeOnNative);
}
