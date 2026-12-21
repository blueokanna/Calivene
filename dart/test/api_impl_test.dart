import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/main_components/api_impl.dart';
import 'package:calivene/src/main_components/handler.dart';
import 'package:calivene/src/main_components/port_manager.dart';
import 'package:calivene/src/main_components/wire.dart';
import 'package:mocktail/mocktail.dart';
import 'package:test/test.dart';

class _MockBinding extends Mock implements GeneralizedCaliveneRustBinding {}

class _TestWire extends BaseWire {}

class _TestApiImpl extends BaseApiImpl<_TestWire> {
  _TestApiImpl({
    required super.handler,
    required super.wire,
    required super.generalizedCaliveneRustBinding,
    required super.portManager,
  });

  BaseHandler get exposedHandler => handler;
  _TestWire get exposedWire => wire;
}

void main() {
  test('BaseApiImpl retains every generated dependency by identity', () {
    final binding = _MockBinding();
    final handler = BaseHandler();
    final portManager = PortManager(binding, handler);
    final wire = _TestWire();
    final apiImpl = _TestApiImpl(
      handler: handler,
      wire: wire,
      generalizedCaliveneRustBinding: binding,
      portManager: portManager,
    );

    try {
      expect(apiImpl.exposedHandler, same(handler));
      expect(apiImpl.exposedWire, same(wire));
      expect(apiImpl.generalizedCaliveneRustBinding, same(binding));
      expect(apiImpl.portManager, same(portManager));
    } finally {
      portManager.dispose();
    }
  });
}
