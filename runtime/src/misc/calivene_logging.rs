#[allow(clippy::crate_in_macro_def)]
#[macro_export]
macro_rules! enable_calivene_rust_to_dart_logging {
    () => {
        $crate::enable_calivene_rust_to_dart_logging!(
            max_level = log::LevelFilter::Info,
            setup_dart_logging_output = true
        );
    };
    (max_level = $max_level:expr) => {
        $crate::enable_calivene_rust_to_dart_logging!(
            max_level = $max_level,
            setup_dart_logging_output = true
        );
    };
    (setup_dart_logging_output = $setup_dart_logging_output:expr) => {
        $crate::enable_calivene_rust_to_dart_logging!(
            max_level = log::LevelFilter::Info,
            setup_dart_logging_output = $setup_dart_logging_output
        );
    };
    (setup_dart_logging_output = $setup_dart_logging_output:expr, max_level = $max_level:expr) => {
        $crate::enable_calivene_rust_to_dart_logging!(
            max_level = $max_level,
            setup_dart_logging_output = $setup_dart_logging_output
        );
    };
    (max_level = $max_level:expr, setup_dart_logging_output = $setup_dart_logging_output:expr) => {
        #[derive(Clone, Debug)]
        pub struct CaliveneLogRecord {
            pub level: String,
            pub message: String,
            pub target: String,
            pub module_path: Option<String>,
            pub file: Option<String>,
            pub line: Option<u32>,
        }

        type CaliveneLogSink = crate::calivene_generated::StreamSink<CaliveneLogRecord>;

        struct CaliveneDartLogger {
            sink: std::sync::RwLock<Option<std::sync::Arc<CaliveneLogSink>>>,
        }

        impl log::Log for CaliveneDartLogger {
            fn enabled(&self, metadata: &log::Metadata) -> bool {
                metadata.level() <= log::max_level()
            }

            fn log(&self, record: &log::Record) {
                if !self.enabled(record.metadata()) {
                    return;
                }

                let Some(sink) = self.load_sink() else {
                    calivene_log_record_to_console(record);
                    return;
                };

                if let Err(error) = sink.add(CaliveneLogRecord {
                    level: record.level().to_string(),
                    message: record.args().to_string(),
                    target: record.target().to_owned(),
                    module_path: record.module_path().map(ToOwned::to_owned),
                    file: record.file().map(ToOwned::to_owned),
                    line: record.line(),
                }) {
                    $crate::for_generated::print_to_console(&format!(
                        "Failed to forward Rust log to Dart: {error:?}",
                    ));
                }
            }

            fn flush(&self) {}
        }

        impl CaliveneDartLogger {
            fn load_sink(&self) -> Option<std::sync::Arc<CaliveneLogSink>> {
                self.sink
                    .read()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .clone()
            }

            fn swap_sink(&self, sink: Option<CaliveneLogSink>) {
                let old_sink = {
                    let mut sink_guard = self
                        .sink
                        .write()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    std::mem::replace(&mut *sink_guard, sink.map(std::sync::Arc::new))
                };

                drop(old_sink);
            }
        }

        fn calivene_log_record_to_console(record: &log::Record) {
            $crate::for_generated::print_to_console(&format!(
                "{} - {}",
                record.level(),
                record.args()
            ));
        }

        #[doc(hidden)]
        #[cfg_attr(calivene_expand, allow(reason = r##"calivene: init_dart_code = r#"
                    kCaliveneDartLogging.init(
                      rustLogStream: caliveneInternalInitLogger(maxLevel: caliveneInternalLoggingMaxLevel()),
                      mapRecord: (record) => CaliveneLogRecordData(
                        level: record.level,
                        message: record.message,
                        target: record.target,
                        modulePath: record.modulePath,
                        file: record.file,
                        line: record.line,
                      ),
                      setupDefaultOutput: caliveneInternalLoggingSetupDartLoggingOutput(),
                      disposeRustLogger: caliveneInternalDisposeLogger,
                    );
"#"##))]
        pub fn calivene_internal_init_logger(
            sink: crate::calivene_generated::StreamSink<CaliveneLogRecord>,
            max_level: String,
        ) {
            let max_level = calivene_parse_logging_max_level(&max_level);
            let logger = CALIVENE_DART_LOGGER.get_or_init(|| CaliveneDartLogger {
                sink: std::sync::RwLock::new(None),
            });

            let _ = log::set_logger(logger);
            log::set_max_level(max_level);

            logger.swap_sink(Some(sink));
        }

        #[doc(hidden)]
        #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
        pub fn calivene_internal_dispose_logger() {
            if let Some(logger) = CALIVENE_DART_LOGGER.get() {
                logger.swap_sink(None);
            }
        }

        static CALIVENE_DART_LOGGER: std::sync::OnceLock<CaliveneDartLogger> = std::sync::OnceLock::new();

        fn calivene_parse_logging_max_level(max_level: &str) -> log::LevelFilter {
            match max_level.to_uppercase().as_str() {
                "OFF" => log::LevelFilter::Off,
                "ERROR" => log::LevelFilter::Error,
                "WARN" => log::LevelFilter::Warn,
                "INFO" => log::LevelFilter::Info,
                "DEBUG" => log::LevelFilter::Debug,
                "TRACE" => log::LevelFilter::Trace,
                _ => panic!("Unknown CALIVENE logging max level: {max_level}"),
            }
        }

        #[doc(hidden)]
        #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
        pub fn calivene_internal_logging_max_level() -> String {
            $max_level.to_string()
        }

        #[doc(hidden)]
        #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
        pub fn calivene_internal_logging_setup_dart_logging_output() -> bool {
            $setup_dart_logging_output
        }
    };
}
