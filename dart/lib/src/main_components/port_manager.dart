import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/main_components/handler.dart';
import 'package:calivene/src/manual_impl/manual_impl.dart';
import 'package:calivene/src/platform_types/platform_types.dart';
import 'package:calivene/src/utils/base_lazy_port_manager.dart';

// Why `PortManager` and `DartHandlerPortManager` are two different classes?
// Because in case we have multiple ports in the future.
/// {@macro calivene.internal}
class PortManager {
  final DartHandlerPortManager _dartHandlerPortManager;

  /// {@macro calivene.internal}
  NativePortType get dartHandlerPort => _dartHandlerPortManager.port;

  /// {@macro calivene.internal}
  PortManager(
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
    BaseHandler handler,
  ) : _dartHandlerPortManager = DartHandlerPortManager(
        generalizedCaliveneRustBinding,
        handler,
      );

  /// {@macro calivene.internal}
  void dispose() {
    _dartHandlerPortManager.dispose();
  }
}

/// {@macro calivene.internal}
class DartHandlerPortManager extends BaseLazyPortManager {
  final GeneralizedCaliveneRustBinding _generalizedCaliveneRustBinding;
  final BaseHandler _handler;

  /// {@macro calivene.internal}
  DartHandlerPortManager(this._generalizedCaliveneRustBinding, this._handler);

  @override
  void onData(covariant List<dynamic> message) {
    switch (dcoDecodePrimitiveInt(message[0])) {
      case _DartHandlerPortAction.dartOpaqueDrop:
        assert(message.length == 2);
        _generalizedCaliveneRustBinding.dartOpaqueDropThreadBoxPersistentHandle(
          dcoDecodePrimitiveInt(message[1]),
        );
      case _DartHandlerPortAction.dartFnInvoke:
        _handler.dartFnInvoke(
          message.sublist(1),
          _generalizedCaliveneRustBinding,
        );
      // coverage:ignore-start
      default:
        throw UnimplementedError('Unsupported message: $message');
      // coverage:ignore-end
    }
  }
}

/// NOTE: Please keep in sync with the Rust side
class _DartHandlerPortAction {
  // Do not use enum, but use raw integers, to avoid extra overhead
  static const dartOpaqueDrop = 0;
  static const dartFnInvoke = 1;
}
