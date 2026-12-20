use crate::codegen::generator::misc::target::TargetOrCommonMap;
use nextjson::{NsonDeserialize, NsonSerialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq)]
pub(crate) struct GeneratorApiDartInternalConfig {
    pub dart_collection_deep_equality: bool,
    pub dart_enums_style: bool,
    pub dart3: bool,
    #[njson(with = "crate::utils::nson::path")]
    pub dart_decl_base_output_path: PathBuf,
    #[njson(with = "crate::utils::nson::path")]
    pub dart_impl_output_path: TargetOrCommonMap<PathBuf>,
    pub dart_entrypoint_class_name: String,
    pub dart_preamble: String,
    #[njson(with = "crate::utils::nson::map")]
    pub dart_type_rename: HashMap<String, String>,
}
