use crate::commands::command_runner::{check_exit_code, execute_command};
use crate::utils::nson::json_error;
use crate::utils::path_utils::normalize_windows_unc_path;
use anyhow::Context;
use nextjson::NsonSerialize;
use nextjson::formats::{Toml, encode_with};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const DART_HANDLE: &str = "typedef struct _Dart_Handle* Dart_Handle;";

pub(crate) fn generate_header(
    rust_crate_dir: &Path,
    struct_names: Vec<String>,
    after_includes: &str,
) -> anyhow::Result<String> {
    let output = tempfile::tempdir()?;
    let header = output.path().join("bindings.h");
    let mut config = CbindgenConfig::new(format!("{after_includes}{DART_HANDLE}"));
    config.export.include = struct_names;
    generate_header_to_file(&config, rust_crate_dir, &header)?;
    Ok(fs::read_to_string(&header)?)
}

#[derive(NsonSerialize)]
pub(crate) struct CbindgenConfig {
    language: &'static str,
    no_includes: bool,
    sys_includes: [&'static str; 3],
    after_includes: String,
    pub export: Export,
    #[njson(skip_serializing_if = "Option::is_none")]
    parse: Option<Parse>,
}

#[derive(Default, NsonSerialize)]
pub(crate) struct Export {
    include: Vec<String>,
    pub exclude: Vec<&'static str>,
    #[njson(skip_serializing_if = "BTreeMap::is_empty")]
    pub rename: BTreeMap<String, &'static str>,
}

#[derive(NsonSerialize)]
struct Parse {
    expand: Expand,
}

#[derive(NsonSerialize)]
struct Expand {
    crates: [&'static str; 1],
}

impl CbindgenConfig {
    pub(crate) fn new(after_includes: impl Into<String>) -> Self {
        Self {
            language: "C",
            no_includes: true,
            sys_includes: ["stdbool.h", "stdint.h", "stdlib.h"],
            after_includes: after_includes.into(),
            export: Export::default(),
            parse: None,
        }
    }

    pub(crate) fn expand_crate(&mut self, name: &'static str) {
        self.parse = Some(Parse {
            expand: Expand { crates: [name] },
        });
    }
}

pub(crate) fn generate_header_to_file(
    config: &CbindgenConfig,
    rust_crate_dir: &Path,
    output: &Path,
) -> anyhow::Result<()> {
    let mut config_file = tempfile::NamedTempFile::new()?;
    let bytes = encode_with(config, Toml)
        .map_err(json_error)
        .context("Cannot encode cbindgen configuration")?;
    config_file.write_all(&bytes)?;
    config_file.flush()?;
    let crate_dir = rust_crate_dir.canonicalize()?;
    let crate_dir = crate_dir.to_str().context("non-UTF-8 Cargo project path")?;
    let args = [
        PathBuf::from("--config"),
        config_file.path().to_owned(),
        PathBuf::from("--output"),
        output.to_owned(),
        PathBuf::from(normalize_windows_unc_path(crate_dir)),
    ];
    let output = execute_command("cbindgen", &args, None, None)
        .context("could not run cbindgen; install it with `cargo install cbindgen --version 0.29.4 --locked`")?;
    check_exit_code(&output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_internal_export_options_and_c_source() {
        let c_source = "#include \"include\\dart.h\"\n#define KEY \"测试\"\n";
        let mut config = CbindgenConfig::new(c_source);
        config.expand_crate("calivene");
        config
            .export
            .rename
            .insert("DartCObject".into(), "Dart_CObject");
        config.export.exclude.push("Excluded");
        config.export.include.push("Included".into());
        let bytes = encode_with(&config, Toml).unwrap();
        let doc: nextjson::Value = nextjson::formats::decode_with(&bytes, Toml).unwrap();
        assert_eq!(doc["after_includes"].as_str(), Some(c_source));
        assert_eq!(
            doc["parse"]["expand"]["crates"][0].as_str(),
            Some("calivene")
        );
        assert_eq!(
            doc["export"]["rename"]["DartCObject"].as_str(),
            Some("Dart_CObject")
        );
        assert_eq!(doc["export"]["exclude"][0].as_str(), Some("Excluded"));
        assert_eq!(doc["export"]["include"][0].as_str(), Some("Included"));
    }

    #[test]
    fn generates_header_for_minimal_crate() -> anyhow::Result<()> {
        let temp_dir = tempfile::tempdir()?;
        let crate_dir = temp_dir.path();
        fs::create_dir(crate_dir.join("src"))?;
        fs::write(
            crate_dir.join("Cargo.toml"),
            "[package]\nname = \"cbindgen_test\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )?;
        fs::write(
            crate_dir.join("src/lib.rs"),
            "#[unsafe(no_mangle)]\npub extern \"C\" fn answer() -> i32 { 42 }\n",
        )?;

        let output = generate_header(crate_dir, vec![], "#include <dart_api.h>\n")?;

        assert!(output.contains("#include <dart_api.h>"));
        assert!(output.contains(DART_HANDLE));
        assert!(output.contains("int32_t answer(void);"));
        Ok(())
    }
}
