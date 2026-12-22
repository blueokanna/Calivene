# HarmonyOS setup

Before creating or building an OHOS project, set up the OpenHarmony Flutter
toolchain. The full environment guide is maintained by the OpenHarmony Flutter
team:

- [OpenHarmony Flutter environment setup, English](https://gitcode.com/CPF-Flutter/flutter_samples/blob/master/ohos/docs/03_environment/OpenHarmony-flutter-environment-setup.md)
- [OpenHarmony Flutter environment setup, Chinese](https://gitcode.com/CPF-Flutter/flutter_samples/blob/master/ohos/docs/03_environment/OpenHarmony-flutter%E7%8E%AF%E5%A2%83%E6%90%AD%E5%BB%BA%E6%8C%87%E5%AF%BC.md)

Follow that guide to install DevEco Studio, JDK 17, the OHOS-enabled Flutter
SDK, the OpenHarmony SDK, and the required `ohpm`, `hvigor`, `node`, and `hdc`
tools. After configuring the toolchain, run:

```shell
flutter doctor -v
```

Both Flutter and OpenHarmony should be reported as available. If the doctor
output reports a missing OpenHarmony component, finish the corresponding setup
step from the environment guide before continuing.

## Supported baseline

The repository's CI baseline is:

| Component | Supported baseline |
|---|---|
| Flutter OHOS | branch `oh-3.41.9-dev`, commit `6d7e5b43fb43bb85ba0a59e3469299ebcf45a637` |
| HarmonyOS command-line tools | `6.1.1.280` |
| JDK | 17 |
| Rust | stable; CI currently uses `1.93.1` |
| Integration backend | CargoKit |
| Required ABI/build mode | arm64 release (`ohos-arm64` / `arm64-v8a`) |

The CI workflow pins these values. On Windows, CargoKit and Native Assets each
produced unsigned ARM64 and x86-64 release HAPs with Flutter `3.41.9+ohos-1.0.4`.
Each archive contained the Flutter engine, the compiled app and a Rust library
with the bridge exports for the selected ABI. The `.text` section of each
packaged Rust library matched its Rust 1.88.0 build. Device execution requires
a signed HAP and a device visible to `hdc`.

CargoKit is the default and works with the OHOS Flutter FFI plugin and CMake.
Its build tool requires Dart 3.11 or later and ships with the NextJson Wasm
module for reading project settings. Keep `build_tool/calivene_config` with
CargoKit when copying the tooling into a project.
Native Assets also works with forks that pass the OHOS SDK compiler to build
hooks and package bundled code assets into a HAP. The `calivene` Dart package
includes the runtime and the Native Assets hook and requires Dart 3.10.0 or
later. The Native Assets example apps use Dart 3.11 or later, including the
Dart 3.11.5 SDK bundled with Flutter `3.41.9+ohos-1.0.4`. Use Dart 3.13 or later
for the repository’s `calivene_dev` commands.

| Flutter target | HAP directory | Rust target |
|---|---|---|
| `ohos-arm64` | `libs/arm64-v8a` | `aarch64-unknown-linux-ohos` |
| `ohos-x64` | `libs/x86_64` | `x86_64-unknown-linux-ohos` |

Install the targets on the Rust toolchain that builds the crate. Hvigor can
build both ABIs for a CargoKit plugin even when Flutter targets only one.
The current toolchain rejects 32-bit `armeabi-v7a`.

```shell
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
```

Both routes require `cdylib` in `[lib].crate-type` in `Cargo.toml`.
Unsigned arm64 release builds of the CargoKit integrate app and Native Assets
create app were also checked on Windows with Flutter `3.41.9+ohos-1.0.4`,
Rust `1.100.1` and the HarmonyOS 26 SDK. Both HAPs contained the Flutter
engine, the compiled app and an AArch64 Rust library with the bridge exports.

## Example applications and plugins

Start in the Flutter host directory below, relative to [examples](https://github.com/blueokanna/Calivene/tree/main/examples).
Use the OHOS Flutter fork to create the app runner with `flutter create --platforms=ohos .`
only if the host has no `ohos/` directory. The `ohos/` directory inside a
CargoKit plugin builds a native module and does not supply the app runner.

| Flutter host | Rust crate relative to the host | Integration |
|---|---|---|
| `flutter_via_create`, `flutter_via_integrate` | `rust/` | CargoKit plugin in `rust_builder/` |
| `flutter_via_create_native_assets`, `flutter_via_integrate_native_assets` | `rust/` | Native Assets hook |
| `flutter_package/example` | `../rust/` | CargoKit plugin in the parent package |
| `flutter_package_native_assets/example` | `../rust/` | Native Assets hook in the parent package |
| `gallery` | `rust/` | CargoKit module `rust_builder` packages `librust_lib.so` |
| `integrate_third_party` | `rust/` | CargoKit plugin in `rust_builder/` |
| `rust_ui_counter/ui`, `rust_ui_todo_list/ui` | `../` | CargoKit plugin in `rust_builder/` |

The ten hosts passed locked dependency resolution, static analysis and
Flutter kernel compilation with the OHOS fork's Dart 3.11.5 SDK. The Rust UI
bindings import the Material library bundled with Flutter. All seven CargoKit
plugins passed CMake configuration for both ABIs. The Rust libraries for the
two standalone plugins, the gallery, the third-party integration and both Rust
UI apps also linked on both ABIs and exported the bridge entry points.

The counter was additionally built as an unsigned ARM64 release HAP with a
fresh OHOS runner. Its packaged Rust library matched the `.text` section of
the Rust 1.88.0 build. The counter and todo interaction tests also passed on
the OHOS SDK's Windows Flutter test engine with native Windows Rust libraries.
These checks cover UI updates and disposal of the Rust state handle. Device
behavior requires a signed HAP and a connected target. The other hosts still
need individual packaging checks before deployment.

## `OHOS_SDK_HOME`

Set `OHOS_SDK_HOME` to the SDK's `native` directory containing `llvm` and
`sysroot`. CargoKit can also use `OHOS_SDK_NATIVE` from the CMake toolchain
when the environment variable is absent. The repository preflight requires
`OHOS_SDK_HOME` explicitly.

On Windows, add or update an environment variable named `OHOS_SDK_HOME`.
It can be either a user environment variable or a system environment variable,
as long as the terminal and IDE used for building can read it. Its value should
be the SDK `native` directory, for example
`D:\DevEco Studio\sdk\default\openharmony\native`.

On macOS or Linux, add this to your shell profile, such as `~/.bashrc`,
`~/.zshrc`, or `~/.profile`, so the variable persists after restarting the
terminal:

```shell
export OHOS_SDK_HOME=/opt/Huawei/SDK/18/native
```

CargoKit passes the SDK sysroot to Cargo as a single argument, including when
the path contains spaces. On Windows, place the OHOS Flutter SDK checkout on
the same drive as the app so Hvigor can resolve relative plugin paths.

Restart your terminal and IDE after changing the environment variable, then
confirm the value before building:

```shell
echo $OHOS_SDK_HOME
```

On Windows PowerShell, use:

```powershell
echo $env:OHOS_SDK_HOME
```

The repository's OHOS build gate runs an environment preflight before invoking
Flutter. It validates `OHOS_SDK_HOME` and checks for
`llvm/bin/clang`, `llvm/bin/llvm-ar`, and `sysroot`, confirms that the active
Flutter SDK advertises the `ohos` platform, and verifies that JDK's `jar` tool is
available or that `unzip` can be used as a HAP inspection fallback. The
successful preflight log also prints the Flutter target, Rust target, HAP ABI,
and selected native SDK path.

The OHOS Flutter fork may ship an older Dart SDK than the repository's internal
development tools. Keep the OHOS Flutter executable first on `PATH` for Flutter
builds, and put a Dart 3.13 or newer executable directory earlier on `PATH`
than the fork's `bin` directory when running `calivene_dev` commands.

When DevEco Studio is installed on macOS, use its bundled Hvigor wrapper and
Node runtime for Hvigor and `ohpm`. Put the matching Hvigor directory before a
standalone command-line-tools installation; mixing Hvigor releases can fail
with errors such as `WithParamReplacement is not a function`. Adjust these
paths for your installation:

```shell
export HVIGOR_HOME=/Applications/DevEco-Studio.app/Contents/tools/hvigor
export NODE_HOME=/Applications/DevEco-Studio.app/Contents/tools/node
export PATH="$HVIGOR_HOME/bin:$NODE_HOME/bin:$PATH"
command -v hvigorw
hvigorw --version
```

You can perform the equivalent core checks locally before a build:

```shell
flutter create --help | grep -w ohos
test -x "$OHOS_SDK_HOME/llvm/bin/clang"
test -x "$OHOS_SDK_HOME/llvm/bin/clang++"
test -x "$OHOS_SDK_HOME/llvm/bin/llvm-ar"
test -d "$OHOS_SDK_HOME/sysroot"
jar --version || unzip -v
```

On Windows, check for `clang.exe`, `clang++.exe`, and `llvm-ar.exe` under
`llvm\bin` in PowerShell or File Explorer.

## Creating an OHOS project

If your project uses FVM to manage Flutter versions, always pass
`--skip-fvm-install` when running calivene commands for an OHOS
project.

HarmonyOS/OpenHarmony Flutter is a Huawei community fork of Flutter. Official
Flutter does not support OHOS, but FVM installs Flutter from the official
Flutter releases by default. Without `--skip-fvm-install`, FVM may try to fetch
an official Flutter SDK, which can get stuck or leave the OHOS project unable to
run.

After the HarmonyOS toolchain is ready, run the source-checkout command from `Calivene/examples/` to create a project with OHOS enabled. [Install the generator](../../quickstart.md#1-install)

```shell
calivene_codegen create my_app --local --platforms ohos --skip-fvm-install
```

If you also want the usual Flutter mobile platforms, include them explicitly:

```shell
calivene_codegen create my_app --local --platforms android,ios,ohos --skip-fvm-install
```

For an existing OHOS project directly under `Calivene/examples/`, run the integration command from its root.

```shell
calivene_codegen integrate --local --platforms ohos --skip-fvm-install
```

### Native Assets applications

To use Native Assets, run `create` from `Calivene/examples/`, or run `integrate` from an app directly under that directory that already has an `ohos` directory.

```shell
calivene_codegen create my_app --local --platforms ohos --integration-backend native-assets --skip-fvm-install
calivene_codegen integrate --local --platforms ohos --integration-backend native-assets --skip-fvm-install
```

For a checked-in Native Assets app without an `ohos` directory, run
`flutter create --platforms=ohos .` in the app directory with the OHOS fork.
Review the generated product settings before building. Keep the generated
`hook/build.dart` or call `CaliveneNativeAssetsBuilder` from an existing hook.

Hosted `code_assets` and `native_toolchain_rust` lack an OHOS target mapping.
The Calivene hook recognizes an explicit `ohos` target and the `linux` target
paired with the OHOS SDK compiler supplied by Flutter `3.41.9+ohos-1.0.4`.
It runs Cargo for the matching OHOS triple and registers the crate's `.so`
as a bundled code asset. Ordinary Linux builds keep the upstream Rust builder.
If your fork supplies neither target information nor the OHOS compiler, or
cannot package bundled code assets, use CargoKit.

For a hook with an explicit `ohos` target and no compiler metadata, set
`NIX_CALIVENE_OHOS_SDK_HOME` to the native SDK directory. The Flutter hook runner
filters ordinary environment variables. To override the Rust version pinned
in `rust-toolchain.toml`, set `NIX_CALIVENE_RUSTUP_TOOLCHAIN` to an installed
toolchain such as `stable` with the selected OHOS targets installed.

## Building and inspecting an unsigned HAP

Run these commands in the app directory using the OHOS Flutter toolchain.

```shell
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign
```

To confirm that the Rust library was packaged into every HAP, inspect each
archive independently:

```bash
set -o pipefail
find build/ohos/hap -name '*.hap' -print0 |
  (
    hap_count=0
    while IFS= read -r -d '' hap; do
      jar tf "$hap" |
        grep 'libs/arm64-v8a/librust_lib_my_app\.so$' >/dev/null || {
        echo "Missing Rust library: $hap" >&2
        exit 1
      }
      ((hap_count += 1))
    done
    ((hap_count > 0)) || { echo 'No HAP files found' >&2; exit 1; }
  )
```

The command should succeed for every HAP. Each archive should contain the
library for your Rust crate, such as
`libs/arm64-v8a/librust_lib_my_app.so`. Cargo replaces hyphens in crate names
with underscores in the generated library filename; replace the example name in
the command when your crate uses a different name. A HAP that contains only
Flutter or system libraries cannot call the generated Rust bridge.

For a closer check, extract the Rust library from the unsigned archive into
a clean inspection directory and inspect the ELF header and exported symbols.

```bash
hap="$PWD/build/ohos/hap/entry-default-unsigned.hap"
lib=libs/arm64-v8a/librust_lib_my_app.so
mkdir -p build/ohos/inspect
(
  cd build/ohos/inspect || exit 1
  jar xf "$hap" "$lib" &&
    "$OHOS_SDK_HOME/llvm/bin/llvm-readelf" -h --dyn-syms --wide "$lib" |
    grep -E 'Machine:|calivene_get_rust_content_hash|calivene_pde_ffi_dispatcher_primary'
)
```

For arm64, expect `AArch64` and the bridge exports. Also check for
`libflutter.so` and `libapp.so` in the same ABI directory in a release HAP.
A signed device run is needed to verify loading and executing the bridge.

## Running the signed HAP smoke test on a device

The repository provides a repeatable device smoke command for a signed HAP.
The command refuses to replace an existing application, installs the HAP,
starts its ability, waits for a log marker that proves the Rust call completed,
saves the matching process logs, bounds every `hdc` invocation, and uninstalls
the test application during cleanup. If installation reports a failure, the
command checks whether the bundle nevertheless appeared before deciding whether
to uninstall it.

Build the quickstart with the dedicated smoke entrypoint, then sign the HAP
through your normal secure signing workflow:

```shell
cd examples/flutter_via_create
flutter build hap --debug \
  --target ohos/ohos_device_smoke_main.dart
```

Connect exactly one development device, confirm it is visible, and run:

```shell
hdc list targets
./calivene_dev ohos-device-smoke \
  --hap /absolute/path/to/entry-default-signed.hap \
  --bundle com.example.flutter_via_create \
  --ability EntryAbility
```

When more than one device is connected, select one explicitly:

```shell
./calivene_dev ohos-device-smoke \
  --hap /absolute/path/to/entry-default-signed.hap \
  --bundle com.example.flutter_via_create \
  --device-id DEVICE_UDID
```

The dedicated entrypoint emits `CALIVENE_OHOS_SMOKE_RESULT=PASS` after completing a
synchronous Dart-to-Rust string call. For a broader device test fixture, pass
its deterministic marker with `--expected-log`. The command also checks that
`--bundle` matches the HAP metadata before installation. Logs are saved under
`target/ohos_device_smoke` by default. Use a dedicated bundle name
whose application is not already installed on the device; the command
intentionally aborts instead of overwriting user application data. To use a
dedicated name, change `bundleName` in `ohos/AppScope/app.json5` before building
and pass exactly the same value to `--bundle`.

The command does not create or manage signing credentials. Configure a debug
signature in DevEco Studio or sign the HAP through your existing secure signing
workflow before running it. Do not commit `.p12`, provision profiles, passwords,
or generated signing configuration.

The build gate defaults to `ohos-arm64` and checks the matching `arm64-v8a`
Rust library. To build another supported target, set
`CALIVENE_OHOS_TARGET_PLATFORM` before running the repository build command:

```shell
CALIVENE_OHOS_TARGET_PLATFORM=ohos-x64 ./calivene_dev build-flutter \
  --package examples/flutter_via_create \
  --target ohos
```

The gate checks the selected ABI and rejects `ohos-arm` before Flutter starts.

The build gate uses release mode by default. To validate the same packaging
checks against a different Flutter mode, set `CALIVENE_OHOS_BUILD_MODE` to `debug`,
`profile`, or `release`:

```shell
CALIVENE_OHOS_BUILD_MODE=profile ./calivene_dev build-flutter \
  --package examples/flutter_via_create \
  --target ohos
```

The mode value is validated before Flutter starts so a typo cannot silently
produce a different artifact.

## HarmonyOS PC and OpenHarmony device types

Some Flutter OHOS templates generate an entry module that only declares the
`phone` device type. On an OpenHarmony PC or 2-in-1 SDK this can produce an empty
system-capability intersection during the Hvigor build. The checked-in
quickstart entry module includes the broad `default` and `tablet` types. For an
existing application, update the application entry module's `deviceTypes` for
the target product when the generated `phone` type is unsupported, for example:

```json5
"deviceTypes": [
  "default"
]
```

Keep `runtimeOS`, `compatibleSdkVersion`, and the installed SDK component from
the same HarmonyOS or OpenHarmony toolchain family. Switching only `runtimeOS`
without matching SDK components can instead produce `SDK component missing`.
For an existing application, preserve its product-specific phone, tablet, PC,
and signing configuration rather than replacing the whole build profile.
