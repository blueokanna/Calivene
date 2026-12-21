import 'package:calivene/src/codec/base.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';

// This is nothing but "unreachable", so by definition it will not be covered
// coverage:ignore-start
/// {@macro calivene.only_for_generated_code}
class CstCodec<S, E extends Object> extends BaseCodec<S, E, dynamic> {
  /// {@macro calivene.only_for_generated_code}
  const CstCodec();

  @override
  void freeWireSyncRust2Dart(
    dynamic raw,
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  ) => throw UnimplementedError('unreachable');

  @override
  S decodeObject(dynamic raw) => throw UnimplementedError('unreachable');

  @override
  S decodeWireSyncType(dynamic raw) => throw UnimplementedError('unreachable');
}

// coverage:ignore-end
