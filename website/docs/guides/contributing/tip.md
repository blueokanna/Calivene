# Misc Tips

## AI Assistant Skills

For common development workflows, see the skills in `.claude/skills/`.

## Tips for development

### Docker and devcontainer

Optionally, you can use Docker and/or devcontainer to quickly get a standardized development environment. The related code is in `.devcontainer`. For daily use, manual Docker commands, Apple Silicon notes, and publishing the dev Docker image, see `.claude/skills/calivene-docker/SKILL.md`.

### Developer launcher

Run `./calivene_dev` from the checkout root, or `.\calivene_dev.bat` on Windows. The launchers run the unpublished `calivene_internal` package in `tools/dev` with Dart 3.13 or later. The `precommit --mode fast` command runs the fast generation and formatting checks. Use `--mode slow` for the full checks.

### CI autofix for generated changes

If generated or normalized files are missing from a pull request, the `Precommit Autofix` bot comment explains how to apply its patch artifact locally.
For fork pull requests, a follow-up trusted workflow posts the comment after the patch workflow completes, as the latter runs with read-only permissions.

### Temporarily narrow CI while iterating

When a PR needs several quick CI iterations, it is fine to temporarily make unrelated jobs not trigger, for example by adding an always-false `if` guard or otherwise narrowing the workflow to the jobs you are actively debugging.
Keep this as a separate temporary commit whenever possible, and revert it before the PR is ready for review or merge.
The final PR should run the normal CI surface again, so reviewers can trust that the broad matrix was not accidentally bypassed.

### The `just codegen`

To run the `calivene_codegen`, but using the local code (instead of a released version),
please replace it with `just codegen`.

## Draw a flamegraph for performance

If you are not working on improving performance, please ignore this subsection.

I have made some small scripts for me to get flamegraph on MacOS.
The scripts contain absolute paths, extra pieces for MacOS to work, etc.
So you can look at the source code and modify to suit your needs.

To execute it:

```shell
./calivene_dev bench-flamegraph-compile
./calivene_dev bench-flamegraph-run --filter 'VoidFunction.*CaliveneCstSse.*false' --loop-count 10000000
```

## Debug in Safari (or other browsers)

Use the repository server to test a built Flutter web app in Safari or another browser. From the checkout root, build the app and pass the output directory as an absolute path.

```sh
./calivene_dev build-flutter --target web --package examples/flutter_via_create
./calivene_dev serve-web --web-root "$PWD/target/build_flutter_output" --no-open
```

Open `http://localhost:8080` in the browser. Use `--target web-wasm` to compile Dart to Wasm, or `--package examples/flutter_via_create_native_assets` for the Native Assets example. The build command produces the Rust Wasm assets before the Flutter build. Both targets need cross-origin isolation to share WebAssembly memory. The built-in server sends `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`.

## Print missing stack traces

This script quickly print out every uncaught exception with stack traces.
For example, when working on Safari, the stack traces are missing without this.

```dart
Future<void> main() async {
  FlutterError.onError = (details) {
    FlutterError.presentError(details);
    print('FlutterError.onError $details');
  };
  PlatformDispatcher.instance.onError = (error, stack) {
    print('PlatformDispatcher.instance.onError $error $stack');
    return true;
  };
  await runZonedGuarded(
    () async {
      YOUR_ORIGINAL_CODE_HERE;
    },
    (error, stackTrace) => print('runZonedGuarded error $error $stackTrace'),
  );
}
```
