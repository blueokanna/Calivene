use nextjson::{NsonDeserialize, NsonSerialize};
use std::path::PathBuf;

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq)]
pub(crate) struct GeneratorWireCInternalConfig {
    pub(crate) enable: bool,
    #[njson(with = "crate::utils::nson::path")]
    pub(crate) rust_crate_dir: PathBuf,
    #[njson(with = "crate::utils::nson::path")]
    pub(crate) rust_output_path: PathBuf,
    #[njson(with = "crate::utils::nson::path")]
    pub(crate) c_output_path: Option<PathBuf>,
    pub(crate) c_symbol_prefix: String,
}
