mod calivene_dart_source_code;
mod calivene_rust_source_code;

use crate::internal::calivene_dart_source_code::generate_calivene_dart_source_code;
use crate::internal::calivene_rust_source_code::generate_calivene_rust_source_code;
use log::info;
use std::env;
use std::path::PathBuf;

pub fn generate() -> anyhow::Result<()> {
    let repo_base_dir = compute_repo_base_dir()?;
    info!("Determine repo_base_dir={repo_base_dir:?}");

    generate_calivene_rust_source_code(&repo_base_dir)?;
    generate_calivene_dart_source_code(&repo_base_dir)?;

    Ok(())
}

fn compute_repo_base_dir() -> anyhow::Result<PathBuf> {
    Ok(PathBuf::from(env::var("CARGO_MANIFEST_DIR")?))
}
