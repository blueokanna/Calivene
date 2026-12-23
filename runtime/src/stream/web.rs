use crate::misc::logs::log_warn_or_println;
use crate::rust2dart::sender::{Rust2DartSendError, Rust2DartSender};
use js_sys::Array;
use std::sync::atomic::{AtomicU32, Ordering};
use wasm_bindgen::JsValue;

// Must match the protocol advertised by the Dart stream port.
const PROTOCOL: &str = "calivene-stream-v1";
static NEXT_PRODUCER: AtomicU32 = AtomicU32::new(0);

pub(super) fn supports_ordering(port_name: &str) -> bool {
    port_name
        .strip_prefix(PROTOCOL)
        .is_some_and(|suffix| suffix.starts_with(':'))
}

pub(super) struct OrderedStreamSender {
    producer: u32,
    next_sequence: AtomicU32,
}

impl OrderedStreamSender {
    pub(super) fn new() -> Self {
        Self {
            producer: NEXT_PRODUCER.fetch_add(1, Ordering::Relaxed),
            next_sequence: AtomicU32::new(0),
        }
    }

    pub(super) fn send(
        &self,
        sender: &Rust2DartSender,
        payload: JsValue,
    ) -> Result<(), Rust2DartSendError> {
        // Clones share this counter, including the close sent by the last clone.
        let sequence = self.next_sequence.fetch_add(1, Ordering::Relaxed);
        let frame = Array::of4(
            &JsValue::from_str(PROTOCOL),
            &JsValue::from(self.producer),
            &JsValue::from(sequence),
            &payload,
        );
        let result = sender.send(JsValue::from(frame.clone()));
        if result.is_err() {
            // A rejected payload still occupies its sequence. Send the header
            // alone so the receiver can advance without delivering a value.
            frame.pop();
            if let Err(error) = sender.send(JsValue::from(frame)) {
                log_warn_or_println(&format!("Could not settle Web stream event: {error}"));
            }
        }
        result
    }
}
