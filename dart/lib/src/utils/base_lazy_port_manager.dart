import 'package:calivene/src/generalized_isolate/generalized_isolate.dart';
import 'package:calivene/src/platform_types/platform_types.dart';
import 'package:calivene/src/utils/port_generator.dart';
import 'package:meta/meta.dart';

/// {@macro calivene.internal}
abstract class BaseLazyPortManager {
  /// {@macro calivene.only_for_generated_code}
  NativePortType get port => _port.sendPort.nativePort;
  late final _port = _initPort();

  /// {@macro calivene.only_for_generated_code}
  ReceivePort _initPort() {
    final port = broadcastPort(BaseLazyPortIdGenerator.create());
    port.listen(onData);
    return port;
  }

  /// {@macro calivene.only_for_generated_code}
  void dispose() => _port.close();

  /// {@macro calivene.internal}
  @protected
  void onData(Object? message);
}
