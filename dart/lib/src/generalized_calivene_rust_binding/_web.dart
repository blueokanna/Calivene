// ignore_for_file: non_constant_identifier_names

import 'dart:js_interop';
import 'dart:js_interop_unsafe';

import 'package:calivene/src/generalized_uint8list/generalized_uint8list.dart';
import 'package:calivene/src/platform_types/_web.dart';
import 'package:web/web.dart' as web;

/// {@macro calivene.only_for_generated_code}
class GeneralizedCaliveneRustBinding {
  final String _wasmBindgenName;

  /// {@macro calivene.only_for_generated_code}
  GeneralizedCaliveneRustBinding(
    ExternalLibrary externalLibrary, {
    String nativeSymbolPrefix = '',
  }) : _wasmBindgenName = externalLibrary.wasmBindgenName;

  /// {@macro calivene.only_for_generated_code}
  void storeDartPostCObject() {}

  /// {@macro calivene.only_for_generated_code}
  void initCaliveneDartApiDl() {}

  /// {@macro calivene.only_for_generated_code}
  void initShutdownWatcher() {}

  /// {@macro calivene.only_for_generated_code}
  void pdeFfiDispatcherPrimary({
    required int funcId,
    required NativePortType port,
    required PlatformGeneralizedUint8ListPtr ptr,
    required int rustVecLen,
    required int dataLen,
  }) {
    _wasmBindgen.calivene_pde_ffi_dispatcher_primary(
      funcId,
      port,
      ptr,
      rustVecLen,
      dataLen,
    );
  }

  /// {@macro calivene.only_for_generated_code}
  WireSyncRust2DartSse pdeFfiDispatcherSync({
    required int funcId,
    required PlatformGeneralizedUint8ListPtr ptr,
    required int rustVecLen,
    required int dataLen,
  }) {
    return _wasmBindgen.calivene_pde_ffi_dispatcher_sync(
      funcId,
      ptr,
      rustVecLen,
      dataLen,
    );
  }

  /// {@macro calivene.only_for_generated_code}
  void dartFnDeliverOutput({
    required int callId,
    required PlatformGeneralizedUint8ListPtr ptr,
    required int rustVecLen,
    required int dataLen,
  }) {
    return _wasmBindgen.calivene_dart_fn_deliver_output(
      callId,
      ptr,
      rustVecLen,
      dataLen,
    );
  }

  /// {@macro calivene.only_for_generated_code}
  int getRustContentHash() => _wasmBindgen.calivene_get_rust_content_hash();

  /// {@macro calivene.only_for_generated_code}
  PlatformPointer dartOpaqueDart2RustEncode(
    Object object,
    NativePortType dartHandlerPort,
  ) => _wasmBindgen.calivene_dart_opaque_dart2rust_encode(
    object.toExternalReference,
    dartHandlerPort,
  );

  /// {@macro calivene.only_for_generated_code}
  Object dartOpaqueRust2DartDecode(int ptr) =>
      _wasmBindgen.calivene_dart_opaque_rust2dart_decode(ptr).toDartObject!;

  /// {@macro calivene.only_for_generated_code}
  void dartOpaqueDropThreadBoxPersistentHandle(int ptr) =>
      _wasmBindgen.calivene_dart_opaque_drop_thread_box_persistent_handle(ptr);

  /// {@macro calivene.only_for_generated_code}
  void freeWireSyncRust2DartDco(WireSyncRust2DartDco raw) {}

  /// {@macro calivene.only_for_generated_code}
  void freeWireSyncRust2DartSse(WireSyncRust2DartSse raw) {}

  /// {@macro calivene.only_for_generated_code}
  _JSWasmBindgen get _wasmBindgen {
    final jsObject = web.window.getProperty(_wasmBindgenName.toJS) as JSObject;
    return _JSWasmBindgen(jsObject);
  }
}

/// {@macro calivene.only_for_generated_code}
extension type _JSWasmBindgen(JSObject _) implements JSObject {
  /// {@macro calivene.only_for_generated_code}
  @JS("calivene_pde_ffi_dispatcher_primary")
  external void calivene_pde_ffi_dispatcher_primary(
    int funcId,
    NativePortType port,
    PlatformGeneralizedUint8ListPtr ptr,
    int rustVecLen,
    int dataLen,
  );

  /// {@macro calivene.only_for_generated_code}
  @JS("calivene_pde_ffi_dispatcher_sync")
  external WireSyncRust2DartSse calivene_pde_ffi_dispatcher_sync(
    int funcId,
    PlatformGeneralizedUint8ListPtr ptr,
    int rustVecLen,
    int dataLen,
  );

  /// {@macro calivene.only_for_generated_code}
  @JS("calivene_dart_fn_deliver_output")
  external void calivene_dart_fn_deliver_output(
    int callId,
    PlatformGeneralizedUint8ListPtr ptr,
    int rustVecLen,
    int dataLen,
  );

  /// {@macro calivene.only_for_generated_code}
  @JS("calivene_get_rust_content_hash")
  external int calivene_get_rust_content_hash();

  /// {@macro calivene.only_for_generated_code}
  @JS("calivene_dart_opaque_dart2rust_encode")
  external int calivene_dart_opaque_dart2rust_encode(
    ExternalDartReference<Object?> object,
    NativePortType dartHandlerPort,
  );

  /// {@macro calivene.only_for_generated_code}
  @JS("calivene_dart_opaque_rust2dart_decode")
  external ExternalDartReference<Object?> calivene_dart_opaque_rust2dart_decode(
    int ptr,
  );

  /// {@macro calivene.only_for_generated_code}
  @JS("calivene_dart_opaque_drop_thread_box_persistent_handle")
  external void calivene_dart_opaque_drop_thread_box_persistent_handle(int ptr);
}
