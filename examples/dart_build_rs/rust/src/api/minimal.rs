calivene::enable_frb_rust_to_dart_logging!();

#[cfg_attr(frb_expand, allow(reason = "frb: init"))]
pub fn init_app() {
    // Keep stacktraces, but do not install a default logger, since that would
    // prevent users from enabling the FRB Rust-to-Dart logging bridge.
    calivene::setup_backtrace();
}

pub fn minimal_adder(a: i32, b: i32) -> i32 {
    a + b
}

pub fn emit_log_message(message: String) {
    log::warn!(target: "frb_build_rs_test", "{message}");
}
