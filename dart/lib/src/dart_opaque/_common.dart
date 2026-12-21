import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
Object decodeDartOpaqueCommon(
  dynamic raw,
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) {
  if (raw is BigInt) {
    raw = raw.toInt();
  } else if (raw is double && raw.isFinite && raw == raw.truncateToDouble()) {
    raw = raw.toInt();
  }
  return generalizedCaliveneRustBinding.dartOpaqueRust2DartDecode(raw);
}

/// {@macro calivene.internal}
PlatformPointer encodeDartOpaqueCommon(
  Object raw,
  NativePortType dartHandlerPort,
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) {
  return generalizedCaliveneRustBinding.dartOpaqueDart2RustEncode(
    raw,
    dartHandlerPort,
  );
}
