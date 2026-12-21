import 'dart:js_interop';
import 'dart:typed_data';

import 'package:calivene/src/platform_types/platform_types.dart';
import 'package:web/web.dart' as web;

/// {@macro calivene.only_for_generated_code}
typedef NativePortType = web.EventTarget;

/// {@macro calivene.only_for_generated_code}
typedef WireSyncRust2DartDco = Object?;

/// {@macro calivene.only_for_generated_code}
typedef WireSyncRust2DartSse = JSUint8Array;

/// {@macro calivene.internal}
Uint8List wireSyncRust2DartSseAsUint8ListView(WireSyncRust2DartSse raw) =>
    raw.toDart;

/// {@macro calivene.only_for_generated_code}
typedef PlatformPointer = int;

/// {@macro calivene.only_for_generated_code}
typedef PlatformInt64 = BigInt;

/// {@macro calivene.only_for_generated_code}
typedef DartPostCObject = void;

/// {@macro calivene.only_for_generated_code}
class ExternalLibrary extends BaseExternalLibrary {
  /// {@macro calivene.only_for_generated_code}
  final String wasmBindgenName;

  /// {@macro calivene.only_for_generated_code}
  const ExternalLibrary({
    required super.debugInfo,
    this.wasmBindgenName = 'wasm_bindgen',
  });
}

/// {@macro calivene.internal}
class PlatformPointerUtil {
  /// {@macro calivene.internal}
  static PlatformPointer ptrFromInt(int ptr) => ptr;

  /// {@macro calivene.internal}
  static int ptrToInt(int ptr) => ptr;

  /// {@macro calivene.internal}
  static PlatformInt64 ptrToPlatformInt64(PlatformPointer ptr) =>
      BigInt.from(ptrToInt(ptr));

  /// {@macro calivene.internal}
  static PlatformPointer nullPtr() => 0;

  /// {@macro calivene.internal}
  static bool isNullPtr(PlatformPointer ptr) => ptr == 0;
}

/// {@macro calivene.internal}
class PlatformInt64Util {
  /// {@macro calivene.internal}
  static PlatformInt64 from(int value) => PlatformInt64.from(value);
}
