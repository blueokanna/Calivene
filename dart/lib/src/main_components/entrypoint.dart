import 'package:calivene/src/generalized_calivene_rust_binding/generalized_calivene_rust_binding.dart';
import 'package:calivene/src/loader/_common.dart';
import 'package:calivene/src/loader/loader.dart';
import 'package:calivene/src/logging/calivene_logging.dart';
import 'package:calivene/src/main_components/api.dart';
import 'package:calivene/src/main_components/api_impl.dart';
import 'package:calivene/src/main_components/handler.dart';
import 'package:calivene/src/main_components/port_manager.dart';
import 'package:calivene/src/main_components/wire.dart';
import 'package:calivene/src/misc/version.dart';
import 'package:calivene/src/platform_types/platform_types.dart';
import 'package:meta/meta.dart';

/// This is the main entrypoint.
/// For example, users call `init` on it, and auto-generated code call `api` on it.
///
/// This class is like "service locator" (e.g. the get_it package) for all services related to calivene.
///
/// This should be a singleton per calivene usage (enforced via generated subclass code).
abstract class BaseEntrypoint<
  A extends BaseApi,
  AI extends BaseApiImpl,
  W extends BaseWire
> {
  /// Prefix used by this package's generated native exports.
  String get nativeSymbolPrefix => '';

  /// Whether the system has been initialized.
  bool get initialized => __state != null;

  /// {@macro calivene.only_for_generated_code}
  @internal
  A get api => _state.api;

  _EntrypointState<A> get _state =>
      __state ??
      (throw StateError(
        'calivene has not been initialized. '
        'Did you forget to call `await RustLib.init();`? '
        '(If you have configured a different lib name, change `RustLib` to your name.)',
      ));
  _EntrypointState<A>? __state;

  /// {@macro calivene.only_for_generated_code}
  @protected
  Future<void> initImpl({
    A? api,
    BaseHandler? handler,
    ExternalLibrary? externalLibrary,
    bool forceSameCodegenVersion = true,
  }) async {
    if (__state != null) {
      throw StateError('Should not initialize calivene twice');
    }

    _sanityCheckCodegenVersion(forceSameCodegenVersion);

    externalLibrary ??= await _loadDefaultExternalLibrary();
    handler ??= BaseHandler();
    final generalizedCaliveneRustBinding = GeneralizedCaliveneRustBinding(
      externalLibrary,
      nativeSymbolPrefix: nativeSymbolPrefix,
    );
    _sanityCheckContentHash(generalizedCaliveneRustBinding);
    final portManager = PortManager(generalizedCaliveneRustBinding, handler);
    api ??= _createDefaultApi(
      handler,
      generalizedCaliveneRustBinding,
      portManager,
      externalLibrary,
    );

    __state = _EntrypointState(
      generalizedCaliveneRustBinding: generalizedCaliveneRustBinding,
      portManager: portManager,
      api: api,
    );

    await executeRustInitializers();
  }

  /// {@macro calivene.only_for_generated_code}
  @protected
  void initMockImpl({required A api}) {
    if (__state != null) {
      throw StateError('Should not initialize calivene twice');
    }

    __state = _FakeEntrypointState(api: api);
  }

  /// {@macro calivene.only_for_generated_code}
  @protected
  void disposeImpl() {
    kCaliveneDartLogging.dispose();
    final state = __state;
    __state = null;
    state?.dispose();
  }

  /// {@macro calivene.internal}
  @internal
  @visibleForTesting
  void resetState() {
    // ignore: avoid_print
    print(
      'WARN: resetState() (should only be used in internal tests, never be used by normal users)',
    );
    __state = null;
  }

  /// {@macro calivene.internal}
  @internal
  @visibleForTesting
  static void initializeRustBinding(
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  ) {
    // Count this isolate before storing the post function, or the last
    // isolate's shutdown could replace it with a no-op in between.
    _initializeShutdownWatcher(generalizedCaliveneRustBinding);
    _setUpRustToDartCommunication(generalizedCaliveneRustBinding);
    _initializeApiDlData(generalizedCaliveneRustBinding);
  }

  void _sanityCheckCodegenVersion(bool forceSameCodegenVersion) {
    if (codegenVersion == kCaliveneRuntimeVersion) {
      return;
    }
    final stem = defaultExternalLibraryLoaderConfig.stem;
    if (forceSameCodegenVersion) {
      throw StateError(
        "$stem's codegen version ($codegenVersion) should be "
        "the same as runtime version ($kCaliveneRuntimeVersion). "
        "See https://github.com/blueokanna/Calivene/blob/main/website/docs/guides/miscellaneous/upgrade/regular.md for details.",
      );
    } else {
      assert(() {
        // ignore: avoid_print
        print(
          "Bypassing mismatched $stem's codegen version: "
          "$codegenVersion vs $kCaliveneRuntimeVersion",
        );
        return true;
      }());
    }
  }

  void _sanityCheckContentHash(
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
  ) {
    final rustSideRustContentHash = generalizedCaliveneRustBinding
        .getRustContentHash();
    if (rustContentHash != rustSideRustContentHash) {
      throw StateError(
        "Content hash on Dart side ($rustContentHash) is different from Rust side ($rustSideRustContentHash), indicating out-of-sync code. "
        "This may happen when, for example, the Dart code is hot-restarted/hot-reloaded without recompiling Rust code. "
        "(Note: This is just a sanity check. Even if content hash does not change, the code may still change and needs to be recompiled)",
      );
    }
  }

  /// {@macro calivene.only_for_generated_code}
  @protected
  ApiImplConstructor<AI, W> get apiImplConstructor;

  /// {@macro calivene.only_for_generated_code}
  @protected
  WireConstructor<W> get wireConstructor;

  /// {@macro calivene.only_for_generated_code}
  @protected
  ExternalLibraryLoaderConfig get defaultExternalLibraryLoaderConfig;

  /// {@macro calivene.only_for_generated_code}
  @protected
  String get codegenVersion;

  /// {@macro calivene.only_for_generated_code}
  @protected
  int get rustContentHash;

  /// {@macro calivene.only_for_generated_code}
  @protected
  Future<void> executeRustInitializers();

  Future<ExternalLibrary> _loadDefaultExternalLibrary() async =>
      await loadExternalLibrary(defaultExternalLibraryLoaderConfig);

  A _createDefaultApi(
    BaseHandler handler,
    GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
    PortManager portManager,
    ExternalLibrary externalLibrary,
  ) {
    return apiImplConstructor(
          handler: handler,
          generalizedCaliveneRustBinding: generalizedCaliveneRustBinding,
          portManager: portManager,
          wire: wireConstructor(externalLibrary),
        )
        as A;
  }
}

class _EntrypointState<A extends BaseApi> {
  final GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding;
  final PortManager portManager;
  final A api;

  _EntrypointState({
    required this.generalizedCaliveneRustBinding,
    required this.portManager,
    required this.api,
  }) {
    BaseEntrypoint.initializeRustBinding(generalizedCaliveneRustBinding);
  }

  void dispose() {
    portManager.dispose();
  }
}

class _FakeEntrypointState<A extends BaseApi> implements _EntrypointState<A> {
  @override
  final A api;

  _FakeEntrypointState({required this.api});

  @override
  void dispose() {}

  @override
  dynamic noSuchMethod(Invocation invocation) {
    throw UnimplementedError('');
  }
}

void _setUpRustToDartCommunication(
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) {
  generalizedCaliveneRustBinding.storeDartPostCObject();
}

void _initializeApiDlData(
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) {
  generalizedCaliveneRustBinding.initCaliveneDartApiDl();
}

void _initializeShutdownWatcher(
  GeneralizedCaliveneRustBinding generalizedCaliveneRustBinding,
) {
  generalizedCaliveneRustBinding.initShutdownWatcher();
}
