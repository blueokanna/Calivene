use crate::commands::command_runner::check_exit_code;
use anyhow::Context;
use nextjson::NsonDeserialize;
use std::path::Path;
use std::process::Command;

#[derive(NsonDeserialize)]
pub(crate) struct CargoMetadata {
    pub packages: Vec<CargoPackage>,
}

#[derive(NsonDeserialize)]
pub(crate) struct CargoPackage {
    pub name: String,
    pub manifest_path: String,
    pub targets: Vec<CargoTarget>,
}

#[derive(NsonDeserialize)]
pub(crate) struct CargoTarget {
    pub name: String,
    pub kind: Vec<String>,
}

impl CargoMetadata {
    pub(crate) fn package_at(&self, manifest_path: &Path) -> anyhow::Result<&CargoPackage> {
        let requested = manifest_path.canonicalize()?;
        self.packages
            .iter()
            .find(|package| {
                Path::new(&package.manifest_path)
                    .canonicalize()
                    .ok()
                    .as_ref()
                    == Some(&requested)
            })
            .with_context(|| format!("cannot find Cargo package for {}", manifest_path.display()))
    }
}

pub(crate) fn execute_cargo_metadata(
    manifest_path: &Path,
    include_dependencies: bool,
) -> anyhow::Result<CargoMetadata> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command
        .args(["metadata", "--format-version=1", "--manifest-path"])
        .arg(manifest_path);
    if !include_dependencies {
        command.arg("--no-deps");
    }
    let output = command.output().context("could not run cargo metadata")?;
    check_exit_code(&output)?;
    nextjson::from_slice(&output.stdout)
        .map_err(|error| anyhow::anyhow!("could not read Cargo metadata: {error}"))
}

#[cfg(test)]
mod tests {
    use super::execute_cargo_metadata;
    use anyhow::Result;
    use std::fs;
    use tempfile::tempdir;

    /// Reads package identity and manifest path from an isolated minimal Cargo package.
    #[test]
    fn test_execute_cargo_metadata_for_minimal_package() -> Result<()> {
        let temp_dir = tempdir()?;
        let package_dir = temp_dir.path();
        fs::create_dir(package_dir.join("src"))?;
        let manifest_path = package_dir.join("Cargo.toml");
        fs::write(
            &manifest_path,
            "[package]\nname = \"metadata_test\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )?;
        fs::write(
            package_dir.join("src/lib.rs"),
            "pub fn value() -> u8 { 1 }\n",
        )?;

        let metadata = execute_cargo_metadata(&manifest_path, false)?;
        let package = metadata.package_at(&manifest_path)?;
        assert_eq!(package.name, "metadata_test");
        assert_eq!(std::path::Path::new(&package.manifest_path), manifest_path);
        Ok(())
    }
}
