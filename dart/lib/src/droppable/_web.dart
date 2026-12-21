import 'package:calivene/src/platform_types/_web.dart';

/// {@macro calivene.internal}
class DroppableBase {}

/// {@macro calivene.internal}
typedef CrossPlatformFinalizer = Finalizer<PlatformPointer>;

/// {@macro calivene.internal}
typedef CrossPlatformFinalizerArg = void Function(PlatformPointer);

/// {@macro calivene.internal}
extension ExtFinalizer on Finalizer<PlatformPointer> {
  /// {@macro calivene.internal}
  void attachCrossPlatform(
    Object value,
    PlatformPointer finalizationToken, {
    Object? detach,
    // ignore: unused_element
    int? externalSizeOnNative,
  }) => attach(value, finalizationToken, detach: detach);
}
