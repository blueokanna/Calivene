// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `stream_misc.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sync sse", "rustAsync sse"]}

use crate::calivene_generated::StreamSink;
use crate::calivene_generated::CALIVENE_HANDLER;
use calivene::for_generated::BaseThreadPool;
use calivene::transfer;
use log::info;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

// Do not test this on web+async, since atomic is not allowed there
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_stream_realistic_twin_sse(sink: StreamSink<String, calivene::SseCodec>, arg: String) {
    info!("handle_stream_realistic arg={}", arg);

    let cnt = Arc::new(AtomicI32::new(0));

    // just to show that, you can send data to sink even in other threads
    let cnt2 = cnt.clone();
    let sink2 = sink.clone();
    (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| {
        for i in 0..5 {
            let old_cnt = cnt2.fetch_add(1, Ordering::SeqCst);
            let msg = format!("(thread=child, i={i}, old_cnt={old_cnt})");
            info!("send data to sink msg={msg}");
            sink2.add(msg).unwrap();
            sleep(Duration::from_millis(100));
        }
    }));

    for i in 0..5 {
        let old_cnt = cnt.fetch_add(1, Ordering::SeqCst);
        let msg = format!("(thread=normal, i={i}, old_cnt={old_cnt})");
        info!("send data to sink msg={msg}");
        sink.add(msg).unwrap();
        sleep(Duration::from_millis(50));
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: stream_dart_await"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn stream_sink_dart_async_twin_sse(sink: StreamSink<i32, calivene::SseCodec>) {
    sink.add(100).unwrap()
}
