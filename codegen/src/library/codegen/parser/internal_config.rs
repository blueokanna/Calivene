use crate::codegen::parser::hir::internal_config::ParserHirInternalConfig;
use crate::codegen::parser::mir::internal_config::ParserMirInternalConfig;
use nextjson::{NsonDeserialize, NsonSerialize};

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq)]
pub(crate) struct ParserInternalConfig {
    pub hir: ParserHirInternalConfig,
    pub mir: ParserMirInternalConfig,
}
