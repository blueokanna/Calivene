# Calivene Windows desktop tests on VMware Fusion

[简体中文](README.zh-CN.md) · [Contributor tools](../README.md)

On an Apple silicon Mac, Packer builds a Windows 11 Arm base box. Vagrant uses that box to start a separate Fusion VM for each Git worktree. If you already have a compatible box, configure the host and go straight to the worktree steps. For macOS and iOS checks, see [Tart](../tart_macos/README.md).

## Check the Mac

Run the examples in one zsh session at the repository root. The [Python helper](calivene_vmware_windows_env.py) uses only the standard library. Define a shortcut for this session, then check the host without starting a VM.

```zsh
calivene_vm() {
  python3 tools/vmware_windows/calivene_vmware_windows_env.py "$@"
}
calivene_vm --help
calivene_vm self-test
calivene_vm check-host
```

`self-test` creates temporary test files. `check-host` checks only for `vmrun`, Vagrant and Packer. Look for an empty `missing` list. Install VMware Fusion Pro, open it once to finish setup, and install Vagrant and the Vagrant VMware Utility. macOS installers may require administrator approval. The VMware provider plugin must also be present in the Vagrant home used below.

Building a box also needs `hdiutil`, `rsync`, `xorriso` and the Fusion Arm64 driver archive. The helper looks for `Contents/Library/isoimages/arm64/drivers-arm64.zip` inside `/Applications/VMware Fusion.app` as shipped with Fusion 26. Set `CALIVENE_VMWARE_FUSION_ARM64_DRIVERS_ZIP` if it is elsewhere.

## Configure storage and access

Choose a private directory outside the checkout on a mounted external volume. Replace the example volume name below. `config --json` resolves settings without creating the VM directories. `init-root` checks the mount under `/Volumes` and requires 100 GiB free by default. `info --json` reports paths and free space and can create the root.

```zsh
export CALIVENE_WINDOWS_VM_ROOT=/Volumes/BuildDisk/calivene-windows
calivene_vm config --json
calivene_vm init-root && calivene_vm info --json
```

Only continue after the storage check passes. The helper sets `VAGRANT_HOME` to `vagrant/home` under this root. Check that location and install the plugin there if missing.

```zsh
VAGRANT_HOME="$CALIVENE_WINDOWS_VM_ROOT/vagrant/home" vagrant plugin list
VAGRANT_HOME="$CALIVENE_WINDOWS_VM_ROOT/vagrant/home" vagrant plugin install vagrant-vmware-desktop
```

For persistent settings, use `~/.config/calivene/vmware_windows.json` or select a file with `CALIVENE_WINDOWS_CONFIG`. Command-specific options such as `--iso` take precedence over environment variables, which override JSON. The examples use the exported root for shell path expansion as well.

```json
{
  "vm_root": "/Volumes/BuildDisk/calivene-windows",
  "vagrant_box": "calivene/windows11-arm64",
  "vm_gui": true
}
```

- **Isolate the VM network.** [Guest setup](provision/prepare-guest-control.ps1) enables OpenSSH and allows unencrypted WinRM with Basic authentication. Keep control ports off untrusted networks. Do not use a personal password.
- **Keep credentials consistent.** The helper checks `CALIVENE_WINDOWS_VM_PASSWORD`, then `~/.secrets/CALIVENE_WINDOWS_VM_PASSWORD`, then `credentials/guest-password.txt` under the VM root. It creates the last file if necessary. Keep the password used to build the box. Use the default account `calivene` for builds. The helper can change the unattended account but does not forward `vm_username` to Packer's `guest_username` variable.
- **Protect local files.** Generated `Autounattend.xml` contains the password in plaintext. Keep the staging tree, remastered ISO, boxes, upload ZIPs and logs private. Proxy URLs appear in diagnostic output. Avoid credentials in URLs or command arguments.
- **Separate the proxies.** `CALIVENE_WINDOWS_HOST_PROXY_URL` (`host_proxy_url`) covers host downloads during Packer operations. The wrapper and helper bypass the proxy for the WinRM host. `CALIVENE_WINDOWS_GUEST_PROXY_URL` (`guest_proxy_url`) must be reachable from Windows and persists in the guest. Leave both unset for direct access.

## Build and import the base once

Use Microsoft's Windows 11 Arm64 download page to obtain the English multi-edition ISO and its official SHA-256 for that exact release. The unattended installer uses `en-US`, selects image index 1 and **erases guest disk 0**. Use only the disposable VM created by the [Packer template](packer/windows11-arm64.pkr.hcl). Never boot this media on a machine with data you need.

Place the ISO at the path below or set `CALIVENE_WINDOWS_ISO` to its actual path. Enter the official digest as 64 hexadecimal characters when prompted. Continue only if `shasum` reports `OK`.

```zsh
export CALIVENE_WINDOWS_ISO="$CALIVENE_WINDOWS_VM_ROOT/downloads/iso/Windows11_Arm64.iso"
read -r 'CALIVENE_WINDOWS_ISO_CHECKSUM?Official SHA-256 > '
export CALIVENE_WINDOWS_ISO_CHECKSUM
printf '%s  %s\n' "$CALIVENE_WINDOWS_ISO_CHECKSUM" "$CALIVENE_WINDOWS_ISO" | shasum -a 256 -c -
```

The helper also accepts `iso_path` and `iso_sha256` in JSON or a `.sha256` file beside the ISO. A bare digest or `sha256:` prefix works for the helper. Without an explicit path it prefers `Windows11_Arm64.iso`, then a single `.iso` without `autounattend` in its name. A real build requires a source checksum, but by default the helper passes **the remastered ISO's own checksum** to Packer. Verify the source independently before remastering.

### Terminal wrapper

Both [run_packer_build.zsh](run_packer_build.zsh) and [validate_offline.zsh](validate_offline.zsh) execute the Python helper directly. Even with `zsh`, the helper needs execute permission. If it lacks that permission, `chmod u+x tools/vmware_windows/calivene_vmware_windows_env.py` changes its local file mode. The direct Python commands below work without that change.

```zsh
zsh tools/vmware_windows/run_packer_build.zsh --preflight-only
```

Preflight writes a log under `logs/`, checks the ISO path, required executables, `packer/output` and free space on `/` and the storage volume. It does not verify the digest, remaster the ISO or start a VM. Run only one wrapper per storage root because it shares a PID file and stop marker. Archive any existing box and nonempty output directory before rebuilding.

After preflight succeeds, run the following command for a new base. Use `--prepare-only` instead of `--add-box` to stop after ISO preparation.

```zsh
zsh tools/vmware_windows/run_packer_build.zsh --add-box
```

The wrapper initializes Packer, regenerates the unattended ISO by default, shows the console and uses `--on-error abort`. It checks disk space every 300 seconds and attempts to stop the active child if either volume drops below 100 GiB. `CALIVENE_WINDOWS_MIN_FREE_GB` adjusts the wrapper threshold. The Python build steps still require 100 GiB on the storage volume. Use `--no-force-prepare-iso` only when the source, credentials, drivers and setup scripts are unchanged.

### Direct Python alternative

This path skips the wrapper's logging and disk monitor. Use fresh output paths. `packer-build --validate` can use a placeholder checksum and writes the answer file, so it cannot establish that the source ISO is valid. `prepare-iso` reuses existing media by default. Regenerate with `prepare-iso --force` only after checking which staged files will be replaced.

```zsh
calivene_vm packer-init &&
  calivene_vm packer-build --validate &&
  calivene_vm prepare-iso &&
  calivene_vm packer-build --gui --on-error abort &&
  calivene_vm vagrant-box-add --box-file "$CALIVENE_WINDOWS_VM_ROOT/packer/boxes/calivene-windows11-arm64.box"
```

Both paths put the remastered `*.calivene-autounattend-uefi.iso` under `downloads/iso/` in the storage root. The default Vagrant box name is `calivene/windows11-arm64`. Use `CALIVENE_WINDOWS_VAGRANT_BOX` to test a new name while keeping a working box. Keep the base immutable. Make durable changes in the template or [toolchain installer](provision/install-calivene-toolchain.ps1). The installer needs `winget`, requests Visual Studio 2022 Build Tools with ARM64 C++ support, Git, CMake, Ninja and stable Rust, and downloads Flutter 3.50.0 if Flutter is absent. Check the bundled Dart version in the guest.

## Run a worktree test

Use the same storage root, box name and credentials as the import. The helper derives the VM identity from the absolute Git worktree path and copies the [Vagrantfile](Vagrantfile) into its project directory. Leave the GUI enabled for Fusion 26 unless testing headless startup.

```zsh
calivene_vm info
calivene_vm start
calivene_vm exec -- powershell -NoProfile -Command 'flutter doctor -v'
calivene_vm exec -- powershell -NoProfile -Command 'dart --version'
```

**Review the host checkout before uploading.** The ZIP includes untracked and ignored files, except paths containing `.git`, `.dart_tool`, `.idea`, `.vscode`, `build` or `target` as a path component. Check symlinks, keep secrets out of the archive and make sure required submodules are present. The [extraction script](provision/expand-uploaded-worktree.ps1) deletes and replaces `C:\calivene\worktree` on every upload. Save any guest-only work first. The host copy remains under `shared/<digest>/worktree-upload.zip`.

```zsh
calivene_vm upload &&
  calivene_vm test-flutter-windows --package examples/flutter_via_create
```

The helper invokes `test-flutter-native` with `--device-id windows` in the guest checkout. Confirm the [integration test](../../examples/flutter_via_create/integration_test/simple_test.dart) passes in the Flutter output. If PowerShell cannot resolve the extensionless launcher or the test needs an interactive desktop, open PowerShell on the Windows desktop and run the batch file explicitly.

```powershell
Set-Location C:\calivene\worktree
.\calivene_dev.bat test-flutter-native --package examples/flutter_via_create --flutter-test-args '--device-id windows'
```

Back on the Mac, use `calivene_vm stop` when finished. `calivene_vm destroy` removes the worktree VM and its local changes. Verify the target with `calivene_vm info` before choosing that operation.

## Diagnose failures

- **Startup cancelled or guest powers off.** Finish Fusion's first-run prompts. Check `"/Applications/VMware Fusion.app/Contents/Library/vmrun" -T fusion list` and `launchctl print system/com.vagrant.vagrant-vmware-utility`. Use the GUI to inspect outstanding prompts.
- **Setup stalls.** Keep the template's NVMe disk and `pvscsi` override. Check the UEFI CD boot sequence, the injected `vmxnet3` driver and the actual NAT lease. Set `CALIVENE_WINDOWS_PACKER_WINRM_HOST` (`packer_winrm_host`) if the guest address differs from `172.16.0.128`. Check proxy bypass settings for WinRM HTTP 502 errors.
- **Script regression.** `zsh tools/vmware_windows/validate_offline.zsh` runs Python compilation and self-tests, zsh syntax checks and `git diff --check`. It also checks Ruby, Packer and the website sidebar when the corresponding tools are available. It can write Python bytecode and temporary files. Use the [manual test plan](../manual_tests/calivene-local-vmware-windows-dev-env.md) to record a real VM run, redacting credentials and private paths.
