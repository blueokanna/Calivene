import 'package:calivene/src/dart_opaque/_common.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
PlatformPointer encodeDartOpaque(
  Object raw,
  NativePortType dartHandlerPort,
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) => encodeDartOpaqueCommon(
  raw,
  dartHandlerPort,
  generalizedCaliveneRustBinding,
);

/// {@macro calivene.only_for_generated_code}
Object decodeDartOpaque(
  dynamic raw,
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) => decodeDartOpaqueCommon(raw, generalizedCaliveneRustBinding);
