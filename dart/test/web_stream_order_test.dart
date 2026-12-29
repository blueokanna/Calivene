import 'dart:typed_data';

import 'package:calivene/src/stream/web_stream_order.dart';
import 'package:test/test.dart';

void main() {
  List<Object?> frame(int id, int sequence, Object? payload) => [
    webStreamProtocol,
    id,
    sequence,
    payload,
  ];

  test('nested DCO buffers, cycles and stale frames have bounded cost', () {
    final order = WebStreamOrder(maxPendingBytes: 4);
    final cycle = <Object?>[];
    cycle.add(cycle);
    final nested = [
      0,
      {
        'bytes': [Uint8List(2), Uint8List(3).buffer],
      },
    ];
    expect(
      () => order.accept(frame(1, 1, nested)).toList(),
      throwsFormatException,
    );
    expect(
      () => order.accept(frame(1, 1, cycle)).toList(),
      throwsFormatException,
    );
    expect(order.accept(frame(1, 0xffffffff, cycle)), isEmpty);
    expect(order.accept(frame(1, 0, 42)), [42]);
  });

  test('clearing during delivery discards any pending frames', () {
    final order = WebStreamOrder(maxPendingFrames: 1);
    expect(order.accept(frame(1, 1, 9)), isEmpty);
    final iterator = order.accept(frame(1, 0, 7)).iterator;
    expect(iterator.moveNext(), isTrue);
    order.clear();
    expect(iterator.moveNext(), isFalse);
    expect(order.accept(frame(2, 1, 8)), isEmpty);
    expect(() => order.accept(frame(2, 2, 9)).toList(), throwsFormatException);
  });

  test('queued values and UTF-16 bytes share port-wide limits', () {
    final order = WebStreamOrder(maxPendingBytes: 4, maxPendingValues: 3);
    expect(order.accept(frame(1, 1, ['ab', 1])), isEmpty);
    expect(() => order.accept(frame(2, 1, 0)).toList(), throwsFormatException);
    expect(order.accept([webStreamProtocol, 1, 0]), [
      ['ab', 1],
    ]);
    expect(order.accept(frame(2, 1, '🌱')), isEmpty);
    expect(
      () => order.accept(frame(1, 3, 'a')).toList(),
      throwsFormatException,
    );
    expect(order.accept(frame(2, 0, 'immediate')), ['immediate', '🌱']);
    expect(order.accept(frame(1, 3, Uint8List(4))), isEmpty);
    order.clear();
    expect(order.accept(frame(2, 1, [1, 2])), isEmpty);
  });

  test('a full reorder window admits the missing frame and recovers space', () {
    final order = WebStreamOrder(maxPendingFrames: 1);
    expect(order.accept(frame(1, 1, 42)), isEmpty);
    expect(order.accept(frame(1, 1, 99)), isEmpty);
    expect(() => order.accept(frame(2, 1, 7)).toList(), throwsFormatException);
    expect(order.accept(frame(1, 0, 17)), [17, 42]);
    expect(order.accept(frame(1, 1, 42)), isEmpty);
    expect(order.accept(frame(2, 1, 7)), isEmpty);
    expect(order.accept([webStreamProtocol, 2, 0]), [7]);
  });

  test('byte budget includes backing stores across producers and skips', () {
    final order = WebStreamOrder(maxPendingBytes: 8);
    final view = Uint8List.sublistView(Uint8List(8), 1, 3);
    expect(order.accept(frame(1, 1, view)), isEmpty);
    expect(
      () => order.accept(frame(2, 1, [0, Uint8List(1)])).toList(),
      throwsFormatException,
    );
    expect(order.accept([webStreamProtocol, 1, 0]), [view]);
    expect(order.accept(frame(2, 1, [0, view])), isEmpty);
    order.clear();
    expect(order.accept(frame(1, 1, view)), isEmpty);
    expect(order.accept(frame(1, 0, 7)), [7, view]);
  });

  test(
    'legacy traffic, invalid indices, and producer limits are independent',
    () {
      final order = WebStreamOrder(maxProducers: 1);
      for (final invalid in [-1, 0x100000000, 0.5, double.nan, '0', null]) {
        expect(
          () => order.accept([webStreamProtocol, 0, invalid]).toList(),
          throwsFormatException,
        );
      }
      expect(order.accept(frame(1, 0, 42)), [42]);
      expect(
        () => order.accept(frame(2, 0, 1)).toList(),
        throwsFormatException,
      );
      expect(order.accept('legacy'), ['legacy']);
      order.clear();
      expect(order.accept(frame(2, 0, 1)), [1]);
    },
  );
}
