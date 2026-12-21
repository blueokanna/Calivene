@TestOn('browser')
library;

import 'dart:js_interop';
import 'dart:js_interop_unsafe';

import 'package:calivene/calivene.dart';
import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/loader/_common.dart';
import 'package:calivene/src/wasm_module/_web.dart';
import 'package:test/test.dart';
import 'package:web/web.dart' as web;

void main() {
  test('initializes lexical glue once through the public web loader', () async {
    final root = _scriptRoot('''
      let wasm_bindgen = Object.assign(async (options) => {
        wasm_bindgen.calls++;
        wasm_bindgen.wasmPath = options.module_or_path;
      }, {calls: 0, calivene_get_rust_content_hash: () => 42});
    ''');
    final config = ExternalLibraryLoaderConfig(
      stem: root,
      ioDirectory: null,
      webPrefix: '',
    );

    final libraries = await Future.wait([
      Future.value(loadExternalLibrary(config)),
      Future.value(loadExternalLibrary(config)),
    ]);
    await loadExternalLibrary(config);

    for (final library in libraries) {
      expect(GeneralizedCaliveneRustBinding(library).getRustContentHash(), 42);
    }
    final glue = web.window.getProperty<JSObject>('wasm_bindgen'.toJS);
    expect(glue.getProperty<JSNumber>('calls'.toJS).toDartInt, 1);
    expect(
      glue.getProperty<JSString>('wasmPath'.toJS).toDart,
      '${root}_bg.wasm',
    );
    _expectScriptRemoved(root);

    await expectLater(
      initializeWasmModule(root: 'different-root'),
      throwsStateError,
    );
  });

  test('rejects a failed script and allows a new root for that name', () async {
    const missingRoot = 'data:text/javascript';
    const name = 'calivene.test-loader';
    final failure = throwsA(
      isA<StateError>().having(
        (error) => error.message,
        'message',
        contains('$missingRoot.js'),
      ),
    );

    await Future.wait([
      expectLater(
        initializeWasmModule(root: missingRoot, wasmBindgenName: name),
        failure,
      ),
      expectLater(
        initializeWasmModule(root: missingRoot, wasmBindgenName: name),
        failure,
      ),
    ]);
    _expectScriptRemoved(missingRoot);

    final root = _scriptRoot('''
      globalThis['$name'] = async (options) => {
        globalThis['$name'].wasmPath = options.module_or_path;
      };
    ''');
    await initializeWasmModule(root: root, wasmBindgenName: name);

    final glue = web.window.getProperty<JSObject>(name.toJS);
    expect(
      glue.getProperty<JSString>('wasmPath'.toJS).toDart,
      '${root}_bg.wasm',
    );
    _expectScriptRemoved(root);
  }, timeout: Timeout(Duration(seconds: 10)));

  test('reports when loaded glue has no configured initializer', () async {
    const name = 'caliveneMissingInitializer';
    final root = _scriptRoot('// No initializer is declared.');
    await expectLater(
      initializeWasmModule(root: root, wasmBindgenName: name),
      throwsA(
        isA<StateError>().having(
          (error) => error.message,
          'message',
          contains(name),
        ),
      ),
    );
    _expectScriptRemoved(root);
  });

  test(
    'retries rejected initialization without reloading lexical glue',
    () async {
      const name = 'calivene_模块';
      void stale() =>
          fail('The lexical initializer should shadow this global.');
      web.window.setProperty(name.toJS, stale.toJS);
      final root = _scriptRoot('''
      let $name = Object.assign(async () => {
        if (++$name.calls === 1) throw new Error('initialization failed');
      }, {calls: 0});
    ''');

      await expectLater(
        initializeWasmModule(root: root, wasmBindgenName: name),
        throwsA(anything),
      );
      _expectScriptRemoved(root);
      await initializeWasmModule(root: root, wasmBindgenName: name);

      final glue = web.window.getProperty<JSObject>(name.toJS);
      expect(glue.getProperty<JSNumber>('calls'.toJS).toDartInt, 2);
    },
  );
}

String _scriptRoot(String source) =>
    'data:text/javascript;charset=utf-8,${Uri.encodeComponent('$source\n//')}';

void _expectScriptRemoved(String root) {
  expect(web.document.querySelector('script[src="$root.js"]'), isNull);
}
