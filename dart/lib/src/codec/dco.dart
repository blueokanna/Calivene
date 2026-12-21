import 'package:calivene/src/codec/base.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/manual_impl/manual_impl.dart';
import 'package:calivene/src/platform_types/platform_types.dart';

/// {@macro calivene.only_for_generated_code}
class DcoCodec<S, E extends Object>
    extends BaseCodec<S, E, WireSyncRust2DartDco>
    with MessageDecoder<S, E, List<dynamic>> {
  /// {@macro calivene.only_for_generated_code}
  final S Function(dynamic) decodeSuccessData;

  /// {@macro calivene.only_for_generated_code}
  final E Function(dynamic)? decodeErrorData;

  /// {@macro calivene.only_for_generated_code}
  const DcoCodec({
    required this.decodeSuccessData,
    required this.decodeErrorData,
  });

  /// {@macro calivene.only_for_generated_code}
  @override
  S decodeObject(dynamic raw) {
    final rawList = dcoDecodeList(raw);
    if (rawList.isEmpty) {
      throw const FormatException('Missing DCO action');
    }
    return decodeMessage(dcoDecodePrimitiveInt(rawList[0]), rawList);
  }

  @override
  S decodeWireSyncType(WireSyncRust2DartDco raw) =>
      decodeObject(wireSyncRust2DartDcoIntoDart(raw));

  @override
  void freeWireSyncRust2Dart(
    WireSyncRust2DartDco raw,
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  ) => generalizedCaliveneRustBinding.freeWireSyncRust2DartDco(raw);

  static dynamic _payload(List<dynamic> rawList) {
    if (rawList.length != 2) {
      throw const FormatException('Invalid DCO payload length');
    }
    return rawList[1];
  }

  @override
  S decodeSuccess(List<dynamic> rawList) =>
      decodeSuccessData(_payload(rawList));

  @override
  E decodeError(List<dynamic> rawList) {
    final payload = _payload(rawList);
    final decode = decodeErrorData;
    if (decode == null) {
      throw Exception(
        'transformRust2DartMessage received error message, but no decodeErrorData to parse it. '
        'Raw data: $rawList',
      );
    }
    return decode(payload);
  }

  @override
  Object decodePanic(List<dynamic> rawList) =>
      dcoDecodePanicError(_payload(rawList));
}
