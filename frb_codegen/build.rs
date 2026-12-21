pub(super) fn run() {
    required_file_detector::run();
    #[cfg(not(test))]
    {
        let output =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("cargokit");
        if output.exists() {
            std::fs::remove_dir_all(&output).unwrap();
        }
        stage_cargokit(
            std::path::Path::new("frb_codegen/assets/integration_template/cargokit"),
            &output,
        )
        .expect("cannot prepare CargoKit templates");
    }
}

// include_dir! embeds everything it sees, even files filtered out at generation time.
pub(super) fn stage_cargokit(
    source: &std::path::Path,
    output: &std::path::Path,
) -> std::io::Result<()> {
    use std::fs;
    fs::create_dir_all(output)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        if matches!(
            name.to_str(),
            Some(
                ".dart_tool"
                    | ".cxx"
                    | ".gradle"
                    | ".git"
                    | ".github"
                    | "build"
                    | "coverage"
                    | "target"
                    | "docs"
                    | "test"
            )
        ) {
            continue;
        }
        let kind = entry.file_type()?;
        let target = output.join(name);
        if kind.is_dir() {
            stage_cargokit(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

mod required_file_detector {
    use std::path::{Path, PathBuf};

    const REQUIRED_ASSET_DIRS: [&str; 2] = [
        "frb_codegen/assets/integration_template/cargokit/app/rust_builder/cargokit",
        "frb_codegen/assets/integration_template/cargokit/plugin/cargokit",
    ];

    pub(super) fn run() {
        let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
        println!("cargo:rerun-if-changed=frb_codegen/assets");
        require_submodules(&manifest_dir);
        for dir in REQUIRED_ASSET_DIRS {
            let package = manifest_dir.join(dir).join("build_tool/calivene_config");
            for name in [
                "pubspec.yaml",
                "lib/calivene_config.dart",
                "lib/calivene_config.wasm",
            ] {
                assert!(
                    package.join(name).is_file(),
                    "Missing {dir}/build_tool/calivene_config/{name}. Run `dart tools/calivene_config/rebuild.dart` from the repository root."
                );
            }
            assert!(
                manifest_dir.join(dir).join("run_build_tool.dart").is_file(),
                "Missing {dir}/run_build_tool.dart"
            );
        }
    }

    pub(super) fn require_submodules(manifest_dir: &Path) {
        let missing = REQUIRED_ASSET_DIRS
            .into_iter()
            .filter(|dir| !is_populated(&manifest_dir.join(dir)))
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            panic!("{}", error_message(&missing));
        }
    }

    fn is_populated(dir: &Path) -> bool {
        dir.join("run_build_tool.sh").is_file()
    }

    fn error_message(missing: &[&str]) -> String {
        format!(
            "\n\n\
             Cargokit git submodules are missing or empty:\n\
             {}\n\n\
             These are embedded into the binary at compile time, so building now would\n\
             produce a `calivene_codegen` whose `create`/`integrate` output\n\
             is missing the cargokit build scripts.\n\n\
             To fix, run at the repository root:\n\
             \x20   git submodule update --init --recursive\n\n\
             (If you are building from a crates.io release rather than a git checkout,\n\
             this indicates a packaging problem; please report it.)\n",
            missing
                .iter()
                .map(|dir| format!("  - {dir}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}
