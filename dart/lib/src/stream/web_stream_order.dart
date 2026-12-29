import 'dart:typed_data';

/// The prefix advertised on stream ports that understand ordered frames.
const webStreamProtocol = 'calivene-stream-v1';

/// Reorders frames sent over independent BroadcastChannel instances.
final class WebStreamOrder {
  /// Limits are shared by all producers on one receive port.
  WebStreamOrder({
    this.maxProducers = 1024,
    this.maxPendingFrames = 4096,
    this.maxPendingBytes = 64 * 1024 * 1024,
    this.maxPendingValues = 1 << 20,
  });

  /// Maximum distinct producer IDs on this port.
  final int maxProducers;

  /// Maximum number of out-of-order frames, including skipped sends.
  final int maxPendingFrames;

  /// Budget for typed backing stores and UTF-16 string bytes across all gaps.
  final int maxPendingBytes;

  /// Maximum total number of values in queued payloads, including containers.
  final int maxPendingValues;

  final _producers = <int, _Producer>{};
  int _pendingCount = 0;
  int _pendingBytes = 0;
  int _pendingValues = 0;

  /// Releases pending frames when the receive port closes or is cancelled.
  void clear() {
    _producers.clear();
    _pendingCount = 0;
    _pendingBytes = 0;
    _pendingValues = 0;
  }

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
    var producer = _producers[id];
    if (producer == null) {
      if (_producers.length >= maxProducers) {
        throw const FormatException('Web stream producer limit exceeded');
      }
      producer = _producers[id] = _Producer();
    }
    if (sequence != producer.next) {
      // Discard stale and duplicate frames before charging the port's budget.
      if ((sequence - producer.next).toUnsigned(32) >= 0x80000000 ||
          producer.pending?.containsKey(sequence) == true) {
        return;
      }
      if (_pendingCount >= maxPendingFrames) {
        throw const FormatException('Web stream reorder buffer limit exceeded');
      }
      final cost = message.length == 3
          ? (bytes: 0, values: 0)
          : _payloadCost(
              message[3],
              maxPendingBytes - _pendingBytes,
              maxPendingValues - _pendingValues,
            );
      (producer.pending ??= {})[sequence] = (frame: message, cost: cost);
      _pendingCount++;
      _pendingBytes += cost.bytes;
      _pendingValues += cost.values;
      return;
    }

    // In-order traffic never allocates a pending map or a frame record.
    var ready = message;
    while (true) {
      producer.next = (producer.next + 1).toUnsigned(32);
      if (ready.length == 4) {
        yield ready[3];
        if (producer.pending == null || !identical(_producers[id], producer)) {
          return;
        }
      }
      final pending = producer.pending?.remove(producer.next);
      if (pending == null) return;
      if (producer.pending!.isEmpty) producer.pending = null;
      _pendingCount--;
      _pendingBytes -= pending.cost.bytes;
      _pendingValues -= pending.cost.values;
      ready = pending.frame;
    }
  }
}

int _readUint32(Object? raw) {
  if (raw is! num ||
      !raw.isFinite ||
      raw < 0 ||
      raw > 0xffffffff ||
      raw != raw.toInt()) {
    throw const FormatException('Invalid Web stream frame index');
  }
  return raw.toInt();
}

// DCO records, lists and maps can contain typed data. Bound traversal even for
// a cyclic structured clone. In-order messages bypass this inspection.
typedef _PayloadCost = ({int bytes, int values});

_PayloadCost _payloadCost(Object? payload, int byteLimit, int valueLimit) {
  var bytes = 0;
  var values = 0;
  void visit(Object? value, int depth) {
    if (++values > valueLimit || depth > 128) {
      throw const FormatException('Web stream reorder payload is too complex');
    }
    if (value is TypedData) {
      bytes += value.buffer.lengthInBytes;
    } else if (value is ByteBuffer) {
      bytes += value.lengthInBytes;
    } else if (value is String) {
      bytes += value.length * 2;
    } else if (value is Iterable<Object?>) {
      for (final item in value) {
        visit(item, depth + 1);
      }
    } else if (value is Map<Object?, Object?>) {
      for (final entry in value.entries) {
        visit(entry.key, depth + 1);
        visit(entry.value, depth + 1);
      }
    }
    if (bytes > byteLimit) {
      throw const FormatException('Web stream reorder buffer limit exceeded');
    }
  }

  visit(payload, 0);
  return (bytes: bytes, values: values);
}

final class _Producer {
  Map<int, ({List<Object?> frame, _PayloadCost cost})>? pending;
  int next = 0;
}
