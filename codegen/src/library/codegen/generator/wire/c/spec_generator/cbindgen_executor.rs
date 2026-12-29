use crate::codegen::generator::misc::path_texts::PathTexts;
use crate::codegen::generator::wire::c::internal_config::GeneratorWireCInternalConfig;
use crate::codegen::misc::GeneratorProgressBarPack;
use crate::library::commands::cbindgen::generate_header;
use crate::utils::file_utils::temp_change_file;
use anyhow::Context;
use std::io::Write;
use std::path::Path;

pub(crate) fn execute(
    config: &GeneratorWireCInternalConfig,
    extern_struct_names: Vec<String>,
    rust_output_texts: &PathTexts,
    progress_bar_pack: &GeneratorProgressBarPack,
) -> anyhow::Result<String> {
    let _pb = progress_bar_pack.generate_cbindgen.start();

    let module = rust_output_texts
        .0
        .iter()
        .find(|output| output.path == config.rust_output_path)
        .context("missing generated Rust module for cbindgen")?;
    let change = temp_change_file(module.path.clone(), &module.text.all_code())?;
    let result = header_for_crate(&config.rust_crate_dir, &module.path, extern_struct_names);
    change.restore()?;
    result
}

fn header_for_crate(
    crate_dir: &Path,
    module: &Path,
    structs: Vec<String>,
) -> anyhow::Result<String> {
    let src = crate_dir.join("src");
    let lib = src.join("lib.rs");
    if module.parent() == Some(src.as_path()) && lib.is_file() && lib != module {
        let contents = std::fs::read_to_string(&lib)?;
        let name = module
            .file_stem()
            .and_then(|name| name.to_str())
            .context("missing Rust module name")?;
        if !syn::parse_file(&contents)?
            .items
            .iter()
            .any(|item| matches!(item, syn::Item::Mod(m) if m.ident == name))
        {
            // Before polish, lib.rs can still lack the new module. A sibling
            // entry point preserves relative paths and hand-written C exports.
            let mut entry = tempfile::Builder::new()
                .prefix("calivene_")
                .suffix(".rs")
                .tempfile_in(&src)?;
            writeln!(entry, "{contents}\nmod {name};")?;
            entry.flush()?;
            return generate_header(entry.path(), structs, EXTRA_CODE);
        }
    }
    generate_header(crate_dir, structs, EXTRA_CODE)
}

// Please keep in sync with calivene_rust and allo-isolate
const EXTRA_CODE: &str = "// EXTRA BEGIN
typedef struct DartCObject *WireSyncRust2DartDco;
typedef struct WireSyncRust2DartSse {
  uint8_t *ptr;
  int32_t len;
} WireSyncRust2DartSse;

typedef int64_t DartPort;
typedef bool (*DartPostCObjectFnType)(DartPort port_id, void *message);
void store_dart_post_cobject(DartPostCObjectFnType ptr);
// EXTRA END
";

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn first_generation_keeps_application_exports_and_original_source() -> anyhow::Result<()> {
        let temp = tempfile::tempdir()?;
        let src = temp.path().join("src");
        fs::create_dir(&src)?;
        let lib = src.join("lib.rs");
        let contents = "//! Application\nmod api;\n// mod bridge;";
        fs::write(&lib, contents)?;
        fs::write(
            src.join("api.rs"),
            r#"#[unsafe(no_mangle)] pub extern "C" fn app_export() {}"#,
        )?;
        let module = src.join("bridge.rs");
        fs::write(
            &module,
            r#"#[unsafe(no_mangle)] pub extern "C" fn generated_export() {}"#,
        )?;
        let header = header_for_crate(temp.path(), &module, vec![])?;
        assert!(header.contains("void app_export(void);"));
        assert!(header.contains("void generated_export(void);"));
        assert_eq!(fs::read_to_string(lib)?, contents);
        assert_eq!(fs::read_dir(src)?.count(), 3);
        Ok(())
    }
}
