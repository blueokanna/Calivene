import 'package:meta/meta.dart';

/// {@macro calivene.internal}
@internal
class ExecuteStreamPortGenerator {
  static final _streamSinkNameIndex = <String, int>{};

  /// {@macro calivene.internal}
  static String create(String funcName) {
    final nextIndex = _streamSinkNameIndex.update(
      funcName,
      (value) => value + 1,
      ifAbsent: () => 0,
    );
    return '__calivene_streamsink_${funcName}_$nextIndex';
  }
}

/// {@macro calivene.internal}
@internal
class BaseLazyPortIdGenerator {
  static int _nextPort = 0;

  /// {@macro calivene.internal}
  static String create() => '__calivene_lazy_port_${_nextPort++}';
}
