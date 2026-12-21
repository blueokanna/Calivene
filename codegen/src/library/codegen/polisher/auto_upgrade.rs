use crate::codegen::misc::GeneratorProgressBarPack;
use crate::codegen::polisher::internal_config::PolisherInternalConfig;
use crate::integration::integrator::pub_add_dependency_calivene;
use crate::library::commands::cargo::cargo_add;
use crate::library::misc::FvmInstallMode;
use crate::utils::dart_repository::dart_repo::{DartDependencyMode, DartRepository};
use crate::utils::nson::json_error;
use anyhow::{Context, Result, anyhow};
use nextjson::Value;
use nextjson::formats::{Toml, decode_with};
use semver::VersionReq;
use std::fs;
use std::path::Path;
use std::str::FromStr;

pub(super) fn execute(
    progress_bar_pack: &GeneratorProgressBarPack,
    config: &PolisherInternalConfig,
) -> Result<()> {
    let _pb = progress_bar_pack.polish_upgrade.start();

    let dart_upgrader = DartUpgrader::new(&config.dart_root)?;
    dart_upgrader.execute(config)?;

    let rust_upgrader = RustUpgrader::new(&config.rust_crate_dir)?;
    rust_upgrader.execute(config)
}

trait Upgrader {
    fn execute(&self, config: &PolisherInternalConfig) -> Result<()> {
        if !self.check()? {
            if config.enable_auto_upgrade {
                self.upgrade(config.fvm_install_mode)?;
            } else {
                log::warn!(
                    "Auto upgrader find wrong Dart/Rust calivene dependency version, please enable `auto_upgrade_dependencies` flag or upgrade manually."
                );
            }
        }
        Ok(())
    }

    fn check(&self) -> Result<bool>;

    fn upgrade(&self, fvm_install_mode: FvmInstallMode) -> Result<()>;
}

struct DartUpgrader<'a> {
    repository: DartRepository,
    base_dir: &'a Path,
}

impl<'a> DartUpgrader<'a> {
    fn new(base_dir: &'a Path) -> Result<Self> {
        Ok(Self {
            repository: DartRepository::from_path(base_dir)?,
            base_dir,
        })
    }
}

impl Upgrader for DartUpgrader<'_> {
    fn check(&self) -> Result<bool> {
        Ok(self
            .repository
            .has_specified_and_installed(
                "calivene",
                DartDependencyMode::Main,
                &VersionReq::from_str(concat!("=", env!("CARGO_PKG_VERSION")))?,
            )
            .is_ok())
    }

    fn upgrade(&self, fvm_install_mode: FvmInstallMode) -> Result<()> {
        log::info!("Auto upgrade Dart dependency");
        // This shell-command forwarding path is exercised by integration workflows; llvm-cov
        // does not see the external Dart command behavior as meaningful Rust coverage.
        // calivene-coverage:ignore-start
        pub_add_dependency_calivene(false, Some(self.base_dir), fvm_install_mode)
        // calivene-coverage:ignore-end
    }
}

struct RustUpgrader<'a> {
    requirement: Option<String>,
    target_name: Option<String>,
    base_dir: &'a Path,
}

impl<'a> RustUpgrader<'a> {
    fn new(base_dir: &'a Path) -> Result<Self> {
        let path = base_dir.join("Cargo.toml");
        let manifest: Value = decode_with(&fs::read(&path)?, Toml)
            .map_err(json_error)
            .with_context(|| format!("Cannot parse {}", path.display()))?;
        let (target_name, dependency) = Self::get_dependency(&manifest, "calivene")?;
        let requirement = dependency
            .as_str()
            .or_else(|| dependency.get("version").and_then(Value::as_str))
            .filter(|_| {
                ["path", "git", "workspace"]
                    .iter()
                    .all(|key| dependency.get(key).is_none())
            })
            .map(str::to_owned);

        Ok(Self {
            requirement,
            target_name: target_name.map(str::to_owned),
            base_dir,
        })
    }

    fn get_dependency<'manifest>(
        manifest: &'manifest Value,
        package_name: &str,
    ) -> Result<(Option<&'manifest str>, &'manifest Value)> {
        if let Some(dependency) = manifest
            .get("dependencies")
            .and_then(|table| table.get(package_name))
        {
            return Ok((None, dependency));
        }
        manifest
            .get("target")
            .and_then(Value::as_object)
            .and_then(|targets| {
                targets.iter().find_map(|(name, target)| {
                    let dependency = target.get("dependencies")?.get(package_name)?;
                    Some((Some(name), dependency))
                })
            })
            .ok_or_else(|| anyhow!("{package_name} not found in Cargo.toml dependencies"))
    }
}

impl Upgrader for RustUpgrader<'_> {
    fn check(&self) -> Result<bool> {
        Ok(self
            .requirement
            .as_deref()
            .is_none_or(|requirement| requirement == concat!("=", env!("CARGO_PKG_VERSION"))))
    }

    fn upgrade(&self, _fvm_install_mode: FvmInstallMode) -> Result<()> {
        log::info!("Auto upgrade Rust dependency");

        let mut args = vec![concat!("calivene@=", env!("CARGO_PKG_VERSION"))];

        let target = self
            .target_name
            .as_ref()
            .map(|name| format!("--target={name}"));

        if let Some(target) = &target {
            args.push(target);
        }

        cargo_add(&args, self.base_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::polisher::internal_config::PolisherInternalConfig;
    use std::cell::Cell;
    use tempfile::tempdir;

    struct RecordingUpgrader {
        check_result: Result<bool>,
        upgrade_result: Result<()>,
        forwarded_mode: Cell<Option<FvmInstallMode>>,
    }

    impl Upgrader for RecordingUpgrader {
        fn check(&self) -> Result<bool> {
            match &self.check_result {
                Ok(value) => Ok(*value),
                Err(error) => Err(anyhow!(error.to_string())),
            }
        }

        fn upgrade(&self, fvm_install_mode: FvmInstallMode) -> Result<()> {
            self.forwarded_mode.set(Some(fvm_install_mode));
            match &self.upgrade_result {
                Ok(()) => Ok(()),
                Err(error) => Err(anyhow!(error.to_string())),
            }
        }
    }

    fn config(enable_auto_upgrade: bool) -> PolisherInternalConfig {
        let temp_dir = tempdir().unwrap();
        PolisherInternalConfig {
            duplicated_c_output_path: vec![],
            dart_format_line_length: 80,
            dart_format: false,
            dart_fix: false,
            rust_format: false,
            add_mod_to_lib: false,
            build_runner: false,
            enable_build_runner_filter: false,
            web_enabled: false,
            dart_output: temp_dir.path().join("dart_output"),
            dart_root: temp_dir.path().join("dart_root"),
            rust_crate_dir: temp_dir.path().join("rust_crate"),
            rust_output_path: temp_dir.path().join("rust_output"),
            c_output_path: None,
            enable_auto_upgrade,
            fvm_install_mode: FvmInstallMode::Skip,
        }
    }

    #[test]
    fn upgrader_forwards_fvm_install_mode_from_config() {
        let config = config(true);
        let upgrader = RecordingUpgrader {
            check_result: Ok(false),
            upgrade_result: Ok(()),
            forwarded_mode: Cell::new(None),
        };

        upgrader.execute(&config).unwrap();

        assert_eq!(upgrader.forwarded_mode.get(), Some(FvmInstallMode::Skip));
    }

    /// Leaves a mismatched dependency untouched when automatic upgrades are disabled.
    #[test]
    fn test_upgrader_skips_upgrade_when_disabled() {
        let upgrader = RecordingUpgrader {
            check_result: Ok(false),
            upgrade_result: Ok(()),
            forwarded_mode: Cell::new(None),
        };

        upgrader.execute(&config(false)).unwrap();

        assert_eq!(upgrader.forwarded_mode.get(), None);
    }

    /// Does not upgrade a dependency that already has the current version.
    #[test]
    fn test_upgrader_skips_current_dependency() {
        let upgrader = RecordingUpgrader {
            check_result: Ok(true),
            upgrade_result: Ok(()),
            forwarded_mode: Cell::new(None),
        };

        upgrader.execute(&config(true)).unwrap();

        assert_eq!(upgrader.forwarded_mode.get(), None);
    }

    /// Propagates failures from dependency checking and upgrade commands.
    #[test]
    fn test_upgrader_propagates_check_and_upgrade_errors() {
        let check_error = RecordingUpgrader {
            check_result: Err(anyhow!("check failed")),
            upgrade_result: Ok(()),
            forwarded_mode: Cell::new(None),
        };
        let upgrade_error = RecordingUpgrader {
            check_result: Ok(false),
            upgrade_result: Err(anyhow!("upgrade failed")),
            forwarded_mode: Cell::new(None),
        };

        assert!(check_error.execute(&config(true)).is_err());
        assert!(upgrade_error.execute(&config(true)).is_err());
    }

    fn parse_manifest(text: &str) -> Value {
        decode_with(text.as_bytes(), Toml).unwrap()
    }

    #[test]
    fn respects_target_order_and_dependency_sources() {
        let dir = tempdir().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        fs::write(
            &manifest,
            r#"
            [target.'cfg(target_os = "windows")'.dependencies.calivene]
            version = "=0.2.0"
            features = ["a", "b"]
            [target.aarch64-unknown-linux-ohos.dependencies]
            calivene = "=0.1.0"
        "#,
        )
        .unwrap();
        let upgrader = RustUpgrader::new(dir.path()).unwrap();
        assert_eq!(
            upgrader.target_name.as_deref(),
            Some(r#"cfg(target_os = "windows")"#)
        );
        assert_eq!(upgrader.requirement.as_deref(), Some("=0.2.0"));

        for source in [
            "path = '../local'",
            "git = 'https://example.org/pkg'",
            "workspace = true",
        ] {
            fs::write(
                &manifest,
                format!("[dependencies]\ncalivene = {{ version = '=0.1.0', {source} }}\n"),
            )
            .unwrap();
            assert!(RustUpgrader::new(dir.path()).unwrap().requirement.is_none());
        }
    }

    #[test]
    fn test_get_dependency_from_target_specific_dependencies() {
        let manifest = parse_manifest(
            r#"
                [package]
                name = "demo"
                version = "0.1.0"
                edition = "2021"

                [target.x86_64-unknown-linux-gnu.dependencies]
                calivene = "=1.0.0"
            "#,
        );

        let (target_name, dependency) =
            RustUpgrader::get_dependency(&manifest, "calivene").unwrap();

        assert_eq!(target_name, Some("x86_64-unknown-linux-gnu"));
        assert_eq!(dependency.as_str(), Some("=1.0.0"));
    }

    #[test]
    fn test_get_dependency_prefers_root_dependencies() {
        let manifest = parse_manifest(
            r#"
                [package]
                name = "demo"
                version = "0.1.0"
                edition = "2021"

                [dependencies]
                calivene = "=2.0.0"

                [target.x86_64-unknown-linux-gnu.dependencies]
                calivene = "=1.0.0"
            "#,
        );

        let (target_name, dependency) =
            RustUpgrader::get_dependency(&manifest, "calivene").unwrap();

        assert_eq!(target_name, None);
        assert_eq!(dependency.as_str(), Some("=2.0.0"));
    }

    /// Reports a manifest that does not declare calivene.
    #[test]
    fn test_get_dependency_reports_missing_dependency() {
        let manifest = parse_manifest(
            r#"
                [package]
                name = "demo"
                version = "0.1.0"
                edition = "2021"
            "#,
        );

        assert!(RustUpgrader::get_dependency(&manifest, "calivene").is_err());
    }

    /// Distinguishes current and old Rust dependency requirements.
    #[test]
    fn test_rust_upgrader_checks_current_and_old_versions() {
        let temp_dir = tempdir().unwrap();
        let current_dir = temp_dir.path().join("current");
        let old_dir = temp_dir.path().join("old");
        std::fs::create_dir_all(&current_dir).unwrap();
        std::fs::create_dir_all(&old_dir).unwrap();
        std::fs::write(
            current_dir.join("Cargo.toml"),
            format!(
                "[package]\nname = \"current\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ncalivene = \"={}\"\n",
                env!("CARGO_PKG_VERSION")
            ),
        )
        .unwrap();
        std::fs::write(
            old_dir.join("Cargo.toml"),
            "[package]\nname = \"old\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ncalivene = \"=0.0.1\"\n",
        )
        .unwrap();

        assert!(RustUpgrader::new(&current_dir).unwrap().check().unwrap());
        assert!(!RustUpgrader::new(&old_dir).unwrap().check().unwrap());
    }
}
