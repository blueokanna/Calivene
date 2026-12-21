import 'dart:isolate';
import 'package:calivene/src/platform_types/platform_types.dart';

export 'dart:ffi' show NativePort;
export 'dart:isolate';

/// {@macro calivene.internal}
ReceivePort broadcastPort(String channelName) => ReceivePort(channelName);

/// {@macro calivene.internal}
String serializeNativePort(NativePortType port) => port.toString();
