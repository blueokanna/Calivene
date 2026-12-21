// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `stream.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "sync sse"]}

use crate::calivene_generated::StreamSink;
use crate::calivene_generated::CALIVENE_HANDLER;
use anyhow::anyhow;
use calivene::for_generated::BaseThreadPool;
use calivene::transfer;

#[cfg_attr(calivene_expand, allow(reason = "calivene: stream_dart_await"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_stream_return_error_twin_rust_async_sse(
    _sink: StreamSink<String, calivene::SseCodec>,
) -> anyhow::Result<()> {
    Err(anyhow!("deliberate error"))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: stream_dart_await"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_stream_return_panic_twin_rust_async_sse(
    _sink: StreamSink<String, calivene::SseCodec>,
) -> anyhow::Result<()> {
    panic!("deliberate panic")
}

#[allow(unused_variables)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_stream_sink_arg_position_twin_rust_async_sse(
    a: u32,
    b: u32,
    c: StreamSink<u32, calivene::SseCodec>,
) {
}

pub struct MyStreamEntryTwinRustAsyncSse {
    pub hello: String,
}

// TODO #11193
// upstream issue #398 reports a compile error like this
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn handle_stream_of_struct_twin_rust_async_sse(
    _sink: StreamSink<MyStreamEntryTwinRustAsyncSse, calivene::SseCodec>,
) {
    // Ok(())
}

#[derive(Debug, Clone)]
pub struct LogTwinRustAsyncSse {
    pub key: u32,
    pub value: u32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn handle_stream_sink_at_1_twin_rust_async_sse(
    key: u32,
    max: u32,
    sink: StreamSink<LogTwinRustAsyncSse, calivene::SseCodec>,
) {
    (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| { handle_stream_inner(key, max, sink) }));
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn handle_stream_sink_at_2_twin_rust_async_sse(
    key: u32,
    sink: StreamSink<LogTwinRustAsyncSse, calivene::SseCodec>,
    max: u32,
) {
    (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| { handle_stream_inner(key, max, sink) }));
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn handle_stream_sink_at_3_twin_rust_async_sse(
    sink: StreamSink<LogTwinRustAsyncSse, calivene::SseCodec>,
    key: u32,
    max: u32,
) {
    (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| { handle_stream_inner(key, max, sink) }));
}

fn handle_stream_inner(
    key: u32,
    max: u32,
    sink: StreamSink<LogTwinRustAsyncSse, calivene::SseCodec>,
) {
    for i in 0..max {
        sink.add(LogTwinRustAsyncSse { key, value: i }).unwrap();
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn stream_sink_fixed_sized_primitive_array_twin_rust_async_sse(
    sink: StreamSink<[u8; 2], calivene::SseCodec>,
) {
    sink.add([1, 2]).unwrap();
    sink.add([3, 4]).unwrap();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn stream_sink_inside_vec_twin_rust_async_sse(
    arg: Vec<StreamSink<i32, calivene::SseCodec>>,
) {
    for sink in arg {
        sink.add(100).unwrap();
        sink.add(200).unwrap();
    }
}

pub struct MyStructContainingStreamSinkTwinRustAsyncSse {
    pub a: i32,
    pub b: StreamSink<i32, calivene::SseCodec>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn stream_sink_inside_struct_twin_rust_async_sse(
    arg: MyStructContainingStreamSinkTwinRustAsyncSse,
) {
    arg.b.add(arg.a).unwrap();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_stream_add_value_and_error_twin_rust_async_sse(
    sink: StreamSink<i32, calivene::SseCodec>,
) {
    (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| {
        sink.add(100).unwrap();
        sink.add(200).unwrap();
        sink.add_error(anyhow!("deliberate error")).unwrap();
    }));
}
