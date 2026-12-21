import 'package:calivene/src/codec/base.dart';
import 'package:calivene/src/exceptions.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/main_components/api_impl.dart';
import 'package:calivene/src/main_components/handler.dart';
import 'package:calivene/src/task.dart';
import 'package:mocktail/mocktail.dart';
import 'package:test/test.dart';

class _MockApiImpl extends Mock implements BaseApiImpl {}

class _MockBinding extends Mock implements GeneralizedCaliveneRustBinding {}

class _TrackingCodec extends BaseCodec<int, CaliveneException, int> {
  int? freedValue;
  GeneralizedCaliveneRustBinding? freedBinding;

  @override
  int decodeObject(dynamic raw) => raw as int;

  @override
  int decodeWireSyncType(int raw) => raw * 2;

  @override
  void freeWireSyncRust2Dart(
    int raw,
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  ) {
    freedValue = raw;
    freedBinding = generalizedCaliveneRustBinding;
  }
}

void main() {
  test('executeSync decodes and always frees the native return value', () {
    final binding = _MockBinding();
    final apiImpl = _MockApiImpl();
    final codec = _TrackingCodec();
    when(() => apiImpl.generalizedCaliveneRustBinding).thenReturn(binding);
    final task = SyncTask<int, CaliveneException, int>(
      callFfi: () => 21,
      codec: codec,
      constMeta: const TaskConstMeta(debugName: 'sync', argNames: []),
      argValues: const [],
      apiImpl: apiImpl,
    );

    expect(BaseHandler().executeSync(task), 42);
    expect(codec.freedValue, 21);
    expect(codec.freedBinding, same(binding));
  });

  test(
    'executeSync preserves CALIVENE exceptions without translating them',
    () {
      final expected = PanicException('rust panic');
      final task = SyncTask<int, CaliveneException, int>(
        callFfi: () => throw expected,
        codec: _TrackingCodec(),
        constMeta: const TaskConstMeta(debugName: 'sync', argNames: []),
        argValues: const [],
        apiImpl: _MockApiImpl(),
      );

      expect(() => BaseHandler().executeSync(task), throwsA(same(expected)));
    },
  );

  test('dartFnInvoke decodes a closure and forwards every argument', () {
    final binding = _MockBinding();
    Object? receivedFirst;
    Object? receivedSecond;
    when(() => binding.dartOpaqueRust2DartDecode(7)).thenReturn((a, b) {
      receivedFirst = a;
      receivedSecond = b;
    });

    BaseHandler().dartFnInvoke([7, 'first', 2], binding);

    expect(receivedFirst, 'first');
    expect(receivedSecond, 2);
  });
}
