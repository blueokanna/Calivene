# Calivene 贡献者工具

[English](README.md) · [Calivene](../README.zh-CN.md)

从仓库根目录开始操作。对外发布的 Dart/Flutter 运行时和 Native Assets 钩子位于 [`dart/`](../dart/)。原 `calivene_utils` 的构建与浏览器测试工具已合并到 [`tools/dev/`](dev/)。CargoKit 的配置解析器由 [`tools/calivene_config/`](calivene_config/) 构建和同步。

## 运行内部命令行工具

[Dart 包](dev/pubspec.yaml)名为 `calivene_internal`，仅供仓库内部使用，要求 Dart `^3.13.0`。[CI](../.github/workflows/ci.yaml) 使用 Dart 3.14.0。如果使用 Flutter 自带的 Dart，请先用 `dart --version` 确认版本。

使用 [Bash 启动脚本](../calivene_dev)时，系统需要支持 `readlink -f`。第二条命令会打印一个 Ubuntu CI 任务的执行计划，不会触发工作流。

```bash
./calivene_dev --help
./calivene_dev plan-ci --filter 'test_dart_native[image=ubuntu-24.04,package=tools--dev]'
```

在 Windows 上，用 PowerShell 调用[批处理脚本](../calivene_dev.bat)。

```powershell
.\calivene_dev.bat --help
.\calivene_dev.bat plan-ci --filter 'test_dart_native[image=ubuntu-24.04,package=tools--dev]'
```

两个脚本都会切换到 `tools/dev`。如果包配置缺失，或其中的依赖绝对路径失效，Bash 脚本会运行 `dart pub get`。也可以进入包目录，手动获取依赖、直接运行[入口程序](dev/bin/calivene_dev.dart)，然后只运行 CI 筛选逻辑的测试。

```sh
cd tools/dev
dart pub get
dart run bin/calivene_dev.dart --help
dart test test/ci_plan_test.dart -n 'CI filter planning'
```

[测试指南](dev/test/README.zh-CN.md)介绍了测试发现规则、测试数据和单独运行的集成测试。运行代码生成、自动修复或发布命令前，请先查看[命令实现](dev/lib/src/makefile_dart/)。这些命令可能改写工作区文件、提交或推送代码，甚至发布软件包。

运行 `./calivene_dev lint-dart` 可检查格式、静态分析和包质量。格式检查读取 Git 已跟踪及可加入版本控制的 Dart 文件，包括已提交的生成绑定。只有使用 `--fix` 才会写入格式化结果并应用分析器修复。包评分固定 Pana 和独立 dartdoc 的版本，以支持 Pana 使用的 HTML 清理与输出大小限制参数。

## CI 开发镜像

符合触发条件的推送和拉取请求会运行 [Docker 工作流](../.github/workflows/publish_dev_docker.yaml)，构建 AMD64 和 ARM64 镜像并进行冒烟测试，无需 Docker Hub 凭据。要发布镜像，请配置 `DOCKERHUB_USERNAME` 和 `DOCKERHUB_TOKEN` 两个 Actions 密钥，再从 `main` 的最新提交手动运行工作流并勾选 `publish`。

## 发布后验证

[Post-Release](../.github/workflows/post_release.yaml) 每天在 UTC 03:17（北京时间 11:17）运行。在 **Actions → Post-Release → Run workflow** 中选择 `main`，填写 `1.0.0` 或 `v1.0.0` 即可复验指定版本。留空时检查最新稳定版，以及比它更新的预发布版。工作流会核对 crates.io 和 pub.dev 上的同版发布记录，排除已撤回的版本。

每个任务在临时目录安装生成器，创建 Flutter 应用，添加 Rust 函数，重新生成绑定，再运行桌面集成测试。测试还会核对两份锁文件中的依赖来源和版本。CargoKit 覆盖 Linux、Windows 和 Intel macOS，Native Assets 覆盖 Linux 和 Windows。在仓库根目录运行以下命令可查看测试矩阵并复现单项检查。

```sh
./calivene_dev post-release-plan
./calivene_dev post-release-mimic-quickstart --codegen-install-mode cargo-install --release-channel stable --release-version 1.0.0 --integration-backend cargokit
```

[Release](../.github/workflows/release.yaml) 构建 Rust 命令行工具。手动运行时将 `publish_tag` 留空，构建产物只保存在 Actions。每个运行器都会重新下载压缩包，校验 SHA-256 并解包检查可执行文件。原生构建还会运行解包后的 CLI，核对其版本与 `Cargo.toml` 是否一致。

先分别发布 Rust 和 Dart 包，再发布对应的 GitHub Release。发布 GitHub Release 或手动指定已发布的 `vX.Y.Z` 标签时，工作流会上传二进制压缩包及 SHA-256 校验文件，再调用 Post-Release 复验同一版本。存在对应的 GitHub Release 时会增加 `cargo binstall` 安装测试。勾选 `require_binaries` 可要求在缺少 GitHub Release 时直接报错。

**No Response** 检查带 `await response` 标签且连续 21 天没有活动的议题。作者回复后，**Remove labels** 会移除该标签。**Close stale issues and PRs** 在 60 天没有活动后发出提醒，再过 7 天仍无活动便关闭。带 `pinned`、`security`、`await response` 标签的条目和草稿 PR 豁免。手动运行清理任务时默认启用 `dry_run` 预览。

## Android CI 依赖解析

Android CI 构建和模拟器测试共用 [Gradle 重试脚本](../.github/scripts/retry-android-build.sh)。Maven Central 返回 HTTP 429 后，下一次构建会通过 Google 托管的镜像解析插件类路径和已声明的 Central 仓库，覆盖 Flutter 的 Gradle 包含构建。脚本退出时清理临时 Gradle 配置，并保留构建的最终退出状态。

## Web 构建与浏览器测试

[CI](../.github/workflows/ci.yaml) 构建网站后会检查首页、Flutter 演示页和 v1 手册。`main` 分支的运行页面提供 `github-pages` 产物下载。在 **Settings → Pages → Source** 选择 **GitHub Actions** 启用 Pages 后，CI 还会部署这份产物。配置检查或部署出错时，工作流会报告失败。

在仓库根目录执行 `build-flutter --target web` 可将 Dart 编译为 JavaScript，使用 `--target web-wasm` 则编译为 Wasm。两种目标均先构建 Rust Wasm 资源，再构建 Flutter 应用。对于插件示例，Rust 资源在插件目录构建，Flutter 则构建插件的示例应用。

```sh
./calivene_dev build-flutter --target web --package examples/flutter_via_create
./calivene_dev build-flutter --target web-wasm --package examples/flutter_package_native_assets/example
./calivene_dev serve-web --web-root "$PWD/examples/flutter_via_create/build/web"
./calivene_dev test-dart-web --package examples/dart_minimal --wasm
```

请向 `serve-web` 传入绝对路径。服务器会发送跨源隔离响应头，使浏览器能够共享 Wasm 内存。使用其他服务器时，请设置 `Cross-Origin-Opener-Policy: same-origin` 与 `Cross-Origin-Embedder-Policy: require-corp`。

浏览器测试需要 `wasm-pack`、Chrome 和 Rust nightly，并为该工具链安装 `rust-src` 与 `wasm32-unknown-unknown` 目标。[Web 构建命令](../dart/lib/src/cli/build_web/executor.dart) 优先使用 `--wasm-pack-rustup-toolchain`，其次读取 `CALIVENE_WASM_TOOLCHAIN`，默认使用 `nightly`。可将 `PUPPETEER_EXECUTABLE_PATH` 设为本机 Chrome 可执行文件的路径。测试示例使用的接口位于 `package:calivene_internal/build.dart` 和 `package:calivene_internal/web_test.dart`。[最小浏览器测试](../examples/dart_minimal/README.zh-CN.md#浏览器测试) · [变更记录](../CHANGELOG.md)

## 配置编解码

生成器与 [Dart 构建工具](calivene_config/lib/calivene_config.dart) 均使用 NextJson 0.1.6。[Wasm 模块](calivene_config/rust/src/lib.rs) 与生成器共用 [YAML 布局处理逻辑](../codegen/src/library/utils/project_yaml.rs)。Dart 接口要求文档根节点为映射，UTF-8 输入上限为 4 MiB，Wasm 线性内存上限为 64 MiB。YAML 文件应只包含一份文档，多行文本请使用显式块标量。该模块只在构建机上运行。

在仓库根目录执行 `dart tools/calivene_config/rebuild.dart --check`，可逐字节比对分发文件与本地配置包。修改 Rust 适配层、共享 YAML 逻辑或依赖后，使用 Rust 1.88.0 和 `wasm32-unknown-unknown` 目标重新构建并同步模块。

```sh
dart tools/calivene_config/rebuild.dart
dart tools/calivene_config/rebuild.dart --check
```

## 按平台选择检查项

在对应的主机上，从仓库根目录分别运行下列示例。

| 任务 | 命令和前提条件 |
| --- | --- |
| 查询 [iOS 模拟器 UDID](find_ios_simulator_udid.py) | 在装有 Xcode 和 Python 3.9 或更高版本的 macOS 上运行 `python3 tools/find_ios_simulator_udid.py 'iPhone 17 Pro Max Simulator (26.5)'`。请换成本机已有的设备名称。 |
| 检查 [Tart macOS 模板](tart_macos/README.zh-CN.md) | 在装有 Packer 的 Apple 芯片 Mac 上运行 `packer fmt -check tools/tart_macos/packer` 检查模板格式。[环境配置脚本](tart_macos/packer/scripts/provision-calivene-tart-base.sh)在虚拟机内运行。 |
| 检查 [VMware Windows 测试环境](vmware_windows/README.zh-CN.md)的宿主机 | 在 macOS 上运行 `python3 tools/vmware_windows/calivene_vmware_windows_env.py check-host`，确认能找到 Fusion 的 `vmrun`、Vagrant 和 Packer。[构建脚本](vmware_windows/run_packer_build.zsh)还有其他运行条件。 |
| 运行 [NixOS 冒烟测试](nixos/flutter_quickstart_smoke.nix) | 在配置好 Nix、`<nixpkgs>` 和 KVM 的 x86-64 Linux 上，先到[示例目录](../examples/flutter_via_create/)运行 `flutter build linux --debug`，再回到仓库根目录运行 `nix-build tools/nixos/flutter_quickstart_smoke.nix --no-out-link`。虚拟机会用 OCR 检查界面上的问候语。 |

模拟器脚本还支持在设备标签后加上 `--simctl-json PATH`，读取事先保存的 `xcrun simctl list devices available -j` 输出。如果指定的运行时不可用，脚本会发出警告，改用包含同名设备的最新运行时。最终必须恰好匹配一台设备，标准输出中只有 UDID。

Apple 平台的快速入门测试使用 Xcode 和 macOS Vision，通过截图核对界面上的问候语。在装有 Flutter 和 Xcode 的 Mac 上，从仓库根目录运行以下命令。设备名称须与 Xcode 中已安装的模拟器一致。

```sh
udid=$(python3 tools/find_ios_simulator_udid.py 'iPhone 17 Pro Max Simulator (26.5)')
xcrun simctl bootstatus "$udid" -b
./calivene_dev test-flutter-quickstart-smoke --package examples--flutter_via_create --target ios --device-id "$udid"
```

Flutter 日志、截图和识别文本会写入 `examples/flutter_via_create/target/quickstart_smoke/`。

[手动测试方案](manual_tests/)列出了检查步骤和需要记录的结果。部分方案依赖仓库之外的本地工具，虚拟机命令请以本页链接的指南为准。[LSan](dart_lsan_cst.supp)、[纯 Dart 的 TSan](dart_tsan_pure.supp)、[PDE 的 TSan](dart_tsan_pde.supp) 和 [Valgrind](dart_valgrind.supp) 文件供对应的测试工具读取，用来抑制已知的诊断信息。
