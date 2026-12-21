use crate::codegen::generator::api_dart::spec_generator::class::ApiDartGeneratedClass;
use anyhow::bail;
use itertools::Itertools;
use log::warn;

pub(crate) fn sanity_check_class_name_duplicates(
    classes: &[ApiDartGeneratedClass],
) -> anyhow::Result<()> {
    let duplicate_class_names = classes
        .iter()
        .map(|c| c.class_name.clone())
        .duplicates()
        .collect_vec();

    // This will stop the whole generator and tell the users, so we do not care about testing it
    // calivene-coverage:ignore-start
    if !duplicate_class_names.is_empty() {
        const SKIP_ENV_VAR: &str = "CALIVENE_DEBUG_SKIP_SANITY_CHECK_CLASS_NAME_DUPLICATES";
        let message = format!(
            "Duplicate Dart class names ({duplicate_class_names:?}). When a Rust type is inferred as both opaque and translatable, set its Calivene metadata to `opaque` or `non_opaque`.",
        );

        if std::env::var(SKIP_ENV_VAR).is_ok() {
            warn!("{message}");
        } else {
            bail!("{message} Temporarily set `{SKIP_ENV_VAR}=1` to inspect the generated code.");
        }
    }
    // calivene-coverage:ignore-end

    Ok(())
}
