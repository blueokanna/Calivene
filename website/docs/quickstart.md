import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';

# Quickstart

## 1. Install

Install Git, Rust 1.88 or later, and Flutter with Dart 3.11 or later for the default CargoKit backend. Use `flutter doctor` and `flutter devices` to check that a native target is ready. [Install Flutter](https://docs.flutter.dev/get-started/install) · [Install Rust](https://www.rust-lang.org/tools/install)

Clone Calivene and install its `calivene_codegen` executable from the `calivene` Rust crate.

```sh
git clone https://github.com/blueokanna/Calivene.git
cd Calivene
rustup component add rustfmt
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen --version
```

## 2. Create new projects / Add to existing projects

The source-checkout commands use `--local` to resolve both Calivene dependencies from this checkout. Keep the app or package directly under `Calivene/examples/`. `--skip-fvm-install` skips SDK installation through FVM.

<Tabs>

<TabItem value="Create new">

From the checkout root, create a Flutter app and enter its directory.

```shell
cd examples
calivene_codegen create my_app --local --skip-fvm-install
cd my_app
```

</TabItem>

<TabItem value="Add to existing">

From the root of an existing Flutter app directly under `Calivene/examples/`, run the integration command.

```shell
calivene_codegen integrate --local --skip-fvm-install
```

</TabItem>

<TabItem value="Native assets">

Use the Native Assets backend when you want Dart/Flutter build hooks to build and bundle the Rust library. The `calivene` Dart package requires Dart 3.10.0 or later. Use a Flutter/Dart SDK that supports build hooks and code assets and meets the generated project’s SDK constraint.

```shell
cd examples
calivene_codegen create my_app --local --skip-fvm-install --integration-backend native-assets
cd my_app
```

For an existing Flutter app directly under `Calivene/examples/`, use the integration command from that app’s root.

```shell
calivene_codegen integrate --local --skip-fvm-install --integration-backend native-assets
```

</TabItem>

<TabItem value="Pure dart">

Please refer to [this page](guides/miscellaneous/pure-dart).

</TabItem>

<TabItem value="Flutter Package">

From the checkout root, create a Flutter plugin backed by the same Calivene checkout.

```shell
cd examples
calivene_codegen create my_package --local --skip-fvm-install --template plugin
cd my_package/example
```

</TabItem>

<TabItem value="More approaches">

Please visit [this page](manual/integrate/overview).

</TabItem>

</Tabs>

### Remark: Directory structure

import DirectoryStructureBriefExplain from './snippets/_directory-structure-brief-explain.mdx';
import DirectoryStructureBriefList from './snippets/_directory-structure-brief-list.mdx';

<DirectoryStructureBriefExplain/>

For more details, please see [this page](guides/miscellaneous/directory).

## 3. Run it

<Tabs>

<TabItem value="Default">

Run the app from its root and select a native device if Flutter prompts. On Windows you can use `flutter run -d windows` directly. [Run a Flutter app](https://docs.flutter.dev/get-started/test-drive)

```shell
flutter run
```

</TabItem>

<TabItem value="Web">

Build the Rust WebAssembly module before launching the Flutter app in Chrome. See the WebAssembly toolchain setup before running the first command. [WebAssembly toolchain](./index.md#threaded-webassembly)

```shell
calivene_codegen build-web --skip-fvm-install
flutter run -d chrome --web-header=Cross-Origin-Opener-Policy=same-origin --web-header=Cross-Origin-Embedder-Policy=require-corp
```

For Dart WebAssembly, add `--wasm` to `flutter run` or `flutter build web`.

</TabItem>

</Tabs>

The app calls Rust and displays `Hello, Tom!`. For a generated app on Windows, run `flutter test integration_test/simple_test.dart -d windows` from the app root to check the greeting.

## 4. Modify it

Stop the app, change `Hello, {name}!` to `Hi, {name}!` in `rust/src/api/simple.rs`, and run the generator from the app root containing `calivene.yaml`.

```shell
calivene_codegen generate --skip-fvm-install
flutter run
```

The app now displays `Hi, Tom!`. Update the expected greeting in `integration_test/simple_test.dart` if you rerun the test. The generated Dart API is imported in `lib/main.dart`, which calls `await RustLib.init()` before calling `greet`. When adding or changing a public Rust API, run `generate` to update both sides of the bridge. Add `--watch` to regenerate as you edit.

```shell
calivene_codegen generate --skip-fvm-install --watch
```

## What's next

On one hand, if you like to see a live demo, please visit [the next page](demo).

On the other hand, [the guides chapter](guides) introduces all features, customizations, common scenario how-tos, etc.
There are a lot of documentations, but there is no need to learn all in details. Instead:

import Intuition from './snippets/_tip-use-intuition.mdx';

<Intuition/>
