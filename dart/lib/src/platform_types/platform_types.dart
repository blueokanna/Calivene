import 'package:calivene/calivene_for_generated.dart';

export '_io.dart' if (dart.library.js_interop) '_web.dart';

/// {@macro calivene.internal}
@internal
abstract class BaseExternalLibrary {
  final String debugInfo;

  const BaseExternalLibrary({required this.debugInfo});
}
