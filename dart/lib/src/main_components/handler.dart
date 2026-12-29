import 'dart:async';

import 'package:calivene/src/dart_opaque/dart_opaque.dart';
import 'package:calivene/src/exceptions.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/generalized_isolate/generalized_isolate.dart';
import 'package:calivene/src/task.dart';
import 'package:calivene/src/utils/single_complete_port.dart';

/// Generically handles a Dart-Rust call.
class BaseHandler {
  /// Execute a normal ffi call. Usually called by generated code instead of manually called.
  Future<S> executeNormal<S, E extends Object>(NormalTask<S, E> task) {
    // Port messages arrive on a later event. Complete directly from that event
    // to avoid a second future and an extra microtask for decoding.
    final completer = Completer<S>.sync();
    final responsePort = singleCompletePort<S, dynamic>(
      completer,
      decode: task.codec.decodeObject,
    );
    try {
      task.callFfi(responsePort.sendPort.nativePort);
    } catch (_) {
      responsePort.close();
      rethrow;
    }
    return completer.future;
  }

  /// Similar to [executeNormal], except that this will return synchronously
  S executeSync<S, E extends Object, WireSyncType>(
    SyncTask<S, E, WireSyncType> task,
  ) {
    final WireSyncType syncReturn;
    try {
      syncReturn = task.callFfi();
    } catch (e, s) {
      if (e is CaliveneException) rethrow;
      // When in Web, because Rust only support `abort` (and not `unwind`)
      // we will get `JSObject0:<RuntimeError: unreachable>`.
      // Here we translate the exception.
      throw PanicException('EXECUTE_SYNC_ABORT $e $s');
    }
    try {
      return task.codec.decodeWireSyncType(syncReturn);
    } finally {
      task.codec.freeWireSyncRust2Dart(
        syncReturn,
        task.apiImpl.generalizedCaliveneRustBinding,
      );
    }
  }

  /// When Rust invokes a Dart function
  void dartFnInvoke(
    List<dynamic> message,
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  ) {
    final [closureDartOpaque, ...args] = message;
    final closureDartObject =
        decodeDartOpaque(closureDartOpaque, generalizedCaliveneRustBinding)
            as Function;
    Function.apply(closureDartObject, args);
  }
}
