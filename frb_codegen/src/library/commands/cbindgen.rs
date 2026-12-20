use crate::commands::command_runner::{check_exit_code, execute_command};
use crate::utils::path_utils::normalize_windows_unc_path;
use anyhow::Context;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use toml_edit::{Array, DocumentMut, value};

const DART_HANDLE: &str = "typedef struct _Dart_Handle* Dart_Handle;";

pub(crate) fn generate_header(
    rust_crate_dir: &Path,
    struct_names: Vec<String>,
    after_includes: &str,
) -> anyhow::Result<String> {
    let output = tempfile::tempdir()?;
    let header = output.path().join("bindings.h");
    let mut config = default_config(&format!("{after_includes}{DART_HANDLE}"));
    config["export"]["include"] = value(struct_names.into_iter().collect::<Array>());
    generate_header_to_file(&config, rust_crate_dir, &header)?;
    Ok(fs::read_to_string(&header)?)
}

pub(crate) fn default_config(after_includes: &str) -> DocumentMut {
    let mut config = DocumentMut::new();
    config["language"] = value("C");
    config["no_includes"] = value(true);
    config["sys_includes"] = value(
        ["stdbool.h", "stdint.h", "stdlib.h"]
            .into_iter()
            .collect::<Array>(),
    );
    config["after_includes"] = value(after_includes);
    config
}

pub(crate) fn generate_header_to_file(
    config: &DocumentMut,
    rust_crate_dir: &Path,
    output: &Path,
) -> anyhow::Result<()> {
    let mut config_file = tempfile::NamedTempFile::new()?;
    config_file.write_all(config.to_string().as_bytes())?;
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
        .context("could not run cbindgen; install it with `cargo install cbindgen --version 0.28.0 --locked`")?;
    check_exit_code(&output)
}

#[cfg(test)]
mod tests {
    use super::*;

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
