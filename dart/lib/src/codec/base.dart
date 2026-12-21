import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:meta/meta.dart';

/// {@macro calivene.only_for_generated_code}
abstract class BaseCodec<S, E extends Object, WireSyncType> {
  /// {@macro calivene.only_for_generated_code}
  const BaseCodec();

  /// {@macro calivene.only_for_generated_code}
  S decodeObject(dynamic raw);

  /// {@macro calivene.only_for_generated_code}
  S decodeWireSyncType(WireSyncType raw);

  /// {@macro calivene.only_for_generated_code}
  void freeWireSyncRust2Dart(
    WireSyncType raw,
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  );
}

/// {@macro calivene.only_for_generated_code}
class CloseStreamException implements Exception {}

/// {@macro calivene.internal}
mixin MessageDecoder<S, E extends Object, Payload> {
  /// {@macro calivene.internal}
  @protected
  S decodeMessage(int action, Payload payload) {
    switch (action) {
      case _Rust2DartAction.success:
        return decodeSuccess(payload);

      case _Rust2DartAction.error:
        throw decodeError(payload);

      case _Rust2DartAction.panic:
        throw decodePanic(payload);

      case _Rust2DartAction.closeStream:
        throw CloseStreamException();

      // coverage:ignore-start
      default:
        throw Exception('Unsupported message (action=$action)');
      // coverage:ignore-end
    }
  }

  /// {@macro calivene.internal}
  @protected
  S decodeSuccess(Payload payload);

  /// {@macro calivene.internal}
  @protected
  E decodeError(Payload payload);

  /// {@macro calivene.internal}
  @protected
  Object decodePanic(Payload payload);
}

/// NOTE: Please keep in sync with the Rust side
class _Rust2DartAction {
  // Do not use enum, but use raw integers, to avoid extra overhead
  static const success = 0;
  static const error = 1;
  static const closeStream = 2;
  static const panic = 3;
}
