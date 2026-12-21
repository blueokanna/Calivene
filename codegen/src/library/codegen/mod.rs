//! Code generator for `calivene`

pub(crate) mod config;
mod controller;
pub(crate) mod dumper;
pub(crate) mod generator;
pub(crate) mod ir;
mod misc;
pub(crate) mod parser;
mod polisher;
mod preparer;

use crate::codegen::config::internal_config::InternalConfig;
use crate::codegen::dumper::Dumper;
use crate::codegen::dumper::internal_config::ConfigDumpContent::Config as ContentConfig;
use crate::codegen::misc::GeneratorProgressBarPack;
use crate::library::misc::{FvmInstallMode, ToolInstallMode};
pub use config::config::{Config, MetaConfig};
pub use dumper::internal_config::{ConfigDumpContent, DumpFormat};
pub use ir::mir::ty::rust_opaque::RustOpaqueCodecMode;
use log::debug;

/// Execute the main code generator
pub fn generate(config: Config, meta_config: MetaConfig) -> anyhow::Result<()> {
    // This compatibility wrapper only preserves the public API shape; behavior is covered
    // through the explicit mode-aware generator path.
    // calivene-coverage:ignore-start
    generate_with_fvm_install_mode(config, meta_config, FvmInstallMode::Normal)
    // calivene-coverage:ignore-end
}

/// Execute the main code generator with an explicit FVM install mode.
pub fn generate_with_fvm_install_mode(
    config: Config,
    meta_config: MetaConfig,
    fvm_install_mode: FvmInstallMode,
) -> anyhow::Result<()> {
    generate_with_install_modes(
        config,
        meta_config,
        fvm_install_mode,
        ToolInstallMode::Normal,
    )
}

/// Execute the main code generator with an explicit FVM and tool install mode.
pub fn generate_with_install_modes(
    config: Config,
    meta_config: MetaConfig,
    fvm_install_mode: FvmInstallMode,
    tool_install_mode: ToolInstallMode,
) -> anyhow::Result<()> {
    if std::env::var_os(crate::library::commands::cargo_expand::CODEGEN_RUNNING_ENV).is_some() {
        debug!("Skipping code generation during nested Cargo expansion");
        return Ok(());
    }

    debug!("config={config:?} meta_config={meta_config:?}");

    let mut internal_config = InternalConfig::parse(&config, &meta_config)?;
    internal_config.polisher.fvm_install_mode = fvm_install_mode;
    internal_config.parser.hir.tool_install_mode = tool_install_mode;
    debug!("internal_config={internal_config:?}");

    let dumper = Dumper::new(&internal_config.dumper);
    dumper
        .with_content(ContentConfig)
        .dump("config.json", &config)?;

    controller::run(&internal_config.controller, &|| {
        generate_once(&internal_config, &dumper)
    })?;

    Ok(())
}

fn generate_once(internal_config: &InternalConfig, dumper: &Dumper) -> anyhow::Result<()> {
    let progress_bar_pack = GeneratorProgressBarPack::new();

    dumper
        .with_content(ContentConfig)
        .dump("internal_config.json", &internal_config)?;

    preparer::prepare(&internal_config.preparer)?;

    let pb = progress_bar_pack.parse.start();
    let mir_pack = parser::parse(&internal_config.parser, dumper, &progress_bar_pack)?;
    drop(pb);

    let pb = progress_bar_pack.generate.start();
    let generator_output = generator::generate(
        &mir_pack,
        &internal_config.generator,
        dumper,
        &progress_bar_pack,
    )?;
    drop(pb);

    generator_output.output_texts.write_to_disk()?;

    let pb = progress_bar_pack.polish.start();
    polisher::polish(
        &internal_config.polisher,
        generator_output.dart_needs_freezed,
        generator_output.dart_needs_json_serializable,
        &generator_output.output_texts.paths(),
        &progress_bar_pack,
    )?;
    drop(pb);

    println!("Done!");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Config, MetaConfig, generate};
    use crate::library::commands::cargo_expand::CODEGEN_RUNNING_ENV;
    use std::process::Command;

    /// Nested expansion skips generation before parsing even an invalid configuration.
    #[test]
    fn test_nested_expansion_skips_generation() {
        if std::env::var_os(CODEGEN_RUNNING_ENV).is_some() {
            generate(Config::default(), MetaConfig::default()).unwrap();
            return;
        }
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "library::codegen::tests::test_nested_expansion_skips_generation",
            ])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env(CODEGEN_RUNNING_ENV, "1")
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "{}",
            String::from_utf8_lossy(&child.stdout)
        );
    }
}
