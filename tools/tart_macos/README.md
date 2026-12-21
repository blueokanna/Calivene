# Calivene macOS and iOS testing with Tart

[简体中文](README.zh-CN.md) · [Contributor tools](../README.md)

Use an Apple silicon Mac with Tart and Packer to prepare a reusable macOS VM. Build a candidate, verify a disposable clone, then promote the candidate. Keep the base stopped and unchanged. Give each worktree its own clone for development and tests.

## Check the host and source image

Start at the repository root. Run the remaining host commands from the Packer directory so the provision script resolves correctly.

```bash
cd tools/tart_macos/packer
tart list
df -h .
packer fmt -check .
packer init .
```

The [template](packer/calivene-tart-base.pkr.hcl) requires the Tart plugin `>= 1.20.0` and requests 4 CPUs, 16 GB of memory and a 140 GB virtual disk. `packer init` downloads plugins. Check free space on the actual Tart storage volume. APFS clones share blocks initially, but caches, simulator data and builds grow independently. Use `df` to check available space because `du` can count shared data repeatedly.

- Use a trusted, versioned OCI image and record its digest and the provisioning revision. A tag can move. The examples use `ghcr.io/cirruslabs/macos-sonoma-xcode:16.1`.
- The template uses the image's default `admin` SSH credentials. Keep guests on an isolated network. The [provision script](packer/scripts/provision-calivene-tart-base.sh) needs sudo, Xcode, `xcrun`, Git, curl, Python 3, an existing Flutter Git checkout at `~/flutter` and Homebrew if CocoaPods is missing. It accepts the Xcode license and runs first-launch setup.
- Provisioning selects Flutter 3.50.0, installs Rust 1.93.1, adds both iOS simulator targets to the pinned and stable toolchains, caches iOS and macOS artifacts and disables Spotlight indexing. Compare version changes with [CI](../../.github/workflows/ci.yaml) and the [devcontainer](../../.devcontainer/Dockerfile). The script expects `stable-aarch64-apple-darwin` to be available when adding targets.

## Build one candidate

Check `tart list` for name conflicts first. The default `target_vm` is `calivene-tart-base-candidate`. Choose an unused name with `-var 'target_vm=…'` if necessary and substitute it below. Choose **one** source path.

### Direct download from GHCR

Override both local mirror defaults for an HTTPS download.

```bash
packer validate -var 'source_vm=ghcr.io/cirruslabs/macos-sonoma-xcode:16.1' -var 'allow_insecure=false' . &&
  packer build -var 'source_vm=ghcr.io/cirruslabs/macos-sonoma-xcode:16.1' -var 'allow_insecure=false' .
```

Tart fetches `source_vm` on the host. The optional Packer variable `host_proxy_url` applies only to downloads **inside the guest**. Leave it empty for direct access. If needed, add `-var "host_proxy_url=$GUEST_PROXY_URL"` before the final `.` with a proxy reachable from the guest. Restrict access to the VM network and test it from an existing guest first. Guest loopback refers to the guest itself.

### Optional local OCI mirror

For an unreliable host download, use Docker and `crane` to stage the image. Reserve space for the registry volume and make sure the container name and port are free. Keep HTTP bound to loopback. Configure any host download proxy for `crane` and bypass it for the mirror.

```bash
docker run -d --rm --name calivene-tart-registry \
  -p 127.0.0.1:5000:5000 -v calivene-tart-registry:/var/lib/registry registry:2
curl --noproxy 127.0.0.1 -fsS http://127.0.0.1:5000/v2/
```

After the registry responds, copy the image and compare both digests with the trusted source. Stop if either lookup fails or the digests differ.

```bash
upstream=ghcr.io/cirruslabs/macos-sonoma-xcode:16.1
mirror=127.0.0.1:5000/cirruslabs/macos-sonoma-xcode:16.1
(
  export NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
  crane digest "$upstream" &&
    crane copy "$upstream" "$mirror" &&
    crane digest "$mirror"
)
```

The template defaults to this mirror with `allow_insecure=true`. Use that setting only for the local HTTP registry.

```bash
packer validate . && packer build .
```

After the build, `docker stop calivene-tart-registry` stops the example registry and keeps its named volume.

## Verify a disposable clone

On the host, confirm that the candidate is stopped and the probe name is free. `tart run` stays in the foreground and opens a guest window.

```bash
tart list
tart clone calivene-tart-base-candidate calivene-tart-probe && tart run calivene-tart-probe
```

Open Terminal **inside the probe**. Check the versions against the build settings. Both target lists should include `aarch64-apple-ios-sim` and `x86_64-apple-ios`.

```zsh
sw_vers
xcodebuild -version
flutter --version
pod --version
rustc --version
cargo --version
rustup target list --installed
rustup target list --installed --toolchain stable-aarch64-apple-darwin
xcrun simctl list runtimes
xcrun simctl list devices available
```

Provisioning does not install a specific simulator runtime. Confirm the Xcode version supports the intended SDK and a suitable simulator is available before trying iOS tests. If checks fail, update the template or provision script and rebuild a fresh candidate. Avoid manual fixes to the base.

## Promote and use the base

Shut down the probe, or run `tart stop calivene-tart-probe` from another host terminal. Only delete the probe with `tart delete calivene-tart-probe` after confirming its name and saving any results.

After verification, clone the stopped candidate under the base name on the host. If `calivene-tart-base` already exists, keep it for rollback and set `base` to a new versioned name.

```bash
base=calivene-tart-base
tart clone calivene-tart-base-candidate "$base"
```

For each worktree, use the verified base name and an unused VM name. If you already have a prepared base, start here and set `base` to its name.

```bash
tart clone "${base:-calivene-tart-base}" calivene-tart-worktree-1 &&
  tart run calivene-tart-worktree-1
```

Create a separate Calivene checkout in the worktree VM. Packer does not transfer source files. From that checkout's root, run a [macOS integration test](../../examples/flutter_via_create/integration_test/simple_test.dart) or use the [simulator lookup script](../find_ios_simulator_udid.py) to select an installed device for iOS.

```bash
bash ./calivene_dev test-flutter-native --package examples/flutter_via_create --flutter-test-args '--device-id macos'
```

For iOS, substitute an available simulator label and check the selected runtime before testing.

```bash
udid=$(python3 tools/find_ios_simulator_udid.py 'iPhone 16 Pro Simulator (18.1)') &&
  xcrun simctl bootstatus "$udid" -b &&
  bash ./calivene_dev test-flutter-native --package examples/flutter_via_create --flutter-test-args "--device-id $udid"
```

Use the [manual test plan](../manual_tests/calivene-local-tart-apple-dev-env.md) for expected results and evidence. Its separate VM management helper is outside this checkout. The commands here use Tart directly.
