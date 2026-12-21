import 'dart:ffi' as ffi;

import 'package:calivene/src/ffigen_generated/multi_package.dart';
import 'package:calivene/src/generalized_uint8list/generalized_uint8list.dart';
import 'package:calivene/src/platform_types/_io.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
class GeneralizedCaliveneRustBinding {
  final MultiPackageCBinding _binding;
  final String _externalLibraryDebugInfo;

  /// Notifies Rust side of an isolate group shutdown. Initialized in
  /// [initShutdownWatcher].
  ///
  /// It is static and initialized only once since there supposed to be only
  /// one per isolate.
  static _ShutdownWatcher? _shutdownWatcher;

  /// {@macro calivene.only_for_generated_code}
  GeneralizedCaliveneRustBinding(
    ExternalLibrary externalLibrary, {
    String nativeSymbolPrefix = '',
  }) : _binding = MultiPackageCBinding.fromLookup(<T extends ffi.NativeType>(
         String name,
       ) {
         const packageSymbols = {
           'calivene_get_rust_content_hash',
           'calivene_pde_ffi_dispatcher_primary',
           'calivene_pde_ffi_dispatcher_sync',
           'calivene_dart_fn_deliver_output',
         };
         return externalLibrary.ffiDynamicLibrary.lookup<T>(
           packageSymbols.contains(name) ? '$nativeSymbolPrefix$name' : name,
         );
       }),
       _externalLibraryDebugInfo = externalLibrary.debugInfo;

  /// {@macro calivene.only_for_generated_code}
  void storeDartPostCObject() {
    try {
      _binding.store_dart_post_cobject(ffi.NativeApi.postCObject.cast());
    } on ArgumentError catch (e, s) {
      _userFriendlyDynamicLibraryErrorReporting(e, s);
      rethrow;
    }
  }

  /// {@macro calivene.only_for_generated_code}
  void initShutdownWatcher() {
    _shutdownWatcher ??= _ShutdownWatcher(
      _binding.calivene_create_shutdown_callback(),
    );
  }

  /// {@macro calivene.only_for_generated_code}
  void initCaliveneDartApiDl() => _binding.calivene_init_calivene_dart_api_dl(
    ffi.NativeApi.initializeApiDLData,
  );

  /// {@macro calivene.only_for_generated_code}
  void pdeFfiDispatcherPrimary({
    required int funcId,
    required NativePortType port,
    required PlatformGeneralizedUint8ListPtr ptr,
    required int rustVecLen,
    required int dataLen,
  }) {
    _binding.calivene_pde_ffi_dispatcher_primary(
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
    return _binding.calivene_pde_ffi_dispatcher_sync(
      funcId,
      ptr,
      rustVecLen,
      dataLen,
    );
  }

  /// {@macro calivene.only_for_generated_code}
  void dartFnDeliverOutput({
    required int callId,
    required ffi.Pointer<ffi.Uint8> ptr,
    required int rustVecLen,
    required int dataLen,
  }) {
    return _binding.calivene_dart_fn_deliver_output(
      callId,
      ptr,
      rustVecLen,
      dataLen,
    );
  }

  /// {@macro calivene.only_for_generated_code}
  int getRustContentHash() {
    try {
      return _binding.calivene_get_rust_content_hash();
    } on ArgumentError catch (e, s) {
      _userFriendlyDynamicLibraryErrorReporting(e, s);
      rethrow;
    }
  }

  /// {@macro calivene.only_for_generated_code}
  PlatformPointer dartOpaqueDart2RustEncode(
    Object object,
    NativePortType dartHandlerPort,
  ) => _binding.calivene_dart_opaque_dart2rust_encode(object, dartHandlerPort);

  /// {@macro calivene.only_for_generated_code}
  Object dartOpaqueRust2DartDecode(int ptr) =>
      _binding.calivene_dart_opaque_rust2dart_decode(ptr);

  /// {@macro calivene.only_for_generated_code}
  void dartOpaqueDropThreadBoxPersistentHandle(int ptr) =>
      _binding.calivene_dart_opaque_drop_thread_box_persistent_handle(ptr);

  /// {@macro calivene.only_for_generated_code}
  void freeWireSyncRust2DartDco(WireSyncRust2DartDco val) =>
      _binding.calivene_free_wire_sync_rust2dart_dco(val);

  /// {@macro calivene.only_for_generated_code}
  void freeWireSyncRust2DartSse(WireSyncRust2DartSse val) =>
      _binding.calivene_free_wire_sync_rust2dart_sse(val);

  /// {@macro calivene.only_for_generated_code}
  ffi.Pointer<ffi.Uint8> rustVecU8New(int len) =>
      _binding.calivene_rust_vec_u8_new(len);

  /// {@macro calivene.only_for_generated_code}
  ffi.Pointer<ffi.Uint8> rustVecU8Resize(
    ffi.Pointer<ffi.Uint8> ptr,
    int oldLen,
    int newLen,
  ) => _binding.calivene_rust_vec_u8_resize(ptr, oldLen, newLen);

  /// {@macro calivene.only_for_generated_code}
  void rustVecU8Free(ffi.Pointer<ffi.Uint8> ptr, int len) =>
      _binding.calivene_rust_vec_u8_free(ptr, len);

  void _userFriendlyDynamicLibraryErrorReporting(
    ArgumentError e,
    StackTrace s,
  ) {
    final message = e.message;
    if (message is String && message.contains('Failed to lookup symbol')) {
      throw ArgumentError(
        '$e\n'
        'This is often because the Rust library is not loaded correctly.\n'
        'Debug information of the external library: $_externalLibraryDebugInfo\n'
        'Original stack trace: $s',
      );
    }
  }
}

/// {@macro calivene.only_for_generated_code}
final class _ShutdownWatcher implements ffi.Finalizable {
  final ffi.NativeFinalizer _finalizer;

  _ShutdownWatcher(ffi.Pointer<ffi.NativeFinalizerFunction> callback)
    : _finalizer = ffi.NativeFinalizer(callback) {
    _finalizer.attach(this, ffi.Pointer.fromAddress(0));
  }
}
