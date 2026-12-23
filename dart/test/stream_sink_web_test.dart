@TestOn('browser')
library;

import 'dart:js_interop';

import 'package:calivene/src/codec/dco.dart';
import 'package:calivene/src/stream/stream_sink.dart';
import 'package:calivene/src/stream/web_stream_order.dart';
import 'package:test/test.dart';
import 'package:web/web.dart' as web;

void main() {
  const codec = DcoCodec<int, Exception>(
    decodeSuccessData: _decodeInt,
    decodeErrorData: null,
  );

  ({Stream<int> stream, web.BroadcastChannel sender}) openStream() {
    final sink = RustStreamSink<int>();
    final port = sink.setupAndSerialize(codec: codec);
    expect(port, startsWith('$webStreamProtocol:'));
    final sender = web.BroadcastChannel(port);
    addTearDown(() => sender.close());
    return (stream: sink.stream, sender: sender);
  }

  test('close waits for earlier events on the Web stream port', () async {
    final (stream: stream, sender: sender) = openStream();
    final result = stream.toList();

    // Use different producer IDs as independent sinks may share a port.
    // The first producer's close arrives before its value and skipped frame.
    sender.postMessage(
      [
        webStreamProtocol,
        0,
        2,
        [2],
      ].jsify(),
    );
    sender.postMessage(
      [
        webStreamProtocol,
        1,
        0,
        [0, 7],
      ].jsify(),
    );
    sender.postMessage([webStreamProtocol, 0, 1].jsify());
    sender.postMessage(
      [
        webStreamProtocol,
        0,
        0,
        [0, 42],
      ].jsify(),
    );

    expect(await result.timeout(const Duration(seconds: 5)), [7, 42]);
  });

  test('the Web stream port accepts unframed codec messages', () async {
    final (stream: stream, sender: sender) = openStream();
    final result = stream.toList();

    sender.postMessage([0, 42].jsify());
    sender.postMessage([2].jsify());

    expect(await result.timeout(const Duration(seconds: 5)), [42]);
  });
}

int _decodeInt(dynamic value) => (value as num).toInt();
