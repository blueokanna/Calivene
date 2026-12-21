use crate::codegen::generator::misc::path_texts::PathTexts;
use crate::codegen::generator::wire::c::internal_config::GeneratorWireCInternalConfig;
use crate::codegen::misc::GeneratorProgressBarPack;
use crate::library::commands::cbindgen::generate_header;
use crate::utils::file_utils::temp_change_file;

pub(crate) fn execute(
    config: &GeneratorWireCInternalConfig,
    extern_struct_names: Vec<String>,
    rust_output_texts: &PathTexts,
    progress_bar_pack: &GeneratorProgressBarPack,
) -> anyhow::Result<String> {
    let _pb = progress_bar_pack.generate_cbindgen.start();

    let changed_file_handles = rust_output_texts
        .0
        .iter()
        .map(|rust_output_text| {
            temp_change_file(
                rust_output_text.path.clone(),
                &rust_output_text.text.all_code(),
            )
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    let result = generate_header(&config.rust_crate_dir, extern_struct_names, EXTRA_CODE);
    for change in changed_file_handles {
        change.restore()?;
    }
    result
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
