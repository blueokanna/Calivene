calivene::enable_calivene_rust_to_dart_logging!();

#[cfg_attr(calivene_expand, allow(reason = "calivene: init"))]
pub fn init_app() {
    // Keep stacktraces, but do not install a default logger, since that would
    // prevent users from enabling the CALIVENE Rust-to-Dart logging bridge.
    calivene::setup_backtrace();
}

pub fn minimal_adder(a: i32, b: i32) -> i32 {
    a + b
}

pub fn emit_log_message(message: String) {
    log::warn!(target: "calivene_build_rs_test", "{message}");
}
