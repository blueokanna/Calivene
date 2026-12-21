use crate::library::misc::FvmInstallMode;
use nextjson::{NsonDeserialize, NsonSerialize};
use std::path::PathBuf;

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq)]
pub(crate) struct PolisherInternalConfig {
    #[njson(with = "crate::utils::nson::path")]
    pub duplicated_c_output_path: Vec<PathBuf>,
    pub dart_format_line_length: u32,
    pub dart_format: bool,
    pub dart_fix: bool,
    pub rust_format: bool,
    pub add_mod_to_lib: bool,
    pub build_runner: bool,
    pub enable_build_runner_filter: bool,
    pub web_enabled: bool,
    #[njson(with = "crate::utils::nson::path")]
    pub dart_output: PathBuf,
    #[njson(with = "crate::utils::nson::path")]
    pub dart_root: PathBuf,
    #[njson(with = "crate::utils::nson::path")]
    pub rust_crate_dir: PathBuf,
    #[njson(with = "crate::utils::nson::path")]
    pub rust_output_path: PathBuf,
    #[njson(with = "crate::utils::nson::path")]
    pub c_output_path: Option<PathBuf>,
    pub enable_auto_upgrade: bool,
    pub fvm_install_mode: FvmInstallMode,
}

#[cfg(test)]
mod tests {
    use super::PolisherInternalConfig;
    use crate::library::misc::FvmInstallMode;
    use std::path::PathBuf;

    /// Round-trips the polisher declaration without invoking polishing commands.
    #[test]
    fn polisher_config_round_trips_through_nextjson() {
        let config = PolisherInternalConfig {
            duplicated_c_output_path: vec![PathBuf::from("duplicate.h")],
            dart_format_line_length: 100,
            dart_format: true,
            dart_fix: true,
            rust_format: true,
            add_mod_to_lib: true,
            build_runner: true,
            enable_build_runner_filter: true,
            web_enabled: true,
            dart_output: PathBuf::from("dart/output.dart"),
            dart_root: PathBuf::from("dart"),
            rust_crate_dir: PathBuf::from("rust"),
            rust_output_path: PathBuf::from("rust/src/bridge.rs"),
            c_output_path: Some(PathBuf::from("bridge.h")),
            enable_auto_upgrade: true,
            fvm_install_mode: FvmInstallMode::Skip,
        };

        let encoded = nextjson::to_string(&config).unwrap();
        assert_eq!(
            nextjson::from_str::<PolisherInternalConfig>(&encoded).unwrap(),
            config
        );
    }
}
