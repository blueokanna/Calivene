use crate::codegen::DumpFormat;
use crate::codegen::dumper::internal_config::{ConfigDumpContent, DumperInternalConfig};
use crate::codegen::generator::acc::Acc;
use crate::codegen::generator::misc::path_texts::PathTexts;
use crate::codegen::generator::misc::target::TargetOrCommon;
use crate::utils::basic_code::general_code::GeneralCode;
use crate::utils::file_utils::{create_dir_all_and_write, persist_output};
use crate::utils::path_utils::path_to_string;
use anyhow::Context;
use convert_case::{Case, Casing};
use log::debug;
use nextjson::NsonSerialize;
use pathdiff::diff_paths;
use std::io::{BufWriter, Write};
use std::path::{Component, Path, PathBuf};
use strum::IntoEnumIterator;

pub(super) mod internal_config;

struct JsonWriter<'a, W>(&'a mut W);

impl<W: Write> nextjson::Write for JsonWriter<'_, W> {
    fn write_all(&mut self, bytes: &[u8]) -> nextjson::Result<()> {
        self.0
            .write_all(bytes)
            .map_err(|error| nextjson::Error::custom(error.to_string()))
    }
}

#[derive(Clone)]
pub(crate) struct Dumper<'a> {
    config: &'a DumperInternalConfig,
    content: Option<ConfigDumpContent>,
    name_prefix: String,
}

impl<'a> Dumper<'a> {
    pub(crate) fn new(config: &'a DumperInternalConfig) -> Self {
        Self {
            config,
            content: None,
            name_prefix: "".to_string(),
        }
    }

    pub(crate) fn with_content(&self, content: ConfigDumpContent) -> Self {
        Self {
            content: Some(content),
            ..self.clone()
        }
    }

    pub(crate) fn with_add_name_prefix(&self, add_name_prefix: &str) -> Self {
        Self {
            name_prefix: format!("{}{}", self.name_prefix, add_name_prefix),
            ..self.clone()
        }
    }

    pub(crate) fn dump<T: NsonSerialize>(&self, name: &str, data: &T) -> anyhow::Result<()> {
        if !self.is_enabled() {
            return Ok(());
        }

        let format = self.config.dump_format.unwrap_or_default();
        let mut path = self.output_path(name)?;
        if format == DumpFormat::RustBinary {
            path.set_extension("bin");
        }
        let dir = path.parent().context("missing dump directory")?;
        std::fs::create_dir_all(dir)?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        {
            let mut writer = BufWriter::new(temp.as_file_mut());
            match format {
                DumpFormat::Json => nextjson::to_writer_pretty(JsonWriter(&mut writer), data)
                    .map_err(crate::utils::nson::json_error)
                    .with_context(|| format!("cannot encode {}", path.display()))?,
                DumpFormat::RustBinary => rustbinary::Config::standard()
                    .serialize_into(&mut writer, data)
                    .with_context(|| format!("cannot encode {}", path.display()))?,
            }
            writer.flush()?;
        }
        persist_output(temp, &path)
    }

    pub(crate) fn dump_lazy<T: NsonSerialize>(
        &self,
        name: &str,
        build: impl FnOnce() -> T,
    ) -> anyhow::Result<()> {
        if self.is_enabled() {
            self.dump(name, &build())?;
        }
        Ok(())
    }

    pub(crate) fn dump_path_texts(
        &self,
        partial_name: &str,
        path_texts: &PathTexts,
        base_dir: &Path,
    ) -> anyhow::Result<()> {
        if !self.is_enabled() {
            return Ok(());
        }

        for path_text in path_texts.0.iter() {
            self.dump_str(
                &format!(
                    "{partial_name}/{}",
                    path_to_string(
                        &diff_paths(&path_text.path, base_dir).context("cannot diff path")?
                    )?
                ),
                &path_text.text.all_code(),
            )?;
        }

        Ok(())
    }

    pub(crate) fn dump_acc(
        &self,
        partial_name: &str,
        extension: &str,
        acc: &Acc<Option<GeneralCode>>,
    ) -> anyhow::Result<()> {
        if !self.is_enabled() {
            return Ok(());
        }

        for target in TargetOrCommon::iter() {
            self.dump_str(
                &format!("{partial_name}/{target}.{extension}"),
                &acc[target]
                    .as_ref()
                    .map(GeneralCode::all_code)
                    .unwrap_or_default(),
            )?;
        }

        Ok(())
    }

    pub(crate) fn dump_str(&self, partial_name: &str, text: &str) -> anyhow::Result<()> {
        if !self.is_enabled() {
            return Ok(());
        }

        create_dir_all_and_write(self.output_path(partial_name)?, text)
    }

    fn output_path(&self, partial_name: &str) -> anyhow::Result<PathBuf> {
        let name = format!("{}{}", self.name_prefix, partial_name);
        anyhow::ensure!(
            Path::new(&name)
                .components()
                .all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
            "invalid dump path {name:?}"
        );
        let content = self.content.context("missing dump category")?;
        let path = self
            .config
            .dump_directory
            .join(content.to_string().to_case(Case::Snake))
            .join(&name);
        debug!("Dumping {name} into {path:?}");
        Ok(path)
    }

    fn is_enabled(&self) -> bool {
        self.content
            .is_some_and(|content| self.config.dump_contents.contains(&content))
    }
}

#[cfg(test)]
mod tests {
    use super::{ConfigDumpContent, Dumper, DumperInternalConfig};
    use crate::codegen::generator::acc::Acc;
    use std::fs;
    use tempfile::tempdir;

    /// Leaves the filesystem untouched when the selected dump content is disabled.
    #[test]
    fn skips_dumping_when_content_is_disabled() -> anyhow::Result<()> {
        let directory = tempdir()?;
        let config = DumperInternalConfig {
            dump_contents: vec![],
            dump_format: None,
            dump_directory: directory.path().to_owned(),
        };

        Dumper::new(&config)
            .with_content(ConfigDumpContent::Config)
            .dump_str("input.json", "ignored")?;

        Dumper::new(&config)
            .with_content(ConfigDumpContent::GeneratorInfo)
            .dump_lazy::<String>("info.json", || panic!("disabled dump was built"))?;
        assert!(fs::read_dir(directory.path())?.next().is_none());
        Ok(())
    }

    /// Writes enabled dumps beneath the content directory with accumulated prefixes.
    #[test]
    fn writes_enabled_dump_with_content_and_prefix() -> anyhow::Result<()> {
        let directory = tempdir()?;
        let config = DumperInternalConfig {
            dump_contents: vec![ConfigDumpContent::GeneratorText],
            dump_format: None,
            dump_directory: directory.path().to_owned(),
        };

        Dumper::new(&config)
            .with_content(ConfigDumpContent::GeneratorText)
            .with_add_name_prefix("api/")
            .with_add_name_prefix("dart/")
            .dump_str("output.dart", "generated")?;

        assert_eq!(
            fs::read_to_string(directory.path().join("generator_text/api/dart/output.dart"))?,
            "generated"
        );
        Ok(())
    }

    #[test]
    fn binary_dumps_round_trip_and_leave_text_intact() -> anyhow::Result<()> {
        let directory = tempdir()?;
        let config = DumperInternalConfig {
            dump_contents: vec![ConfigDumpContent::Config],
            dump_format: Some(super::DumpFormat::RustBinary),
            dump_directory: directory.path().to_owned(),
        };
        let dumper = Dumper::new(&config).with_content(ConfigDumpContent::Config);
        let data = nextjson::json!({"api": [42, null, "中文"]});
        dumper.dump("api.json", &data)?;
        dumper.dump_str("api.rs", "pub fn api() {}")?;
        let dir = directory.path().join("config");
        let bytes = fs::read(dir.join("api.bin"))?;
        let decoded: nextjson::Value = rustbinary::Config::standard().deserialize(&bytes)?;
        assert_eq!(decoded, data);
        assert_eq!(fs::read_to_string(dir.join("api.rs"))?, "pub fn api() {}");
        assert!(!dir.join("api.json").exists());
        assert!(dumper.dump("../escape.json", &data).is_err());
        Ok(())
    }

    #[test]
    fn binary_config_preserves_optional_maps_paths_and_enum_names() -> anyhow::Result<()> {
        use crate::codegen::{Config, DumpFormat};
        use std::collections::HashMap;

        let directory = tempdir()?;
        let internal = DumperInternalConfig {
            dump_contents: vec![ConfigDumpContent::Config],
            dump_format: Some(DumpFormat::RustBinary),
            dump_directory: directory.path().join("输出"),
        };
        let dumper = Dumper::new(&internal).with_content(ConfigDumpContent::Config);
        let dir = internal.dump_directory.join("config");
        dumper.dump("internal.json", &internal)?;
        let binary = rustbinary::Config::standard();
        let decoded: DumperInternalConfig =
            binary.deserialize(&fs::read(dir.join("internal.bin"))?)?;
        assert_eq!(decoded, internal);
        for rename in [
            None,
            Some(HashMap::from([("Original".into(), "Renamed".into())])),
        ] {
            let config = Config {
                dart_type_rename: rename,
                dump_format: internal.dump_format,
                ..Config::default()
            };
            dumper.dump("config.json", &config)?;
            let decoded: Config = binary.deserialize(&fs::read(dir.join("config.bin"))?)?;
            assert_eq!(decoded.dart_type_rename, config.dart_type_rename);
            assert_eq!(decoded.dump_format, config.dump_format);
        }
        Ok(())
    }

    /// Serializes public dump data as pretty JSON in its configured content directory.
    #[test]
    fn serializes_public_dump_data_as_pretty_json() -> anyhow::Result<()> {
        let directory = tempdir()?;
        let config = DumperInternalConfig {
            dump_contents: vec![ConfigDumpContent::Config],
            dump_format: None,
            dump_directory: directory.path().to_owned(),
        };

        Dumper::new(&config)
            .with_content(ConfigDumpContent::Config)
            .dump("config.json", &nextjson::json!({"answer": 42}))?;

        assert_eq!(
            fs::read_to_string(directory.path().join("config/config.json"))?,
            "{\n  \"answer\": 42\n}"
        );
        Ok(())
    }

    /// Writes common and target accumulator slots, defaulting absent values to empty text.
    #[test]
    fn dumps_all_accumulator_targets_with_empty_missing_values() -> anyhow::Result<()> {
        let directory = tempdir()?;
        let config = DumperInternalConfig {
            dump_contents: vec![ConfigDumpContent::GeneratorText],
            dump_format: None,
            dump_directory: directory.path().to_owned(),
        };
        let acc = Acc {
            common: Some(super::GeneralCode::new_rust("common".to_owned())),
            io: None,
            web: Some(super::GeneralCode::new_rust("web".to_owned())),
        };

        Dumper::new(&config)
            .with_content(ConfigDumpContent::GeneratorText)
            .dump_acc("generated", "dart", &acc)?;

        let output_directory = directory.path().join("generator_text/generated");
        assert_eq!(
            fs::read_to_string(output_directory.join("Common.dart"))?,
            "common"
        );
        assert_eq!(fs::read_to_string(output_directory.join("Io.dart"))?, "");
        assert_eq!(
            fs::read_to_string(output_directory.join("Web.dart"))?,
            "web"
        );
        Ok(())
    }
}
