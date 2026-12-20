import 'package:flutter_rust_bridge/src/codec/base.dart';
import 'package:flutter_rust_bridge/src/generalized_frb_rust_binding/generalized_frb_rust_binding.dart';
import 'package:flutter_rust_bridge/src/manual_impl/manual_impl.dart';
import 'package:flutter_rust_bridge/src/platform_types/platform_types.dart';

/// {@macro flutter_rust_bridge.only_for_generated_code}
class DcoCodec<S, E extends Object>
    extends BaseCodec<S, E, WireSyncRust2DartDco> {
  /// {@macro flutter_rust_bridge.only_for_generated_code}
  final S Function(dynamic) decodeSuccessData;

  /// {@macro flutter_rust_bridge.only_for_generated_code}
  final E Function(dynamic)? decodeErrorData;

  /// {@macro flutter_rust_bridge.only_for_generated_code}
  const DcoCodec({
    required this.decodeSuccessData,
    required this.decodeErrorData,
  });

  /// {@macro flutter_rust_bridge.only_for_generated_code}
  @override
  S decodeObject(dynamic raw) {
    final rawList = dcoDecodeList(raw);
    if (rawList.isEmpty) {
      throw const FormatException('Missing DCO action');
    }
    return _DcoSimpleDecoder(
      this,
      rawList,
    ).decode(dcoDecodePrimitiveInt(rawList[0]));
  }

  @override
  S decodeWireSyncType(WireSyncRust2DartDco raw) =>
      decodeObject(wireSyncRust2DartDcoIntoDart(raw));

  @override
  void freeWireSyncRust2Dart(
    WireSyncRust2DartDco raw,
    GeneralizedFrbRustBinding generalizedFrbRustBinding,
  ) => generalizedFrbRustBinding.freeWireSyncRust2DartDco(raw);
}

class _DcoSimpleDecoder<S, E extends Object> extends SimpleDecoder<S, E> {
  final DcoCodec<S, E> codec;
  final List<dynamic> rawList;

  _DcoSimpleDecoder(this.codec, this.rawList);

  dynamic get _payload {
    if (rawList.length != 2) {
      throw const FormatException('Invalid DCO payload length');
    }
    return rawList[1];
  }

  @override
  S decodeSuccess() => codec.decodeSuccessData(_payload);

  @override
  E decodeError() {
    final payload = _payload;
    final decodeErrorData = codec.decodeErrorData;
    if (decodeErrorData == null) {
      throw Exception(
        'transformRust2DartMessage received error message, but no decodeErrorData to parse it. '
        'Raw data: $rawList',
      );
    }
    return decodeErrorData(payload);
  }

  @override
  Object decodePanic() => dcoDecodePanicError(_payload);
}
