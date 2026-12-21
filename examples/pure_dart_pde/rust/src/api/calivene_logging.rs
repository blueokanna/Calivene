// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

calivene::enable_calivene_rust_to_dart_logging!(
    max_level = log::LevelFilter::Warn,
    setup_dart_logging_output = false
);

pub fn emit_log_message(message: String) {
    log::warn!("{message}");
}

pub fn print_to_console_smoke_test() {
    calivene::for_generated::print_to_console("hello from calivene print_to_console");
}
