import 'package:calivene/src/codec/sse.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
WireSyncRust2DartSse? pdeCallFfi(
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  SseSerializer serializer, {
  required int funcId,
  NativePortType? port,
}) {
  final raw = serializer.intoRaw();

  if (port != null) {
    generalizedCaliveneRustBinding.pdeFfiDispatcherPrimary(
      funcId: funcId,
      port: port,
      ptr: raw.ptr,
      rustVecLen: raw.rustVecLen,
      dataLen: raw.dataLen,
    );
    return null;
  } else {
    return generalizedCaliveneRustBinding.pdeFfiDispatcherSync(
      funcId: funcId,
      ptr: raw.ptr,
      rustVecLen: raw.rustVecLen,
      dataLen: raw.dataLen,
    );
  }
}
