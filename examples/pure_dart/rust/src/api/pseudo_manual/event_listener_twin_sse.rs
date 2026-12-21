// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `event_listener.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "sync sse"]}

// event listener test

use crate::calivene_generated::StreamSink;
use anyhow::{anyhow, Result};
use lazy_static::lazy_static;
use std::sync::Mutex;

lazy_static! {
    static ref EVENTS: Mutex<Option<StreamSink<EventTwinSse, calivene::SseCodec>>> =
        Default::default();
}

#[cfg_attr(
    calivene_expand,
    allow(reason = r#"calivene: dart_metadata = ("freezed")"#)
)]
#[derive(Clone)]
pub struct EventTwinSse {
    pub address: String,
    pub payload: String,
}

impl EventTwinSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn as_string_twin_sse(&self) -> String {
        format!("{}: {}", self.address, self.payload)
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: stream_dart_await"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn register_event_listener_twin_sse(
    listener: StreamSink<EventTwinSse, calivene::SseCodec>,
) -> Result<()> {
    match EVENTS.lock() {
        Ok(mut guard) => {
            *guard = Some(listener);
            Ok(())
        }
        Err(err) => Err(anyhow!("Could not register event listener: {}", err)),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn close_event_listener_twin_sse() {
    let _ = EVENTS.lock().map(|mut guard| guard.take());
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn create_event_twin_sse(address: String, payload: String) {
    if let Ok(mut guard) = EVENTS.lock() {
        if let Some(sink) = guard.as_mut() {
            // The Dart subscription may already be cancelled (which now closes the
            // receive port promptly), so a failed `add` is expected, not a bug.
            let _ = sink.add(EventTwinSse { address, payload });
        }
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn try_create_event_twin_sse(address: String, payload: String) -> Result<bool> {
    let mut guard = EVENTS
        .lock()
        .map_err(|err| anyhow!("Could not access event listener: {}", err))?;
    let sink = guard
        .as_mut()
        .ok_or_else(|| anyhow!("No event listener registered"))?;
    Ok(sink.add(EventTwinSse { address, payload }).is_ok())
}
