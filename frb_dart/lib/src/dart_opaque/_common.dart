import 'package:calivene/src/generalized_frb_rust_binding/generalized_frb_rust_binding.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
Object decodeDartOpaqueCommon(
  dynamic raw,
  GeneralizedFrbRustBinding generalizedFrbRustBinding,
) {
  if (raw is BigInt) {
    raw = raw.toInt();
  } else if (raw is double && raw.isFinite && raw == raw.truncateToDouble()) {
    raw = raw.toInt();
  }
  return generalizedFrbRustBinding.dartOpaqueRust2DartDecode(raw);
}

/// {@macro calivene.internal}
PlatformPointer encodeDartOpaqueCommon(
  Object raw,
  NativePortType dartHandlerPort,
  GeneralizedFrbRustBinding generalizedFrbRustBinding,
) {
  return generalizedFrbRustBinding.dartOpaqueDart2RustEncode(
    raw,
    dartHandlerPort,
  );
}
