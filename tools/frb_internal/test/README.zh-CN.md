# Calivene 内部工具测试

[English](README.md) · [贡献者工具](../../README.zh-CN.md)

这些 Dart 测试覆盖 [Calivene 维护工具](../bin/calivene_internal.dart)中的 CI 任务规划、示例工程准备和工具输出解析等逻辑。测试通过后，仍需在目标平台验证应用能否构建和运行。

## 运行包内测试

请使用完整的仓库副本。[包清单](../pubspec.yaml)要求 Dart `^3.13.0`，并通过本地路径依赖 [Calivene](../../../frb_dart/)。从仓库根目录开始，所有 `dart test` 命令都在 `tools/frb_internal` 下运行。测试会从当前目录读取测试数据，并向上两级定位仓库根目录。

```sh
cd tools/frb_internal
dart pub get
dart test
```

`dart test` 默认查找 `test/` 下匹配 `*_test.dart` 的文件。排查失败原因时，可以指定文件，也可以按测试名称的一部分筛选。

```sh
dart test test/ci_plan_test.dart
dart test test/makefile_dart_test.dart -n 'git clean check'
dart test test/ohos_build_test.dart test/ohos_hap_test.dart
```

[Docker 元数据和提交前自动修复测试](src/makefile_dart/)的三个文件以 `test_` 开头，不符合默认的文件名规则，需要显式指定。元数据测试会读取[开发容器的 Dockerfile](../../../.devcontainer/Dockerfile)。自动修复测试会在临时仓库中运行 Git，或模拟容器命令。

```sh
dart test test/src/makefile_dart/test_dev_docker_metadata.dart test/src/makefile_dart/test_precommit_autofix.dart test/src/makefile_dart/test_precommit_autofix_in_dev_container.dart
```

## 定位失败原因

| 范围 | 核对内容 |
| --- | --- |
| [CI 任务规划](ci_plan_test.dart) | 测试统一换行符后，比对[矩阵定义](../lib/src/makefile_dart/ci_plan/full_jobs.dart)中的 `kCiJobs` 和[完整快照](ci_plan_test_snapshot_full.json)。调整矩阵时，请另行核对 [ci.yaml](../../../.github/workflows/ci.yaml)。 |
| [命令行为](makefile_dart_test.dart) | 核对包路径、锁文件、发布检查和快速入门示例的运行状态判断。排查内存泄漏检测时，对照[报告样本](fixtures/cst_lsan_suppressions.txt)和[抑制规则](../../dart_lsan_cst.supp)。 |
| 示例生成 | 核对[生成参数](generate_test.dart)、[Apple 平台工程模板的选择](integrate_apple_scaffold_test.dart)、[比对时排除的文件](integrate_diff_exclusions_test.dart)、[锁文件保留逻辑](integrate_pubspec_locks_test.dart)、[SDK 版本约束](pubspec_normalizer_test.dart)和 [Flutter 工程文件](flutter_upgrade_compatibility_test.dart)。 |
| OHOS | [工程模板处理](integrate_ohos_scaffold_test.dart)、[构建检查](ohos_build_test.dart)、[HAP 检查](ohos_hap_test.dart)和[设备冒烟测试逻辑](ohos_device_smoke_test.dart)使用样本数据。真机验证请参阅[设备检查清单](../../manual_tests/ohos-device-smoke.md)。 |
| 覆盖率 | [报告合并](codecov_preaggregator_test.dart)和[代码行筛选](codecov_transformer_test.dart)分别检查 Rust 覆盖率处理的不同阶段。 |

## 通过仓库脚本运行

在仓库根目录调用 [Bash 脚本](../../../frb_internal)时，可以直接传入包路径。[CI 矩阵](../lib/src/makefile_dart/ci_plan/full_jobs.dart)将这个包写成 `tools--frb_internal`，在 Ubuntu 24.04 上运行对应任务。

```bash
bash ./frb_internal test-dart-native --package tools/frb_internal
```

[测试脚本](../lib/src/makefile_dart/test.dart)会按需获取依赖，然后执行 `dart --enable-vm-service=0 --no-dds run test`。即使没有传入 `--coverage`，它也会创建覆盖率目录。测试成功后，即使没有开启 `--check-clean`，脚本仍可能[规范化多个包的清单和锁文件](../lib/src/makefile_dart/pubspec_normalizer.dart)。只验证局部改动时，建议直接运行 `dart test`。启用 `--coverage` 后，脚本会全局激活 `coverage`，并针对 `frb_dart` 生成 LCOV 报告。

## 单独验证 build_runner 产物保留行为

这项[集成测试](../integration_test/build_runner_preservation_test.dart)仅在非 Windows 平台的 Dart VM 上运行。请准备包含 Cargo 的 Rust 工具链，在 `tools/frb_internal` 下执行命令，并为下载依赖和编译预留时间。

```sh
dart test integration_test/build_runner_preservation_test.dart
```

也可以在仓库根目录运行 `bash ./frb_internal test-build-runner-preservation`。测试会把[测试工程](../integration_test/fixtures/build_runner_preservation/)复制到临时目录，构建 [calivene_codegen](../../../frb_codegen/Cargo.toml)，再分别在有缓存、无缓存和启用构建过滤的情况下生成代码。它会检查其他构建器的已有产物是否保留，以及启用过滤后是否跳过与本次生成无关的缺失产物。
