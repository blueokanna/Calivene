use crate::codegen::generator::codec::structs::CodecMode;
use crate::codegen::ir::mir::ty::rust_opaque::RustOpaqueCodecMode;
use nextjson::{NsonDeserialize, NsonSerialize};
use std::path::PathBuf;

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq)]
pub(crate) struct GeneratorWireRustInternalConfig {
    #[njson(with = "crate::utils::nson::path")]
    pub rust_crate_dir: PathBuf,
    #[njson(default, skip_serializing_if = "String::is_empty")]
    pub native_symbol_prefix: String,
    pub web_enabled: bool,
    #[njson(with = "crate::utils::nson::path")]
    pub rust_output_path: PathBuf,
    pub c_symbol_prefix: String,
    pub has_ffigen: bool,
    pub default_stream_sink_codec: CodecMode,
    pub default_rust_opaque_codec: RustOpaqueCodecMode,
    pub rust_preamble: String,
}
