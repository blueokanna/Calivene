use std::{fs, panic};

mod build {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/frb_codegen/build.rs"));

    pub(super) fn require_submodules(manifest_dir: &std::path::Path) {
        required_file_detector::require_submodules(manifest_dir);
    }
}

const APP_DIR: &str = "frb_codegen/assets/integration_template/cargokit/app/rust_builder/cargokit";
const PLUGIN_DIR: &str = "frb_codegen/assets/integration_template/cargokit/plugin/cargokit";

#[test]
fn accepts_the_populated_checkout() {
    build::run();
}

#[test]
fn stages_the_codec_without_embedding_dart_build_caches() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    let output = dir.path().join("output");
    for cache in ["build_tool/.dart_tool", "android/.gradle"] {
        fs::create_dir_all(source.join(cache)).unwrap();
        fs::write(source.join(cache).join("cache"), b"cache").unwrap();
    }
    fs::write(source.join("build_tool/config.wasm"), b"\0asm\xff").unwrap();
    build::stage_cargokit(&source, &output).unwrap();
    assert!(!output.join("build_tool/.dart_tool").exists());
    assert!(!output.join("android/.gradle").exists());
    assert_eq!(
        fs::read(output.join("build_tool/config.wasm")).unwrap(),
        b"\0asm\xff"
    );
}

#[test]
fn reports_each_missing_submodule_and_how_to_restore_it() {
    for missing in [&[APP_DIR][..], &[PLUGIN_DIR], &[APP_DIR, PLUGIN_DIR]] {
        let manifest_dir = tempfile::tempdir().unwrap();
        for dir in [APP_DIR, PLUGIN_DIR] {
            let dir_path = manifest_dir.path().join(dir);
            fs::create_dir_all(&dir_path).unwrap();
            if !missing.contains(&dir) {
                fs::write(dir_path.join("run_build_tool.sh"), "#!/bin/sh\n").unwrap();
            }
        }

        let error =
            panic::catch_unwind(|| build::require_submodules(manifest_dir.path())).unwrap_err();
        let message = error.downcast::<String>().unwrap();
        assert!(message.contains("Cargokit git submodules are missing or empty:"));
        assert!(message.contains("git submodule update --init --recursive"));
        let listed = message
            .lines()
            .filter_map(|line| line.strip_prefix("  - "))
            .collect::<Vec<_>>();
        assert_eq!(listed, missing);
    }
}
