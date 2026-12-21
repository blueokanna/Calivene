use clap::ValueEnum;
use nextjson::{NsonDeserialize, NsonSerialize};
use std::path::PathBuf;
use strum_macros::{Display, EnumIter};

#[derive(Debug, Clone, NsonSerialize, NsonDeserialize, PartialEq, Eq, Default)]
pub(crate) struct DumperInternalConfig {
    pub(crate) dump_contents: Vec<ConfigDumpContent>,
    #[njson(default, skip_serializing_if = "Option::is_none")]
    pub(crate) dump_format: Option<DumpFormat>,
    #[njson(with = "crate::utils::nson::path")]
    pub(crate) dump_directory: PathBuf,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, ValueEnum, EnumIter, Display)]
pub enum ConfigDumpContent {
    Config,
    Source,
    Hir,
    Mir,
    GeneratorInfo,
    GeneratorSpec,
    GeneratorText,
}

crate::utils::nson::string_enum!(ConfigDumpContent {
    Config => "config", Source => "source", Hir => "hir", Mir => "mir",
    GeneratorInfo => "generator_info", GeneratorSpec => "generator_spec", GeneratorText => "generator_text",
});

/// Encoding for structured generator diagnostics. Source files remain plain text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "lower")]
pub enum DumpFormat {
    #[default]
    Json,
    RustBinary,
}

crate::utils::nson::string_enum!(DumpFormat { Json => "json", RustBinary => "rustbinary" });

#[cfg(test)]
mod tests {
    use super::{ConfigDumpContent, DumperInternalConfig};
    use std::path::PathBuf;

    /// Serializes dump content names with their documented snake-case spelling.
    #[test]
    fn serializes_dump_content_names() {
        assert_eq!(
            nextjson::to_string(&ConfigDumpContent::GeneratorSpec).unwrap(),
            "\"generator_spec\""
        );
        assert_eq!(
            ConfigDumpContent::GeneratorText.to_string(),
            "GeneratorText"
        );
    }

    #[test]
    fn accepts_string_enums_in_project_yaml() {
        use crate::codegen::{Config, DumpFormat, RustOpaqueCodecMode};
        use crate::utils::dart_repository::decode_project_yaml;
        let config: Config = decode_project_yaml(
            b"dump: [generator_spec, mir]\ndump_format: rustbinary\ndefault_rust_opaque_codec: Moi\n",
        ).unwrap();
        assert_eq!(
            config.dump,
            Some(vec![
                ConfigDumpContent::GeneratorSpec,
                ConfigDumpContent::Mir
            ])
        );
        assert_eq!(config.dump_format, Some(DumpFormat::RustBinary));
        assert_eq!(
            config.default_rust_opaque_codec,
            Some(RustOpaqueCodecMode::Moi)
        );
        assert!(decode_project_yaml::<Config>(b"dump_format: unknown\n").is_err());
    }

    /// Defaults to no dump content and an empty output directory.
    #[test]
    fn defaults_to_an_inert_dumper_configuration() {
        assert_eq!(
            DumperInternalConfig::default(),
            DumperInternalConfig {
                dump_contents: vec![],
                dump_format: None,
                dump_directory: PathBuf::new(),
            }
        );
    }
}
