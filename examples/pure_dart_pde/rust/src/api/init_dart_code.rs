// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

use std::sync::Mutex;

static INIT_DART_CODE_MESSAGES: Mutex<Vec<String>> = Mutex::new(vec![]);

#[cfg_attr(
    calivene_expand,
    allow(reason = r#"calivene: init_dart_code = "recordInitDartCodeMessage(message: 'first');""#)
)]
#[cfg_attr(
    calivene_expand,
    allow(
        reason = r#"calivene: init_dart_code = "recordInitDartCodeMessage(message: 'second');""#
    )
)]
pub fn request_init_dart_code_message() {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn record_init_dart_code_message(message: String) {
    let mut messages = INIT_DART_CODE_MESSAGES.lock().unwrap();
    if !messages.contains(&message) {
        messages.push(message);
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn get_init_dart_code_messages() -> Vec<String> {
    INIT_DART_CODE_MESSAGES.lock().unwrap().clone()
}
