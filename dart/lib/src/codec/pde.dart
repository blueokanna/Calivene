import 'package:calivene/src/codec/sse.dart';
import 'package:calivene/src/generalized_frb_rust_binding/generalized_frb_rust_binding.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
WireSyncRust2DartSse? pdeCallFfi(
  GeneralizedFrbRustBinding generalizedFrbRustBinding,
  SseSerializer serializer, {
  required int funcId,
  NativePortType? port,
}) {
  final raw = serializer.intoRaw();

  if (port != null) {
    generalizedFrbRustBinding.pdeFfiDispatcherPrimary(
      funcId: funcId,
      port: port,
      ptr: raw.ptr,
      rustVecLen: raw.rustVecLen,
      dataLen: raw.dataLen,
    );
    return null;
  } else {
    return generalizedFrbRustBinding.pdeFfiDispatcherSync(
      funcId: funcId,
      ptr: raw.ptr,
      rustVecLen: raw.rustVecLen,
      dataLen: raw.dataLen,
    );
  }
}
