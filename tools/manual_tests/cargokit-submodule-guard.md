# Cargokit Submodule Guard

## Purpose

Verify that building the generator fails with an actionable diagnostic when its vendored Cargokit templates are missing, and succeeds after restoring them.

## Source

- Context: upstream PR #3531.

## When To Run

Run after changing the build script or moving the embedded Cargokit templates.

## Preconditions

Start from the repository root on a committed revision with the root `calivene` package and both vendored Cargokit trees. Network access is needed for uncached Cargo dependencies.

## Environment

Use Git, Bash, and the repository's Rust/Cargo toolchain. Flutter, Dart, and a device are not required.

## Preparation

Create a disposable clone and move both Cargokit trees outside it to simulate missing templates. Copy both build script files from the current checkout to include any local changes to the scripts.

```bash
mkdir .cargokit-guard-check || exit 1
test_dir="$PWD/.cargokit-guard-check"
git clone --quiet --shared . "$test_dir/checkout"
cp build.rs "$test_dir/checkout/build.rs"
cp frb_codegen/build.rs "$test_dir/checkout/frb_codegen/build.rs"
cd "$test_dir/checkout" || exit 1
app_cargokit=frb_codegen/assets/integration_template/cargokit/app/rust_builder/cargokit
plugin_cargokit=frb_codegen/assets/integration_template/cargokit/plugin/cargokit
mv "$app_cargokit" "$test_dir/app-cargokit"
mv "$plugin_cargokit" "$test_dir/plugin-cargokit"
```

## Test Data

Before the first build, confirm that neither template path contains `run_build_tool.sh`.

## Steps

1. Check the crate with the templates absent. Capture the output and exit code.

   ```bash
   cargo check --locked --no-default-features --features codegen --bin calivene_codegen > "$test_dir/missing.log" 2>&1
   echo "exit=$?"
   cat "$test_dir/missing.log"
   ```

2. Restore the vendored trees and repeat the check.

   ```bash
   mv "$test_dir/app-cargokit" "$app_cargokit"
   mv "$test_dir/plugin-cargokit" "$plugin_cargokit"
   cargo check --locked --no-default-features --features codegen --bin calivene_codegen > "$test_dir/populated.log" 2>&1
   echo "exit=$?"
   cat "$test_dir/populated.log"
   ```

## Expected Result

- The first check exits nonzero with `Cargokit git submodules are missing or empty`, lists `frb_codegen/assets/integration_template/cargokit/app/rust_builder/cargokit` and `frb_codegen/assets/integration_template/cargokit/plugin/cargokit`, and prints `git submodule update --init --recursive` in the diagnostic.
- The second check exits zero after both vendored trees are restored.

## Failure Criteria

Fail if the first check succeeds, omits an affected path or the recovery command, or the second check still fails with the guard diagnostic. Report dependency download or toolchain failures separately as setup blockers.

## Results To Capture

Record `rustc --version`, `git --version`, both exit codes, and the two Cargo logs.

## Cleanup

Return to the original checkout, save the two logs with the test results, and remove the disposable clone under `$test_dir`.

## Future Automation

The Rust integration test covers detection and diagnostics with temporary fixtures. This manual test also verifies the actual Git and Cargo recovery workflow.
