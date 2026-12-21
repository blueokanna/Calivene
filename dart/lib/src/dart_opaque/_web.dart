import 'package:calivene/src/dart_opaque/_common.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
PlatformPointer encodeDartOpaque(
  Object raw,
  NativePortType dartHandlerPort,
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) => encodeDartOpaqueCommon(
  _prepareDartOpaque(raw),
  dartHandlerPort,
  generalizedCaliveneRustBinding,
);

/// {@macro calivene.only_for_generated_code}
Object decodeDartOpaque(
  dynamic raw,
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) => _unprepareDartOpaque(
  decodeDartOpaqueCommon(raw, generalizedCaliveneRustBinding),
);

Object _prepareDartOpaque(Object raw) {
  // #2183
  if (raw is Function) {
    return AllowInteropFunctionWrapper(raw);
  }
  return raw;
}

Object _unprepareDartOpaque(Object raw) {
  if (raw is AllowInteropFunctionWrapper) {
    return raw.inner;
  }
  return raw;
}

/// {@macro calivene.internal}
class AllowInteropFunctionWrapper {
  /// {@macro calivene.internal}
  final Function inner;

  /// {@macro calivene.internal}
  const AllowInteropFunctionWrapper(this.inner);
}
