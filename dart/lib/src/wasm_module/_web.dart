import 'dart:async';
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

import 'package:calivene/src/platform_utils/_web.dart';
import 'package:web/web.dart' as web;

final _modules = <String, _WasmModule>{};
final _jsIdentifier = RegExp(
  r'^[$_\p{ID_Start}][$\u200c\u200d\p{ID_Continue}]*$',
  unicode: true,
);

/// {@macro calivene.internal}
Future<void> initializeWasmModule({
  required String root,
  String wasmBindgenName = 'wasm_bindgen',
}) async {
  final module = _modules.putIfAbsent(
    wasmBindgenName,
    () => _WasmModule(root, wasmBindgenName),
  );
  if (module.root != root) {
    throw StateError(
      'Wasm initializer "$wasmBindgenName" is already associated with '
      '"${module.root}" and cannot be loaded from "$root".',
    );
  }
  await module.initialize();
}

class _WasmModule {
  _WasmModule(this.root, this.name);

  final String root;
  final String name;
  JSFunction? _wasmBindgen;
  Future<void>? _initialization;

  Future<void> initialize() {
    return _initialization ??= _initialize().onError<Object>((
      error,
      stackTrace,
    ) {
      // Classic scripts with a global lexical declaration cannot be loaded twice.
      if (_wasmBindgen == null) _modules.remove(name);
      _initialization = null;
      Error.throwWithStackTrace(error, stackTrace);
    });
  }

  Future<void> _initialize() async {
    final wasmBindgen = _wasmBindgen ??= await _loadWasmBindgen(root, name);
    final options = JSObject()
      ..setProperty('module_or_path'.toJS, '${root}_bg.wasm'.toJS);
    await (wasmBindgen.callAsFunction(null, options) as JSPromise).toDart;
  }
}

Future<JSFunction> _loadWasmBindgen(String root, String name) async {
  _ensureCrossOriginIsolated();

  final key = name.toJS;
  final previous = web.window.getProperty<JSAny?>(key);
  final script = web.HTMLScriptElement()..src = '$root.js';
  final loaded = Completer<void>();
  script.onload = ((web.Event _) => loaded.complete()).toJS;
  script.onerror = ((web.Event _) {
    loaded.completeError(StateError('Failed to load Wasm script "$root.js".'));
  }).toJS;
  try {
    web.document.head!.append(script);
    await loaded.future;
  } finally {
    script.onload = null;
    script.onerror = null;
    script.remove();
  }

  final global = web.window.getProperty<JSAny?>(key);
  if (global.isA<JSFunction>() && !global.strictEquals(previous).toDart) {
    return global as JSFunction;
  }

  // wasm-bindgen's no-modules target can publish a lexical global (`let`).
  final lexical = _jsIdentifier.hasMatch(name)
      ? jsEval('return typeof $name === "function" ? $name : undefined')
      : null;
  if (lexical.isA<JSFunction>()) {
    web.window.setProperty(key, lexical);
    return lexical as JSFunction;
  }

  throw StateError(
    'Wasm script "$root.js" did not provide initializer "$name".',
  );
}

void _ensureCrossOriginIsolated() {
  switch (crossOriginIsolated) {
    case false:
      web.console.warn(
        'Warning: Buffers cannot be shared due to missing cross-origin headers. Please refer to https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/miscellaneous/02-web-cross-origin.md for details.'
            .toJS,
      );
      return;
    case true:
      return;
    case null:
      web.console.warn(
        'Warning: crossOriginIsolated is null, browser might not support buffer sharing.'
            .toJS,
      );
      return;
  }
}
