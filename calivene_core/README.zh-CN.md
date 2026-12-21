# Calivene 可移植核心

[English](README.md)

`calivene::wire` 提供载荷编解码与时间转换功能。关闭 `calivene` 的默认 feature 后，`calivene::wire`、`calivene::nextjson` 和 `calivene::tzcraft` 仍可用于 `no_std` 与 `alloc` 环境，最低要求为 Rust 1.88。拥有所有权的字段、带转义的 JSON 字符串和编码临时存储仍可能需要分配器。

## 载荷限制

`BinaryCodec` 使用 RustBinary 带标签格式。根据消息类型设置字节数、集合长度、嵌套深度、值数量和解码工作量上限。可用 `encoded_len` 计算调用方所需的缓冲区长度，用 `probe` 在解码前验证完整数据帧。

`JsonCodec` 在编码和解码时限制文档字节数，解码时还会检查嵌套深度。空白字符计入字节数。借用结果的生命周期不能超过输入缓冲区。两种编解码器在编码失败时均可能保留部分输出，调用方应丢弃这些数据。

## 时间精度

`TimeUnit` 将 Tzcraft 类型转换为有符号整数。原生平台的 CST、DCO 及所有平台的 SSE 使用微秒，Web 的 CST 和 DCO 使用毫秒。时间戳向下取整到协议精度，Unix 纪元之前的时刻遵循同一规则。时间间隔向零截断。日历时间按 UTC 解释，日期对应 UTC 零时。

## 验证

安装目标平台后，在工作区根目录执行以下命令。

```sh
cargo test --locked --no-default-features --lib
cargo +1.88.0 check --locked --no-default-features --target thumbv6m-none-eabi
```
