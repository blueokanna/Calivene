import 'package:calivene/src/dart_opaque/_common.dart';
import 'package:calivene/src/generalized_frb_rust_binding/generalized_frb_rust_binding.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
PlatformPointer encodeDartOpaque(
  Object raw,
  NativePortType dartHandlerPort,
  GeneralizedFrbRustBinding generalizedFrbRustBinding,
) => encodeDartOpaqueCommon(raw, dartHandlerPort, generalizedFrbRustBinding);

/// {@macro calivene.only_for_generated_code}
Object decodeDartOpaque(
  dynamic raw,
  GeneralizedFrbRustBinding generalizedFrbRustBinding,
) => decodeDartOpaqueCommon(raw, generalizedFrbRustBinding);
