// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `dropping.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

#![allow(clippy::new_without_default)]

use crate::calivene_generated::StreamSink;
use lazy_static::lazy_static;
use std::sync::atomic::{AtomicI32, Ordering};

lazy_static! {
    pub(crate) static ref DROP_COUNT: AtomicI32 = AtomicI32::new(0);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct DroppableTwinSse {
    sink: Option<StreamSink<i32, calivene::SseCodec>>,
}

impl Drop for DroppableTwinSse {
    fn drop(&mut self) {
        DROP_COUNT.fetch_add(1, Ordering::SeqCst);
    }
}

impl DroppableTwinSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn new_twin_sse() -> DroppableTwinSse {
        Self { sink: None }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn simple_method_twin_sse(&self) {}

    // #1723
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn create_stream_twin_sse(&mut self, sink: StreamSink<i32, calivene::SseCodec>) {
        self.sink = Some(sink);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn get_drop_count_twin_sse() -> i32 {
        DROP_COUNT.load(Ordering::SeqCst)
    }
}
