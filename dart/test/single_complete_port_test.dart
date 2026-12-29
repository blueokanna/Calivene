@TestOn('vm')
library;

import 'dart:async';

import 'package:calivene/src/utils/single_complete_port.dart';
import 'package:test/test.dart';

void main() {
  test(
    'the callback decodes nullable messages once in the caller zone',
    () async {
      final key = Object();
      var calls = 0;
      final result = await runZoned(() {
        final completer = Completer<int>.sync();
        final port = singleCompletePort<int, int?>(
          completer,
          decode: (message) {
            calls++;
            return message ?? Zone.current[key] as int;
          },
        );
        port.sendPort.send(null);
        port.sendPort.send(7);
        expect(completer.isCompleted, isFalse);
        return completer.future;
      }, zoneValues: {key: 42});
      expect(result, 42);
      expect(calls, 1);
    },
  );

  test('decoder failures retain the original error and stack trace', () async {
    final error = StateError('invalid frame');
    final stack = StackTrace.current;
    final completer = Completer<int>.sync();
    final port = singleCompletePort<int, int>(
      completer,
      decode: (_) => Error.throwWithStackTrace(error, stack),
    );
    port.sendPort.send(7);
    try {
      await completer.future;
      fail('expected a decoder failure');
    } catch (caught, trace) {
      expect(caught, same(error));
      expect(trace.toString(), stack.toString());
    }
  });

  test('singleCompletePort completes with its first message only', () async {
    final completer = Completer<int>();
    final port = singleCompletePort<int, Object?>(completer);

    port.sendPort.send(42);
    port.sendPort.send(7);

    expect(await completer.future, 42);
  });

  test(
    'singleCompletePort completes with a cast error for an invalid message',
    () async {
      final completer = Completer<int>();
      final port = singleCompletePort<int, Object?>(completer);

      port.sendPort.send('not an int');

      await expectLater(completer.future, throwsA(isA<TypeError>()));
    },
  );

  test('singleCompletePort can close before receiving a message', () async {
    final completer = Completer<int>();
    final port = singleCompletePort<int, Object?>(completer);

    port.close();
    port.sendPort.send(42);
    await Future<void>.delayed(Duration.zero);

    expect(completer.isCompleted, isFalse);
  });
}
