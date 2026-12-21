import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/main_components/api.dart';
import 'package:calivene/src/main_components/handler.dart';
import 'package:calivene/src/main_components/port_manager.dart';
import 'package:calivene/src/main_components/wire.dart';
import 'package:meta/meta.dart';

/// {@macro calivene.only_for_generated_code}
abstract class BaseApiImpl<W extends BaseWire> implements BaseApi {
  /// {@macro calivene.only_for_generated_code}
  @protected
  final BaseHandler handler;

  /// {@macro calivene.only_for_generated_code}
  @protected
  final W wire;

  /// {@macro calivene.only_for_generated_code}
  final GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding;

  /// {@macro calivene.only_for_generated_code}
  final PortManager portManager;

  /// {@macro calivene.only_for_generated_code}
  BaseApiImpl({
    required this.handler,
    required this.wire,
    required this.generalizedCaliveneRustBinding,
    required this.portManager,
  });
}

/// {@macro calivene.only_for_generated_code}
typedef ApiImplConstructor<A extends BaseApiImpl, W extends BaseWire> =
    A Function({
      required BaseHandler handler,
      required W wire,
      required GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
      required PortManager portManager,
    });
