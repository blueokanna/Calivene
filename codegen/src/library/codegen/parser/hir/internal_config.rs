use crate::codegen::parser::mir::internal_config::RustInputNamespacePack;
use crate::library::misc::ToolInstallMode;
use crate::utils::crate_name::CrateName;
use nextjson::{NsonDeserialize, NsonSerialize};
use std::path::PathBuf;

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq)]
pub(crate) struct ParserHirInternalConfig {
    pub rust_input_namespace_pack: RustInputNamespacePack,
    #[njson(with = "crate::utils::nson::path")]
    pub rust_crate_dir: PathBuf,
    pub third_party_crate_names: Vec<CrateName>,
    pub rust_features: Option<Vec<String>>,
    pub parse_const: bool,
    pub tool_install_mode: ToolInstallMode,
}
