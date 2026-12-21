# 使用 Tart 测试 Calivene 的 macOS 和 iOS 支持

[English](README.md) · [贡献者工具](../README.zh-CN.md)

在 Apple 芯片 Mac 上使用 Tart 和 Packer 准备可复用的 macOS 虚拟机。先构建候选镜像，克隆一台临时虚拟机进行验证，通过后再将候选镜像用作基础镜像。基础虚拟机应保持关机状态，避免直接修改。每个工作树分别克隆一台虚拟机用于开发和测试。

## 检查宿主机和源镜像

从仓库根目录开始。后续宿主机命令都在 Packer 目录中运行，以便正确定位环境配置脚本。

```bash
cd tools/tart_macos/packer
tart list
df -h .
packer fmt -check .
packer init .
```

[模板](packer/calivene-tart-base.pkr.hcl)要求 Tart 插件版本 `>= 1.20.0`，为虚拟机分配 4 个 CPU、16 GB 内存和 140 GB 虚拟磁盘。`packer init` 会下载插件。请检查 Tart 实际存储卷上的剩余空间。APFS 克隆最初会共享数据块，后续的缓存、模拟器数据和构建产物则会各自占用空间。`du` 可能重复计算共享数据，建议用 `df` 查看可用空间。

- 选择来源可信、带明确版本的 OCI 镜像，记录镜像摘要和配置脚本的版本。标签指向的镜像可能变化。本文示例使用 `ghcr.io/cirruslabs/macos-sonoma-xcode:16.1`。
- 模板使用镜像中 `admin` 账户的默认 SSH 凭据。请将虚拟机置于隔离网络中。[环境配置脚本](packer/scripts/provision-calivene-tart-base.sh)需要 sudo 权限、Xcode、`xcrun`、Git、curl、Python 3，以及已检出到 `~/flutter` 的 Flutter Git 仓库。如果还没有安装 CocoaPods，脚本还需要 Homebrew。脚本会接受 Xcode 许可协议并完成首次启动配置。
- 脚本会切换到 Flutter 3.50.0，安装 Rust 1.93.1，为指定版本和稳定版工具链添加两个 iOS 模拟器目标，预缓存 iOS 和 macOS 构建资源，并关闭 Spotlight 索引。调整版本时，请核对 [CI](../../.github/workflows/ci.yaml) 和[开发容器](../../.devcontainer/Dockerfile)的配置。添加编译目标时，脚本要求 `stable-aarch64-apple-darwin` 工具链可用。

## 构建候选镜像

先用 `tart list` 检查名称是否冲突。`target_vm` 默认为 `calivene-tart-base-candidate`。如有重名，可用 `-var 'target_vm=…'` 指定未占用的名称，并相应替换后续命令中的名称。下面两种镜像来源**任选一种**。

### 从 GHCR 直接下载

通过 HTTPS 下载时，需要同时覆盖本地镜像仓库的两项默认设置。

```bash
packer validate -var 'source_vm=ghcr.io/cirruslabs/macos-sonoma-xcode:16.1' -var 'allow_insecure=false' . &&
  packer build -var 'source_vm=ghcr.io/cirruslabs/macos-sonoma-xcode:16.1' -var 'allow_insecure=false' .
```

Tart 在宿主机上拉取 `source_vm`。Packer 的可选变量 `host_proxy_url` 仅影响**虚拟机内部**的下载。可以直连时留空。如果需要代理，请将 `GUEST_PROXY_URL` 设为虚拟机能访问的代理地址，在命令末尾的 `.` 前加上 `-var "host_proxy_url=$GUEST_PROXY_URL"`。请将代理的访问范围限制在虚拟机网络内，并先在现有虚拟机中验证连通性。虚拟机中的回环地址指向虚拟机自身。

### 可选的本地 OCI 镜像仓库

如果宿主机直接拉取镜像不稳定，可以用 Docker 和 `crane` 先把镜像复制到本地。请为仓库数据卷预留空间，确认容器名和端口未被占用。HTTP 服务仅绑定到回环地址。如果宿主机下载需要代理，请为 `crane` 配置代理，并让访问本地仓库的请求绕过代理。

```bash
docker run -d --rm --name calivene-tart-registry \
  -p 127.0.0.1:5000:5000 -v calivene-tart-registry:/var/lib/registry registry:2
curl --noproxy 127.0.0.1 -fsS http://127.0.0.1:5000/v2/
```

确认仓库响应后，再复制镜像，并将两端的摘要与可信来源提供的摘要核对。任一查询失败或摘要不一致时，请停止操作。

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

模板默认使用这个本地仓库，配置为 `allow_insecure=true`。只有访问本地 HTTP 仓库时才应启用此选项。

```bash
packer validate . && packer build .
```

构建结束后，运行 `docker stop calivene-tart-registry` 即可停止示例仓库，具名数据卷会保留。

## 在临时克隆中验证

在宿主机上确认候选虚拟机已经关机，且验证用的名称未被占用。`tart run` 会在前台运行并打开虚拟机窗口。

```bash
tart list
tart clone calivene-tart-base-candidate calivene-tart-probe && tart run calivene-tart-probe
```

在**验证用虚拟机内**打开终端，核对工具版本是否与构建配置一致。两份编译目标列表中都应包含 `aarch64-apple-ios-sim` 和 `x86_64-apple-ios`。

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

配置脚本不会安装特定版本的模拟器运行时。进行 iOS 测试前，请确认 Xcode 支持所需的 SDK，且有合适的模拟器可用。如果验证失败，请修改模板或配置脚本，重新构建候选镜像，避免手动修补基础虚拟机。

## 启用并使用基础镜像

关闭验证用虚拟机，或在宿主机的另一个终端运行 `tart stop calivene-tart-probe`。确认名称并保存所需结果后，才可用 `tart delete calivene-tart-probe` 删除这台临时虚拟机。

验证通过后，在宿主机上将已关机的候选虚拟机克隆为基础虚拟机。如果已有 `calivene-tart-base`，请保留它以便回退，并将 `base` 改为带版本号的新名称。

```bash
base=calivene-tart-base
tart clone calivene-tart-base-candidate "$base"
```

为每个工作树创建虚拟机时，请使用已验证的基础虚拟机名称，并为新虚拟机选择未占用的名称。如果已有准备好的基础虚拟机，可从这一步开始，将 `base` 设为它的名称。

```bash
tart clone "${base:-calivene-tart-base}" calivene-tart-worktree-1 &&
  tart run calivene-tart-worktree-1
```

请在工作树对应的虚拟机中单独检出 Calivene。Packer 不会传输源码。在虚拟机内的仓库根目录运行 [macOS 集成测试](../../examples/flutter_via_create/integration_test/simple_test.dart)，或使用[模拟器查询脚本](../find_ios_simulator_udid.py)选择已安装的设备进行 iOS 测试。

```bash
bash ./calivene_dev test-flutter-native --package examples/flutter_via_create --flutter-test-args '--device-id macos'
```

iOS 测试请换成可用的模拟器标签，并在测试前确认所选的运行时版本。

```bash
udid=$(python3 tools/find_ios_simulator_udid.py 'iPhone 16 Pro Simulator (18.1)') &&
  xcrun simctl bootstatus "$udid" -b &&
  bash ./calivene_dev test-flutter-native --package examples/flutter_via_create --flutter-test-args "--device-id $udid"
```

预期结果和需要记录的信息见[手动测试方案](../manual_tests/calivene-local-tart-apple-dev-env.md)。该方案提到的虚拟机管理脚本未随仓库提供，本文直接使用 Tart。
