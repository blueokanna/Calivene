# Troubleshooting

## Update Packages

Several different issues are related to outdated libraries (e.g. upstream discussion #2953). The first suggested step is to update them. For example, to update Rust, from the root of your project:

```
cd rust && cargo update && cd ..
```

## Linker complains undefined symbols

e.g. `ld: Undefined symbols: std::__1::basic_string ...`

Please change the following line in iOS/macos podspec file:

```
'OTHER_LDFLAGS' => '-force_load ${BUILT_PRODUCTS_DIR}/librust_lib.a',
```

To something like:

```
'OTHER_LDFLAGS' => '-force_load ${BUILT_PRODUCTS_DIR}/librust_lib.a -lc++',
```

Or other libraries that you need (e.g. `-framework SystemConfiguration`, `-framework AudioToolbox`, etc).

Please refer to these issues for more
details: [cargokit#52](https://github.com/irondash/cargokit/issues/52), upstream issue #1610.

Another example, which solves the error when using `cpal`, can be found in upstream issue #1835.

## Issues with glibc (e.g. `version GLIBC_2.33 not found`)

As is discussed in this issue (upstream issue #1753)
and [this issue](https://github.com/irondash/cargokit/issues/55):

> This is a https://github.com/canonical/flutter-snap/issues/109 with Flutter Snap not being able to do LTO builds. Just
> install the Flutter regular way (without snap) and it should work.

## Issue with `store_dart_post_cobject`

If calling rust function gives the error below, please consider running **cargo build** again. This can happen when the
generated rs file is not included when building is being done.

```sh
[ERROR:flutter/lib/ui/ui_dart_state.cc(209)] Unhandled Exception: Invalid argument(s): Failed to lookup symbol 'store_dart_post_cobject': target/debug/libadder.so: undefined symbol: store_dart_post_cobject
```

## Google Play reports missing 16 KB page size support

For Native Assets, try upgrading Android Gradle Plugin (AGP) to **8.5.1+** and using **NDK r28+**, then rebuild. This resolved upstream issue #3421 without changing linker flags.

See the [Android guide](https://developer.android.com/guide/practices/page-sizes#build) for verification and prebuilt dependency requirements.

## Error running `cargo ndk`: `ld: error: unable to find library -lgcc`

Downgrade Android NDK to version 22. This is an [ongoing issue](https://github.com/bbqsrc/cargo-ndk/issues/22)
with `cargo-ndk`, a library unrelated to calivene but solely used to build the examples, when using Android
NDK version 23. (See upstream issue #149)

## ffigen cannot find libclang

Projects with `full_dep: true` need LLVM for Dart's `ffigen`. If automatic discovery fails, pass the installed LLVM directory with `--llvm-path`. For Homebrew on macOS, use its configured LLVM prefix.

```sh
calivene_codegen generate --llvm-path "$(brew --prefix llvm)"
```

Run the command from the Dart or Flutter project root. See the platform instructions for installing LLVM. [ffigen setup](https://pub.dev/packages/ffigen#installing-llvm)

## Freezed file is sometimes not generated when it should be

With automatic `build_runner` invocation enabled, code generation runs `build_runner` 1.7.0 or newer for the `.freezed.dart` outputs it needs and, when JSON serialization is needed, `.g.dart` outputs. If those files seem outdated, ensure `build_runner`, `freezed`, and the corresponding annotations are installed.

By default the invocation runs `build_runner` without output filters, so every enabled builder runs and a failure is only a warning. Filters are opt-in (`enable_build_runner_filter: true` or `--enable-build-runner-filter`) because when `build_runner` cannot reuse its asset graph it deletes the other builders' declared outputs, which a filtered build does not rebuild (`database.g.dart` from `drift`). Enable them only when no other builder writes generated files into the source tree; to recover those outputs run `dart run build_runner clean` and a full `dart run build_runner build --delete-conflicting-outputs`. Non-library output paths that build_runner 1.7 cannot express as filters still fall back to an unfiltered build.

Code generation streams child command output, including `build_runner`, when run with `--verbose`. If Polish looks stuck, re-run with `--verbose` and look at those lines first (for example `freezed on N inputs` or an analyzer exception).

Related: upstream issue #330

## `Can't create typedef from non-function type.`

Ensure min sdk version of Flutter `pubspec.yaml` is at least 2.17.0 to let `ffigen` happy.

upstream issue #334

## Imported from both `bridge_definitions.dart` and `bridge_generated.io.dart`

If you use a Rust type with `Kind` in it's name it may conflict with some generated types which can cause a duplicate
import error. The workaround is to avoid using `Kind` as a suffix for a type name in Rust. See issue #757 for more
details.

## Error on iOS TestFlight only (`store_dart_post_cobject`)

You may have an iOS app that works fine in Debug and Release modes locally but when deployed to TestFlight an error
occurs trying to locate the `store_dart_post_cobject` - this is because the nested XCode project for the native bindings
maybe be stripping symbols from the linked product.

Select the scheme (eg: `Product > Scheme > native-staticlib`) and go to _Build Settings_ then under the `Deployment`
section change `Strip Linked Product` to `No`; you may also need to change `Strip Style` to `Debugging Symbols`.

## Generated code is so long

Indeed all generated code are necessary (if you find something that can be simplified, file an issue). Moreover, other
code generation tools also generate long code - for example, when using Google protobuf, a very popular serialization
library, I see >10k lines of Java code generated for a quite simple source proto file.

## Dart SDK constraint conflicts

The `calivene` runtime requires Dart 3.10 or later in the 3.x series. CargoKit needs Dart 3.11 or later on the build host. Example and development packages may require newer SDKs for their build and test tools. Check the affected package's `environment.sdk` constraint and the Dart version bundled with your Flutter installation.

## Why doesn't `calivene_serve` work on Firefox?

This is a known issue stemming from Firefox's stricter rules regarding cross-origin requests. Use Chromium for testing,
and check out
[this guide on enabling `crossOriginIsolated`](https://web.dev/cross-origin-isolation-guide/) for your production
servers.

## "Could not resolve symbol \_\_cxa_pure_virtual", or libc++\_shared issues.

At the time of writing this, linking with `libc++_static` or not linking at all may lead to symbol resolution errors
when launching the flutter application, after loading your dynamic library. Adding a fix is quite easy, create a
build.rs script in the root of your Rust code:

### build.rs

```rust
fn main() {
    #[cfg(target_os = "android")]
    println!("cargo:rustc-link-lib=c++_shared");
}
```

Then, in each `jniLibs` architecture directory, put the corresponding `libc++_shared.so` from the Android
NDK. `libc++_shared.so` is typically located in `$ANDROID_NDK/toolchains/llvm/prebuilt/`. You will have to search for
it, as it's different for each operating system.

- arm-linux-androideabi -> armeabi-v7a
- aarch64-linux-android -> arm64-v8a
- i686-linux-android -> x86
- x86_64-linux-android -> x86_64

## Issues on Web?

Check out [Limitations on WASM](./miscellaneous/wasm-limitations) for some common problems and solutions
to adapt existing code to WASM.

## Cargokit fails with the `SEVERE: error[E0463]: can't find crate for "core"` error when building for macos target

Try to uninstall the rust toolchain and install it again from the scratch:

1. `rustup self uninstall`
2. `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. `flutter clean && flutter pub get && flutter run -d macos`

Check the related issue on GitHub (upstream issue #2348) for the context.

## Warning: unexpected `cfg` condition name: `calivene_expand`

Please refer to upstream issue #2425 for more details.

Shortly speaking, it seems calivene cannot do much, just like the same scenario in [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz/issues/372).
Instead, users may need to add the section below in `Cargo.toml`:

```
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(calivene_expand)'] }
```

## `calivene_codegen` is running forever

A debug approach is to use `RUST_LOG=debug calivene_codegen your_args` to get more logs.
For example, suppose it is stuck at executing `fvm flutter pub get ...`,
then maybe try to execute that command directly in the shell and see whether it also get stuck.

## Failed to load dynamic library 'librust_lib_my_app.so': dlopen failed: library "librust_lib_my_app.so"

calivene is compatible with both old and new Flutter. If you see error like `Flutter plugin not found, CargoKit plugin will not be applied.` or `dlopen failed: library "librust_lib_my_app.so" not found` in `flutter run --verbose`, then it is probably because the Cargokit (`rust_builder/cargokit`) version in your project () does not match the Flutter version and need the following changes:

## Cargokit compatibility with Flutter

* To match Flutter `<3.32.0`: use Cargokit by copy-pasting into `rust_builder/cargokit` before the https://github.com/irondash/cargokit/commit/9b878b73cdcc8e8e00b3094257eefa4143af24f1 commit
* To match Flutter `>=3.32.0`: use Cargokit after that commit or just use it
* Or change by yourself like https://github.com/irondash/cargokit/pull/118

Related issue: upstream issue #2802

## Other problems?

Include the failing command, Calivene and SDK versions, target platform, and the relevant error in your report. [Open an issue](https://github.com/blueokanna/Calivene/issues/new/choose)
