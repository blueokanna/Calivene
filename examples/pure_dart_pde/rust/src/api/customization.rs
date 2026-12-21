// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

use lazy_static::lazy_static;
use std::sync::Mutex;

lazy_static! {
    static ref INIT_ONE_DONE: Mutex<bool> = Mutex::new(false);
    static ref INIT_TWO_DONE: Mutex<bool> = Mutex::new(false);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: init"))]
pub fn init_app() {
    #[cfg(not(target_family = "wasm"))]
    calivene_example_native_symbol_prefix::link_bridge();
    // Keep stacktraces, but do not install a default logger, since that would
    // prevent users from enabling the CALIVENE Rust-to-Dart logging bridge.
    calivene::setup_backtrace();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: init"))]
pub fn my_init_one() -> anyhow::Result<()> {
    *INIT_ONE_DONE.lock().unwrap() = true;
    Ok(())
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: init"))]
pub fn my_init_two() {
    *INIT_TWO_DONE.lock().unwrap() = true;
}

pub fn check_init_done() -> bool {
    *INIT_ONE_DONE.lock().unwrap() && *INIT_TWO_DONE.lock().unwrap()
}
