import 'package:calivene/src/manual_impl/manual_impl.dart';

/// The prefix advertised on stream ports that understand ordered frames.
const webStreamProtocol = 'calivene-stream-v1';

/// Reorders frames sent over independent BroadcastChannel instances.
final class WebStreamOrder {
  final _producers = <int, _Producer>{};

  /// Releases pending frames when the receive port closes or is cancelled.
  void clear() => _producers.clear();

  /// Yields the codec payloads that can be delivered after this message.
  Iterable<Object?> accept(Object? message) sync* {
    if (message is! List<Object?> ||
        message.isEmpty ||
        message.first != webStreamProtocol) {
      // Older Rust modules send the codec payload directly.
      yield message;
      return;
    }

    if (message.length != 3 && message.length != 4) {
      throw const FormatException('Invalid Web stream frame length');
    }
    final id = _readUint32(message[1]);
    final sequence = _readUint32(message[2]);
    final producer = _producers.putIfAbsent(id, _Producer.new);
    yield* producer.accept(sequence, message);
  }
}

int _readUint32(Object? raw) {
  final value = dcoDecodePrimitiveInt(raw);
  if (value < 0 || value > 0xffffffff) {
    throw const FormatException('Invalid Web stream frame index');
  }
  return value;
}

final class _Producer {
  final _pending = <int, List<Object?>>{};
  int _next = 0;

  Iterable<Object?> accept(int sequence, List<Object?> frame) sync* {
    if (sequence != _next) {
      // Compare in the sender's unsigned 32-bit sequence space.
      if ((sequence - _next).toUnsigned(32) < 0x80000000) {
        _pending.putIfAbsent(sequence, () => frame);
      }
      return;
    }

    List<Object?>? ready = frame;
    while (ready != null) {
      _next = (_next + 1).toUnsigned(32);
      // A header without a payload settles a rejected send.
      if (ready.length == 4) yield ready[3];
      ready = _pending.remove(_next);
    }
  }
}
