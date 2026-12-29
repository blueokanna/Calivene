# Calivene 传输格式约定

[English](WIRE.md)

最低支持 Rust 1.89。通过 Cargo 功能选择所需的接口。

| 关闭默认功能后启用的功能 | 可用接口 | 环境要求 |
| --- | --- | --- |
| 无 | Tzcraft 类型、日历运算、`wire::TimeUnit` 时间转换 | `core` |
| `wire-codecs` | `BinaryCodec`、`JsonCodec` 和 NextJson 重导出 | `core` 与 `alloc` |
| `wall-clock` | 原生和浏览器平台的 `wire::utc_now` | 平台时钟与 `std` |
| `runtime` 或 `codegen` | FFI 运行时或生成器，含载荷编解码器 | `std` |

拥有所有权的字段、带转义的 JSON 字符串和临时编码存储可能分配内存。裸机程序通过板载时钟或应用提供的时间构造 `Ticks`。

## 载荷限制

`BinaryCodec` 使用 RustBinary 带标签格式。根据消息类型设置字节数、集合长度、嵌套深度、值数量和解码工作量上限。可用 `encoded_len` 计算调用方所需的缓冲区长度，用 `probe` 在解码前验证完整数据帧。

`JsonCodec` 在编码和解码时限制文档字节数，解码时还会检查嵌套深度。空白字符计入字节数。借用结果的生命周期不能超过输入缓冲区。两种编解码器在编码失败时均可能保留部分输出，调用方应丢弃这些数据。

## 时间精度

`TimeUnit` 在 Tzcraft 类型与有符号整数间转换。原生 CST、DCO 以及所有平台的 SSE 时间戳使用微秒，Web CST 和 DCO 使用毫秒。时间戳向下取整到协议精度，Unix 纪元前同样适用。时间间隔向零截断。日历字段按 UTC 解释，日期对应 UTC 零时。编解码以各自的线精度检查距 Unix 纪元 ±100,000,000 天的闭区间。Dart2JS 的纪元微秒超过 JavaScript 数字的精确整数范围时，SSE 会分别处理毫秒和微秒余数。

UTC 时刻使用 `Ticks`，民用日期时间使用 `CivilDateTime`，日历日期使用 `Date`，有符号时间间隔使用 `Duration`。需要重建 Tzcraft `Zoned` 值的应用应单独传输命名时区标识，Dart `DateTime` 记录时刻。调用要求无符号间隔的系统调度 API 时，可用 `tzcraft::Duration::to_std()` 转换为 `core::time::Duration`。系统壁钟可能被校准，截止时间和耗时统计使用平台单调时钟。

## 1.1.0 生成绑定的行为

下列约定适用于启用 `runtime` 功能的生成绑定。上述可移植编解码器使用独立的资源限额。

| 传输对象 | 行为 |
| --- | --- |
| SSE 数值向量 | 载荷前为本机字节序的 32 位有符号元素计数。固定宽度整数和浮点数采用连续字节布局。所有目标上的 `usize` 与 `isize` 均按每个元素 8 字节传输。 |
| SSE 普通列表 | 单个列表的元素数上限为剩余载荷字节数加 65,536。整条消息的列表元素总数上限为输入字节数加 65,536。Rust 最初为元素预留至多 64 KiB，随后按解码进度扩容。 |
| SSE 类型化字段 | 同步调用复制结果。异步解码会复制未对齐字段。底层分配至少为 64 KiB 时，长度不超过其容量十六分之一的字段也会单独复制。其他对齐字段可共享存储。 |
| Web 有序流 | 每个端口最多跟踪 1,024 个生产者，缓存 4,096 个乱序帧。所有待处理载荷共享 1,048,576 个值和 64 MiB 的额度。每个类型化视图均按完整底层缓冲区计入，字符串按每个 UTF-16 编码单元 2 字节计入。嵌套深度上限为 128。 |

大量不占用传输字节的空记录可能超过解码限额。此时应分批发送，或显式传递记录数。流超限时会报告 `FormatException` 并关闭端口。浏览器事件队列、对象管理开销和暂停订阅产生的积压不计入重排额度。

丢弃等待 Dart 回调的 Rust Future 时，默认处理器会移除对应的待响应记录。已经运行的 Dart 代码仍可能执行完毕。端口拒绝发送时，调用任务会触发传输错误 panic。发送成功也不能保证收到响应，有时限要求的应用应为该 Future 设置超时。

### 迁移与性能测量

生成器会诊断本地类型别名的循环引用。展开别名时，每条路径最多替换 64 次，整个展开过程最多复制 65,536 个类型节点，单棵被复制子树的类型嵌套深度上限为 64。若超出限额，可将深层嵌套的组合类型改为具名结构体。

生成绑定前，将 Rust 公开接口迁移至限定路径的 Tzcraft 类型。导入已有时间戳时，向 `Ticks::from_timestamp` 传入带符号的纪元秒和非负纳秒余数，以保留亚秒精度。关闭默认功能的项目如需 `BinaryCodec`、`JsonCodec` 或 NextJson 重导出，须启用 `wire-codecs`。使用同版本 CLI 重新生成两端绑定后再构建应用。

已有 `serde_json::Value` 接口使用应用声明的 `serde_json`，也可以同时使用 `calivene::nextjson::Value`。JSON `null` 和可选 JSON 值缺失均映射到 Dart `null`。

性能测量时先验证返回数据的全部字节，再预热桥接层并分别测量同步和异步调用。报告每批调用次数、独立进程数、编译器版本与目标平台，分别记录视图长度和底层存储大小。仅测解码会排除传输和调度开销。

## 验证

安装目标平台后，在工作区根目录执行以下命令。

```sh
cargo +1.89.0 test --locked --no-default-features --features wire-codecs --lib
cargo +1.89.0 build --locked --release --target thumbv6m-none-eabi --manifest-path tools/dev/integration_test/fixtures/no_std_time/Cargo.toml
cargo +1.89.0 check --locked --no-default-features --features wire-codecs --target thumbv6m-none-eabi
```
