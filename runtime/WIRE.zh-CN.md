# Calivene 传输格式约定

[English](WIRE.md)

`calivene::wire` 提供载荷编解码与时间转换功能。关闭 `calivene` 的默认 feature 后，`calivene::wire`、`calivene::nextjson` 和 `calivene::tzcraft` 仍可用于 `no_std` 与 `alloc` 环境，最低要求为 Rust 1.88。拥有所有权的字段、带转义的 JSON 字符串和编码临时存储仍可能需要分配器。

## 载荷限制

`BinaryCodec` 使用 RustBinary 带标签格式。根据消息类型设置字节数、集合长度、嵌套深度、值数量和解码工作量上限。可用 `encoded_len` 计算调用方所需的缓冲区长度，用 `probe` 在解码前验证完整数据帧。

`JsonCodec` 在编码和解码时限制文档字节数，解码时还会检查嵌套深度。空白字符计入字节数。借用结果的生命周期不能超过输入缓冲区。两种编解码器在编码失败时均可能保留部分输出，调用方应丢弃这些数据。

## 时间精度

`TimeUnit` 将 Tzcraft 类型转换为有符号整数。原生平台的 CST、DCO 及所有平台的 SSE 使用微秒，Web 的 CST 和 DCO 使用毫秒。时间戳向下取整到协议精度，Unix 纪元之前的时刻遵循同一规则。时间间隔向零截断。日历时间按 UTC 解释，日期对应 UTC 零时。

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

使用同版本 CLI 重新生成 Rust 和 Dart 绑定，再重新构建应用。已有应用可以同时使用 `serde_json::Value` 与 `calivene::nextjson::Value`，以及 `chrono::DateTime<chrono::Utc>` 与 `calivene::tzcraft::Ticks`。应用须以标准 crate 名称声明所需的 `serde_json` 和 `chrono` 依赖。导入 `chrono::Utc` 后也可使用 `chrono::DateTime<Utc>`。未限定路径的 `Value`、`DateTime` 及其他时区不会触发这些转换。JSON `null` 和可选 JSON 值缺失均映射到 Dart `null`。

RustSec 在 [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) 中将 `chrono` 标记为停止维护。此映射用于迁移现有接口，应用须单独审计自身锁文件。生成的 Rust 代码在 SSE 路径中使用 `DateTime::from_timestamp_micros`，在 CST 路径中使用 `DateTime::from_timestamp`。新接口可使用 `calivene::tzcraft::Ticks` 表示 UTC 时刻，无需引入 `chrono`。

性能测量时先验证返回数据的全部字节，再预热桥接层并分别测量同步和异步调用。报告每批调用次数、独立进程数、编译器版本与目标平台，分别记录视图长度和底层存储大小。仅测解码会排除传输和调度开销。

## 验证

安装目标平台后，在工作区根目录执行以下命令。

```sh
cargo test --locked --no-default-features --lib
cargo +1.88.0 check --locked --no-default-features --target thumbv6m-none-eabi
```
