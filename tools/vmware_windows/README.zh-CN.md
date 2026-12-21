# 在 VMware Fusion 上测试 Calivene 的 Windows 桌面支持

[English](README.md) · [贡献者工具](../README.zh-CN.md)

在 Apple 芯片 Mac 上，Packer 负责构建 Windows 11 Arm 基础镜像包（box），Vagrant 使用这个镜像包为每个 Git 工作树启动独立的 Fusion 虚拟机。如果已有兼容的镜像包，配置好宿主机后可直接进行工作树测试。macOS 和 iOS 测试请参阅 [Tart 指南](../tart_macos/README.zh-CN.md)。

## 检查 Mac 环境

在仓库根目录打开 zsh，以下示例在同一会话中执行。[Python 辅助脚本](calivene_vmware_windows_env.py)只依赖标准库。先定义一个当前会话可用的快捷函数，再检查宿主机。这一步不会启动虚拟机。

```zsh
calivene_vm() {
  python3 tools/vmware_windows/calivene_vmware_windows_env.py "$@"
}
calivene_vm --help
calivene_vm self-test
calivene_vm check-host
```

`self-test` 会创建临时测试文件。`check-host` 只查找 `vmrun`、Vagrant 和 Packer，返回的 `missing` 列表应为空。请安装 VMware Fusion Pro 并打开一次，完成首次启动配置。还需安装 Vagrant 和 Vagrant VMware Utility，macOS 安装程序可能要求管理员授权。下文指定的 Vagrant 主目录中也需要安装 VMware 提供程序插件。

构建镜像包还需要 `hdiutil`、`rsync`、`xorriso` 和 Fusion 的 Arm64 驱动压缩包。脚本默认按 Fusion 26 的目录结构，在 `/Applications/VMware Fusion.app` 内查找 `Contents/Library/isoimages/arm64/drivers-arm64.zip`。如果位置不同，请设置 `CALIVENE_VMWARE_FUSION_ARM64_DRIVERS_ZIP`。

## 配置存储和访问权限

在已挂载的外置卷上选择一个仅自己可访问、位于仓库之外的目录。请替换示例中的卷名。`config --json` 会解析配置，不会创建虚拟机目录。`init-root` 会检查 `/Volumes` 下对应的卷是否已挂载，默认要求至少有 100 GiB 可用空间。`info --json` 会显示路径和可用空间，也可能创建存储根目录。

```zsh
export CALIVENE_WINDOWS_VM_ROOT=/Volumes/BuildDisk/calivene-windows
calivene_vm config --json
calivene_vm init-root && calivene_vm info --json
```

存储检查通过后再继续。脚本将 `VAGRANT_HOME` 设为存储根目录下的 `vagrant/home`。请先查看这里的插件列表，缺少插件时再执行安装命令。

```zsh
VAGRANT_HOME="$CALIVENE_WINDOWS_VM_ROOT/vagrant/home" vagrant plugin list
VAGRANT_HOME="$CALIVENE_WINDOWS_VM_ROOT/vagrant/home" vagrant plugin install vagrant-vmware-desktop
```

如需保留配置，请使用 `~/.config/calivene/vmware_windows.json`，也可通过 `CALIVENE_WINDOWS_CONFIG` 指定其他文件。`--iso` 等命令选项优先于环境变量，环境变量优先于 JSON 配置。本文的 shell 命令还会使用前面导出的根目录变量拼接路径。

```json
{
  "vm_root": "/Volumes/BuildDisk/calivene-windows",
  "vagrant_box": "calivene/windows11-arm64",
  "vm_gui": true
}
```

- **隔离虚拟机网络。** [来宾系统配置脚本](provision/prepare-guest-control.ps1)会启用 OpenSSH，并允许通过未加密的 WinRM 使用基本身份验证。请勿向不可信网络开放管理端口，也不要复用个人密码。
- **保持凭据一致。** 脚本依次查找 `CALIVENE_WINDOWS_VM_PASSWORD`、`~/.secrets/CALIVENE_WINDOWS_VM_PASSWORD` 和存储根目录下的 `credentials/guest-password.txt`，必要时会创建最后一个文件。请保留构建镜像包时使用的密码。构建时使用默认账户 `calivene`。脚本虽然可以修改无人值守安装的账户名，但不会将 `vm_username` 传给 Packer 的 `guest_username` 变量。
- **保护本地文件。** 生成的 `Autounattend.xml` 包含明文密码。请妥善保管暂存目录、重新制作的 ISO、镜像包、上传用的 ZIP 和日志。诊断输出会显示代理地址，避免在网址或命令参数中包含凭据。
- **分别设置代理。** `CALIVENE_WINDOWS_HOST_PROXY_URL`（`host_proxy_url`）用于 Packer 在宿主机上的下载。封装脚本和 Python 脚本会让访问 WinRM 主机的请求绕过代理。`CALIVENE_WINDOWS_GUEST_PROXY_URL`（`guest_proxy_url`）必须能从 Windows 访问，配置会保留在来宾系统中。可以直连时两者均留空。

## 首次构建并导入基础镜像包

从微软的 Windows 11 Arm64 下载页面获取英文多版本 ISO，以及与该版本和语言完全对应的官方 SHA-256 摘要。无人值守安装程序使用 `en-US`，选择索引为 1 的映像，并且**会清空来宾系统的 0 号磁盘**。请仅在 [Packer 模板](packer/windows11-arm64.pkr.hcl)创建的专用虚拟机中使用此安装介质。切勿用它启动存有重要数据的机器。

将 ISO 放到下方路径，或将 `CALIVENE_WINDOWS_ISO` 改为实际路径。看到提示后输入官方公布的 SHA-256 摘要，共 64 个十六进制字符。只有在 `shasum` 报告 `OK` 后才可继续。

```zsh
export CALIVENE_WINDOWS_ISO="$CALIVENE_WINDOWS_VM_ROOT/downloads/iso/Windows11_Arm64.iso"
read -r 'CALIVENE_WINDOWS_ISO_CHECKSUM?Official SHA-256 > '
export CALIVENE_WINDOWS_ISO_CHECKSUM
printf '%s  %s\n' "$CALIVENE_WINDOWS_ISO_CHECKSUM" "$CALIVENE_WINDOWS_ISO" | shasum -a 256 -c -
```

脚本也接受 JSON 中的 `iso_path` 和 `iso_sha256`，或 ISO 旁的 `.sha256` 文件。脚本可以读取纯摘要或带 `sha256:` 前缀的摘要。没有显式指定路径时，优先使用 `Windows11_Arm64.iso`。若该文件不存在，且目录中只有一个名称不含 `autounattend` 的 `.iso` 文件，脚本就使用它。正式构建需要提供源文件摘要，但默认传给 Packer 的是**重新制作的 ISO 自身的摘要**。因此必须在重新制作前单独验证源文件。

### 使用终端封装脚本

[run_packer_build.zsh](run_packer_build.zsh) 和 [validate_offline.zsh](validate_offline.zsh) 都会直接执行 Python 脚本。即使用 `zsh` 启动，Python 脚本本身也需要执行权限。如缺少权限，可用 `chmod u+x tools/vmware_windows/calivene_vmware_windows_env.py` 修改本地文件权限。下文直接调用 Python 的方式无需更改权限。

```zsh
zsh tools/vmware_windows/run_packer_build.zsh --preflight-only
```

预检会在 `logs/` 下写入日志，检查 ISO 路径、所需的可执行文件、`packer/output` 目录，以及 `/` 和存储卷上的可用空间。它不会验证摘要、重新制作 ISO 或启动虚拟机。由于封装脚本共用进程号文件和停止标记，同一存储根目录下每次只能运行一个实例。重新构建前，请将已有镜像包以及非空的输出目录另行存档。

预检通过后，执行下列命令构建并导入新镜像包。如果只想制作 ISO，将 `--add-box` 换成 `--prepare-only`。

```zsh
zsh tools/vmware_windows/run_packer_build.zsh --add-box
```

封装脚本会初始化 Packer，默认重新制作无人值守安装 ISO，显示虚拟机控制台，并使用 `--on-error abort`。它每 300 秒检查一次磁盘空间。任一卷的可用空间低于 100 GiB 时，会尝试停止当前子进程。`CALIVENE_WINDOWS_MIN_FREE_GB` 只调整封装脚本的阈值，Python 构建步骤仍要求存储卷至少有 100 GiB 可用空间。只有在源文件、凭据、驱动和安装脚本均未改变时，才可使用 `--no-force-prepare-iso`。

### 直接使用 Python 脚本

这种方式不提供封装脚本的日志记录和磁盘监控功能。请使用未被占用的输出路径。`packer-build --validate` 可以使用占位摘要，也会写入无人值守安装应答文件，不能据此判断源 ISO 是否有效。`prepare-iso` 默认复用已有介质。先确认会覆盖哪些暂存文件，再决定是否用 `prepare-iso --force` 重新制作。

```zsh
calivene_vm packer-init &&
  calivene_vm packer-build --validate &&
  calivene_vm prepare-iso &&
  calivene_vm packer-build --gui --on-error abort &&
  calivene_vm vagrant-box-add --box-file "$CALIVENE_WINDOWS_VM_ROOT/packer/boxes/calivene-windows11-arm64.box"
```

两种方式都会将重新制作的 `*.calivene-autounattend-uefi.iso` 放在存储根目录下的 `downloads/iso/` 中。默认的 Vagrant 镜像包名称为 `calivene/windows11-arm64`。如需保留可用的旧镜像包，可用 `CALIVENE_WINDOWS_VAGRANT_BOX` 指定新名称。基础镜像包应保持不变。需要长期保留的改动应写入模板或[工具链安装脚本](provision/install-calivene-toolchain.ps1)。安装脚本需要 `winget`，会尝试安装带 ARM64 C++ 支持的 Visual Studio 2022 Build Tools、Git、CMake、Ninja 和稳定版 Rust，缺少 Flutter 时会下载 Flutter 3.50.0。请在来宾系统中确认自带的 Dart 版本。

## 在工作树对应的虚拟机中运行测试

沿用导入镜像包时的存储根目录、镜像包名称和凭据。脚本根据 Git 工作树的绝对路径确定虚拟机标识，并将 [Vagrantfile](Vagrantfile) 复制到对应的项目目录。使用 Fusion 26 时，除非专门测试无界面启动，否则建议保留图形界面。

```zsh
calivene_vm info
calivene_vm start
calivene_vm exec -- powershell -NoProfile -Command 'flutter doctor -v'
calivene_vm exec -- powershell -NoProfile -Command 'dart --version'
```

**上传前请检查宿主机上的整个工作树。** 脚本只排除路径中包含 `.git`、`.dart_tool`、`.idea`、`.vscode`、`build` 或 `target` 这些独立路径段的文件。其余文件都会打包，包括未跟踪和被 Git 忽略的文件。请检查符号链接，确保压缩包不含敏感文件，并确认所需的子模块已就绪。每次上传时，[解压脚本](provision/expand-uploaded-worktree.ps1)都会删除并重建 `C:\calivene\worktree`，请先保存仅存在于虚拟机中的改动。宿主机上会保留 `shared/<digest>/worktree-upload.zip`。

```zsh
calivene_vm upload &&
  calivene_vm test-flutter-windows --package examples/flutter_via_create
```

辅助脚本在来宾系统的工作树中调用 `test-flutter-native`，传入 `--device-id windows`。请从 Flutter 输出中确认[集成测试](../../examples/flutter_via_create/integration_test/simple_test.dart)确实通过。如果 PowerShell 无法识别省略扩展名的启动脚本，或测试需要交互式桌面，请在 Windows 桌面中打开 PowerShell，明确指定批处理文件。

```powershell
Set-Location C:\calivene\worktree
.\calivene_dev.bat test-flutter-native --package examples/flutter_via_create --flutter-test-args '--device-id windows'
```

测试结束后，回到 Mac 上执行 `calivene_vm stop`。`calivene_vm destroy` 会删除当前工作树对应的虚拟机及其内部的本地改动。如需执行，请先用 `calivene_vm info` 核对目标。

## 排查故障

- **启动被取消或虚拟机自行关机。** 完成 Fusion 的首次启动配置。运行 `"/Applications/VMware Fusion.app/Contents/Library/vmrun" -T fusion list` 和 `launchctl print system/com.vagrant.vagrant-vmware-utility` 检查服务，再通过图形界面查看是否有待处理的提示。
- **安装停滞。** 保留模板中的 NVMe 磁盘和 `pvscsi` 设置。检查 UEFI 光驱启动顺序、注入的 `vmxnet3` 驱动和 NAT 实际分配的地址。若来宾系统地址与 `172.16.0.128` 不同，请设置 `CALIVENE_WINDOWS_PACKER_WINRM_HOST`（`packer_winrm_host`）。如果 WinRM 返回 HTTP 502，请检查代理绕过设置。
- **脚本回归。** `zsh tools/vmware_windows/validate_offline.zsh` 会运行 Python 编译和自测、zsh 语法检查以及 `git diff --check`。相关工具可用时，还会检查 Ruby 语法、Packer 格式和网站侧边栏脚本。此过程可能写入 Python 字节码和临时文件。实际运行虚拟机时，请按[手动测试方案](../manual_tests/calivene-local-vmware-windows-dev-env.md)记录结果，并隐去凭据和私有路径。
