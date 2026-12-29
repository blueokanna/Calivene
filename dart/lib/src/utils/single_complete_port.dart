import 'dart:async';

import 'package:calivene/src/generalized_isolate/generalized_isolate.dart';

// Adapted from https://github.com/dart-archive/isolate/blob/master/lib/ports.dart
/// Closes the response port before decoding the first message in the caller's
/// zone. A failed cast or decoder exception completes the same future with its
/// original error and stack trace.
RawReceivePort singleCompletePort<R, P>(
  Completer<R> completer, {
  R Function(P message)? decode,
}) {
  final port = RawReceivePort();
  void receive(dynamic message) {
    port.close();
    final R value;
    try {
      value = decode == null ? message as R : decode(message as P);
    } catch (error, stack) {
      completer.completeError(error, stack);
      return;
    }
    completer.complete(value);
  }

  // RawReceivePort dispatches in the root zone on the VM.
  final zone = Zone.current;
  port.handler = identical(zone, Zone.root)
      ? receive
      : zone.bindUnaryCallback(receive);
  return port;
}
