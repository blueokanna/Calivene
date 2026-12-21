use super::IntegrateConfig;
use crate::integration::utils::{overlay_dir, replace_file_content};
use crate::library::misc::{IntegrationBackend, Template};
use crate::utils::dart_repository::decode_project_yaml;
use anyhow::{Context, Result};
use include_dir::{Dir, include_dir};
use itertools::Itertools;
use log::warn;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub(super) fn material_import_for_project(
    dart_root: &Path,
    template: Template,
    include_ohos: bool,
) -> Result<&'static str> {
    if include_ohos {
        return Ok(
            "// Keep the legacy Material API for the older OHOS Flutter fork.\n\
                   // ignore: deprecated_member_use\n\
                   import 'package:flutter/material.dart';",
        );
    }

    let app_root = match template {
        Template::App => dart_root.to_owned(),
        Template::Plugin => dart_root.join("example"),
    };
    let pubspec_path = app_root.join("pubspec.yaml");
    let pubspec: nextjson::Value = decode_project_yaml(&std::fs::read(&pubspec_path)?)
        .map_err(crate::utils::nson::json_error)
        .with_context(|| format!("Cannot parse {}", pubspec_path.display()))?;
    if pubspec["dependencies"].get("material_ui").is_some() {
        return Ok("import 'package:material_ui/material_ui.dart';");
    }

    // Older Flutter templates and existing apps can still use the built-in API.
    Ok("// This project uses Flutter's built-in Material API.\n\
        // ignore: deprecated_member_use\n\
        import 'package:flutter/material.dart';")
}

fn execute_overlay_dir(
    current_reference_dir: &Dir,
    replacements: &HashMap<&'static str, &str>,
    dart_root: &Path,
    config: &IntegrateConfig,
    comment_out_files: Option<&[String]>,
    include_ohos: bool,
) -> Result<()> {
    overlay_dir(
        current_reference_dir,
        replacements,
        dart_root,
        &|target_path, reference_content, existing_content| {
            modify_file(
                target_path.into(),
                reference_content,
                existing_content,
                replacements,
                config.enable_local_dependency,
                config.integration_backend,
                comment_out_files,
            )
        },
        &|path| {
            filter_file(
                path,
                config.enable_write_lib,
                config.enable_integration_test,
                include_ohos,
            )
        },
    )
}

pub(super) fn execute_overlay_templates(
    replacements: &HashMap<&'static str, &str>,
    dart_root: &Path,
    config: &IntegrateConfig,
    include_ohos: bool,
    dart_package_name: &str,
) -> Result<()> {
    execute_overlay_dir(
        &TemplateDirs::SHARED_SHARED,
        replacements,
        dart_root,
        config,
        None,
        include_ohos,
    )?;

    let (shared_template_dir, comment_out_files) = match &config.template {
        Template::App => (&TemplateDirs::SHARED_APP, vec!["main.dart".to_string()]),
        Template::Plugin => (
            &TemplateDirs::SHARED_PLUGIN,
            vec![format!("{dart_package_name}.dart")],
        ),
    };
    execute_overlay_dir(
        shared_template_dir,
        replacements,
        dart_root,
        config,
        Some(&comment_out_files),
        include_ohos,
    )?;

    if let Some(dir) = backend_shared_template_dir(config.integration_backend) {
        execute_overlay_dir(dir, replacements, dart_root, config, None, include_ohos)?;
    }

    if let Some(dir) = backend_template_dir(config.integration_backend, config.template) {
        execute_overlay_dir(dir, replacements, dart_root, config, None, include_ohos)?;
    }

    Ok(())
}

fn backend_shared_template_dir(
    integration_backend: IntegrationBackend,
) -> Option<&'static Dir<'static>> {
    match integration_backend {
        IntegrationBackend::Cargokit => None,
        IntegrationBackend::NativeAssets => Some(&TemplateDirs::NATIVE_ASSETS_SHARED),
    }
}

fn backend_template_dir(
    integration_backend: IntegrationBackend,
    template: Template,
) -> Option<&'static Dir<'static>> {
    match (integration_backend, template) {
        (IntegrationBackend::Cargokit, Template::App) => Some(&TemplateDirs::CARGOKIT_APP),
        (IntegrationBackend::Cargokit, Template::Plugin) => Some(&TemplateDirs::CARGOKIT_PLUGIN),
        (IntegrationBackend::NativeAssets, Template::App) => None,
        (IntegrationBackend::NativeAssets, Template::Plugin) => {
            Some(&TemplateDirs::NATIVE_ASSETS_PLUGIN)
        }
    }
}

pub(super) fn compute_replacements<'a>(
    config: &'a IntegrateConfig,
    dart_package_name: &'a str,
    rust_crate_name: &'a str,
    include_ohos: bool,
) -> HashMap<&'static str, &'a str> {
    let mut replacements = HashMap::new();
    replacements.insert("REPLACE_ME_DART_PACKAGE_NAME", dart_package_name);
    replacements.insert("REPLACE_ME_RUST_CRATE_NAME", rust_crate_name);
    replacements.insert("REPLACE_ME_RUST_CRATE_DIR", config.rust_crate_dir.as_str());
    replacements.insert("REPLACE_ME_CALIVENE_VERSION", env!("CARGO_PKG_VERSION"));

    let rust_calivene_dependency = if config.enable_local_dependency {
        r#"{ path = "../../.." }"#
    } else {
        concat!(r#""="#, env!("CARGO_PKG_VERSION"), r#"""#)
    };
    replacements.insert(
        "REPLACE_ME_RUST_CALIVENE_DEPENDENCY",
        rust_calivene_dependency,
    );

    replacements.insert("Cargo.toml.template", "Cargo.toml");
    replacements.insert("Cargo.lock.template", "Cargo.lock");
    replacements.insert(
        "REPLACE_ME_OHOS_PLUGIN_PLATFORM_TEXT",
        if include_ohos {
            "\n      ohos:\n        ffiPlugin: true"
        } else {
            ""
        },
    );

    replacements
}

fn modify_file(
    target_path: PathBuf,
    reference_content: &[u8],
    existing_content: Option<Vec<u8>>,
    replacements: &HashMap<&str, &str>,
    enable_local_dependency: bool,
    integration_backend: IntegrationBackend,
    comment_out_files: Option<&[String]>,
) -> Option<(PathBuf, Vec<u8>)> {
    if let Some(existing_content) = existing_content {
        if let (Some(file_name), Some(files)) = (
            target_path.file_name().and_then(|e| e.to_str()),
            comment_out_files,
        ) && files.contains(&file_name.to_owned())
        {
            return comment_out_existing_file_and_write_template(
                existing_content,
                target_path,
                &replace_file_content(reference_content, replacements),
            );
        }
        // We do not care about this warning
        // calivene-coverage:ignore-start
        let message = compute_existing_file_warning(&target_path, integration_backend);
        warn!("{message}");
        return None;
        // calivene-coverage:ignore-end
    }

    if target_path
        .ancestors()
        .any(|p| p.ends_with("cargokit/build_tool/calivene_config"))
    {
        return Some((target_path, reference_content.to_vec()));
    }
    let src = replace_file_content(reference_content, replacements);
    if target_path.iter().contains(&OsStr::new("cargokit"))
        && let Some(comments) = compute_cargokit_comments(&target_path)
    {
        return Some((target_path, [comments.as_bytes(), &src].concat()));
    }

    if target_path.iter().contains(&OsStr::new("calivene.yaml")) {
        let mut ans = String::from_utf8(src).unwrap();
        if enable_local_dependency {
            ans += "\nlocal: true\n";
        }
        return Some((target_path, ans.as_bytes().to_owned()));
    }

    Some((target_path, src))
}

fn comment_out_existing_file_and_write_template(
    existing_content: Vec<u8>,
    path: PathBuf,
    src: &[u8],
) -> Option<(PathBuf, Vec<u8>)> {
    let existing_content = String::from_utf8(existing_content);
    let commented_existing_content = existing_content
        .map(|x| {
            format!(
                "// The original content is temporarily commented out to allow generating a self-contained demo - feel free to uncomment later.\n\n{}\n\n",
                x.split('\n').map(|line| format!("// {line}")).join("\n")
            )
        })
        .unwrap_or_default();
    Some((path, [commented_existing_content.as_bytes(), src].concat()))
}

fn compute_existing_file_warning(path: &Path, integration_backend: IntegrationBackend) -> String {
    if integration_backend == IntegrationBackend::NativeAssets && path.ends_with("hook/build.dart")
    {
        return "Native Assets integration did not modify the existing hook/build.dart. Add CaliveneNativeAssetsBuilder to your build hook manually; see https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/integrate/03-native-assets.md.".to_owned();
    }

    format!(
        "Skip writing to {path:?} because file already exists. It is suggested to remove that file before running this command to apply the full template."
    )
}

fn filter_file(
    path: &Path,
    enable_write_lib: bool,
    enable_integration_test: bool,
    include_ohos: bool,
) -> bool {
    if path.iter().any(|component| {
        [
            ".dart_tool",
            ".cxx",
            ".git",
            ".github",
            "build",
            "coverage",
            "target",
        ]
        .iter()
        .any(|name| component == OsStr::new(name))
    }) {
        return false;
    }
    if path.iter().contains(&OsStr::new("ohos")) && !include_ohos {
        return false;
    }

    if path.iter().contains(&OsStr::new("cargokit")) {
        return !["docs", "test"].contains(&file_name(path));
    }

    if !enable_write_lib {
        if path.iter().contains(&OsStr::new("rust_builder")) {
            return true;
        }
        if path.iter().contains(&OsStr::new("android"))
            || path.iter().contains(&OsStr::new("ios"))
            || path.iter().contains(&OsStr::new("windows"))
            || path.iter().contains(&OsStr::new("macos"))
            || path.iter().contains(&OsStr::new("linux"))
            || path.iter().contains(&OsStr::new("ohos"))
            || path.iter().contains(&OsStr::new("lib"))
            || path
                .iter()
                .contains(&OsStr::new("REPLACE_ME_RUST_CRATE_DIR"))
            || path.iter().contains(&OsStr::new("calivene.yaml"))
        {
            return false;
        }
    }

    !(!enable_integration_test
        && (path.iter().contains(&OsStr::new("integration_test"))
            || path.iter().contains(&OsStr::new("test_driver"))))
}

fn compute_cargokit_comments(path: &Path) -> Option<String> {
    if file_name(path) == ".gitignore" {
        return None;
    }

    let comment_leading = match file_extension(path) {
        "dart" => "//",
        "gradle" | "" => "///",
        "md" => return None,
        "yaml" | "toml" => "#",
        // Do not add prelude for `sh`, since it can contain things like `#!/bin/bash`
        // which must be at first line
        "lock" | "cmake" | "sh" | "ps1" | "cmd" | "wasm" => return None,
        // calivene-coverage:ignore-start
        ext => unreachable!("unexpected file extension for path={:?} ext={}", path, ext),
        // calivene-coverage:ignore-end
    };

    Some(
        (CARGOKIT_PRELUDE.iter())
            .map(|line| format!("{comment_leading} {line}"))
            .join("\n")
            + "\n\n",
    )
}

fn file_name(p: &Path) -> &str {
    p.file_name().unwrap().to_str().unwrap()
}

fn file_extension(p: &Path) -> &str {
    p.extension().unwrap_or_default().to_str().unwrap()
}

const CARGOKIT_PRELUDE: &[&str] = &[
    "This is copied from Cargokit (which is the official way to use it currently)", //
    "Details: https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/integrate/02-builtin.md",
];

struct TemplateDirs;

impl TemplateDirs {
    const SHARED_SHARED: Dir<'static> =
        include_dir!("$CARGO_MANIFEST_DIR/codegen/assets/integration_template/shared/shared");
    const SHARED_APP: Dir<'static> =
        include_dir!("$CARGO_MANIFEST_DIR/codegen/assets/integration_template/shared/app");
    const SHARED_PLUGIN: Dir<'static> =
        include_dir!("$CARGO_MANIFEST_DIR/codegen/assets/integration_template/shared/plugin");
    const CARGOKIT_APP: Dir<'static> = include_dir!("$OUT_DIR/cargokit/app");
    const CARGOKIT_PLUGIN: Dir<'static> = include_dir!("$OUT_DIR/cargokit/plugin");
    const NATIVE_ASSETS_SHARED: Dir<'static> = include_dir!(
        "$CARGO_MANIFEST_DIR/codegen/assets/integration_template/native_assets/shared"
    );
    const NATIVE_ASSETS_PLUGIN: Dir<'static> = include_dir!(
        "$CARGO_MANIFEST_DIR/codegen/assets/integration_template/native_assets/plugin"
    );
}

#[cfg(test)]
mod tests {
    use super::{
        backend_shared_template_dir, backend_template_dir, compute_existing_file_warning,
        compute_replacements, execute_overlay_templates, filter_file, material_import_for_project,
        modify_file,
    };
    use crate::integration::integrator::IntegrateConfig;
    use crate::library::misc::{FvmInstallMode, IntegrationBackend, Template};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    fn config(template: Template, integration_backend: IntegrationBackend) -> IntegrateConfig {
        IntegrateConfig {
            enable_write_lib: true,
            enable_integration_test: true,
            enable_dart_fix: false,
            enable_dart_format: false,
            enable_local_dependency: false,
            rust_crate_name: None,
            rust_crate_dir: "rust".to_owned(),
            template,
            integration_backend,
            platforms: None,
            fvm_install_mode: FvmInstallMode::Skip,
        }
    }

    /// Maps all integration backend and template combinations to their overlay directories.
    #[test]
    fn backend_template_dirs_cover_all_backend_and_template_combinations() {
        assert!(backend_shared_template_dir(IntegrationBackend::Cargokit).is_none());
        assert!(backend_shared_template_dir(IntegrationBackend::NativeAssets).is_some());
        assert!(backend_template_dir(IntegrationBackend::Cargokit, Template::App).is_some());
        assert!(backend_template_dir(IntegrationBackend::Cargokit, Template::Plugin).is_some());
        assert!(backend_template_dir(IntegrationBackend::NativeAssets, Template::App).is_none());
        assert!(backend_template_dir(IntegrationBackend::NativeAssets, Template::Plugin).is_some());
    }

    /// Selects the app or plugin example's declared Material API, retaining older SDKs and OHOS.
    #[test]
    fn material_import_respects_project_dependencies_and_ohos() {
        for template in [Template::App, Template::Plugin] {
            for modern in [false, true] {
                let temp = tempfile::tempdir().unwrap();
                let app_root = match template {
                    Template::App => temp.path().to_owned(),
                    Template::Plugin => temp.path().join("example"),
                };
                std::fs::create_dir_all(&app_root).unwrap();
                let dependency = if modern {
                    "  material_ui: ^1.1.0\n"
                } else {
                    ""
                };
                std::fs::write(
                    app_root.join("pubspec.yaml"),
                    format!("dependencies:\n  flutter:\n    sdk: flutter\n{dependency}"),
                )
                .unwrap();
                let actual = material_import_for_project(temp.path(), template, false).unwrap();
                if modern {
                    assert_eq!(actual, "import 'package:material_ui/material_ui.dart';");
                } else {
                    assert!(actual.contains("import 'package:flutter/material.dart';"));
                }
                let ohos = material_import_for_project(temp.path(), template, true).unwrap();
                assert!(ohos.contains("older OHOS Flutter fork"));
                assert!(ohos.contains("import 'package:flutter/material.dart';"));
                assert!(!ohos.contains("package:material_ui"));
            }
        }
    }

    /// Builds release and local-dependency replacement maps with the OHOS platform text.
    #[test]
    fn compute_replacements_selects_dependency_and_ohos_variants() {
        let mut release_config = config(Template::Plugin, IntegrationBackend::Cargokit);
        release_config.rust_crate_dir = "native/rust".to_owned();
        let release = compute_replacements(&release_config, "dart_package", "rust_crate", false);
        assert_eq!(release["REPLACE_ME_RUST_CRATE_DIR"], "native/rust");
        assert_eq!(
            release["REPLACE_ME_RUST_CALIVENE_DEPENDENCY"],
            format!(r#""={}""#, env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(release["REPLACE_ME_OHOS_PLUGIN_PLATFORM_TEXT"], "");

        let mut local_config = config(Template::Plugin, IntegrationBackend::Cargokit);
        local_config.enable_local_dependency = true;
        let local = compute_replacements(&local_config, "dart_package", "rust_crate", true);
        assert_eq!(
            local["REPLACE_ME_RUST_CALIVENE_DEPENDENCY"],
            r#"{ path = "../../.." }"#
        );
        assert_eq!(
            local["REPLACE_ME_OHOS_PLUGIN_PLATFORM_TEXT"],
            "\n      ohos:\n        ffiPlugin: true"
        );
    }

    /// Keeps an existing non-commented file unchanged instead of overwriting it.
    #[test]
    fn modify_file_skips_existing_file_without_commenting_rule() {
        assert!(
            modify_file(
                PathBuf::from("lib/existing.dart"),
                b"template",
                Some(b"existing".to_vec()),
                &HashMap::new(),
                false,
                IntegrationBackend::Cargokit,
                None,
            )
            .is_none()
        );
    }

    /// Comments an existing selected file before appending its generated template.
    #[test]
    fn modify_file_comments_selected_existing_file() {
        let actual = modify_file(
            PathBuf::from("lib/main.dart"),
            b"generated",
            Some(b"void main() {}\n".to_vec()),
            &HashMap::new(),
            false,
            IntegrationBackend::Cargokit,
            Some(&["main.dart".to_owned()]),
        )
        .unwrap();

        assert_eq!(actual.0, PathBuf::from("lib/main.dart"));
        assert!(
            String::from_utf8(actual.1)
                .unwrap()
                .contains("// void main() {}")
        );
    }

    /// Adds Cargokit's prelude only to comment-compatible copied files.
    #[test]
    fn modify_file_adds_cargokit_header_but_preserves_shell_files() {
        let dart = modify_file(
            PathBuf::from("cargokit/lib/build.dart"),
            b"generated",
            None,
            &HashMap::new(),
            false,
            IntegrationBackend::Cargokit,
            None,
        )
        .unwrap();
        assert!(
            String::from_utf8(dart.1)
                .unwrap()
                .starts_with("// This is copied from Cargokit")
        );

        let shell = modify_file(
            PathBuf::from("cargokit/build_pod.sh"),
            b"#!/bin/sh\n",
            None,
            &HashMap::new(),
            false,
            IntegrationBackend::Cargokit,
            None,
        )
        .unwrap();
        assert_eq!(shell.1, b"#!/bin/sh\n");
    }

    /// Adds the local integration setting only when local dependencies are enabled.
    #[test]
    fn modify_file_configures_local_yaml_independently() {
        let local = modify_file(
            PathBuf::from("calivene.yaml"),
            b"rust_input: rust/src/api.rs\n",
            None,
            &HashMap::new(),
            true,
            IntegrationBackend::Cargokit,
            None,
        )
        .unwrap();
        assert_eq!(local.1, b"rust_input: rust/src/api.rs\n\nlocal: true\n");

        let release = modify_file(
            PathBuf::from("calivene.yaml"),
            b"rust_input: rust/src/api.rs\n",
            None,
            &HashMap::new(),
            false,
            IntegrationBackend::Cargokit,
            None,
        )
        .unwrap();
        assert_eq!(release.1, b"rust_input: rust/src/api.rs\n");
    }

    /// Applies each embedded backend and template combination to its distinct sentinel files.
    #[test]
    fn execute_overlay_templates_selects_each_backend_template_directory() {
        for (template, integration_backend, present_paths, absent_paths) in [
            (
                Template::App,
                IntegrationBackend::Cargokit,
                &["rust_builder/cargokit/build_tool/pubspec.yaml"][..],
                &["cargokit/build_tool/pubspec.yaml", "hook/build.dart"][..],
            ),
            (
                Template::Plugin,
                IntegrationBackend::Cargokit,
                &["cargokit/build_tool/pubspec.yaml"][..],
                &[
                    "rust_builder/cargokit/build_tool/pubspec.yaml",
                    "hook/build.dart",
                ][..],
            ),
            (
                Template::App,
                IntegrationBackend::NativeAssets,
                &["hook/build.dart", "rust/rust-toolchain.toml"][..],
                &["cargokit/build_tool/pubspec.yaml", "README.md"][..],
            ),
            (
                Template::Plugin,
                IntegrationBackend::NativeAssets,
                &["hook/build.dart", "rust/rust-toolchain.toml", "README.md"][..],
                &["cargokit/build_tool/pubspec.yaml"][..],
            ),
        ] {
            let temp_dir = tempfile::tempdir().unwrap();
            let config = config(template, integration_backend);
            let replacements = compute_replacements(&config, "demo", "demo_rust", false);

            execute_overlay_templates(&replacements, temp_dir.path(), &config, false, "demo")
                .unwrap();

            let main_path = match template {
                Template::App => "lib/main.dart",
                Template::Plugin => "example/lib/main.dart",
            };
            let main = std::fs::read_to_string(temp_dir.path().join(main_path)).unwrap();
            assert!(main.contains("import 'package:material_ui/material_ui.dart';"));
            assert!(!main.contains("import 'package:flutter/material.dart';"));

            if integration_backend == IntegrationBackend::Cargokit {
                let tool = temp_dir.path().join(present_paths[0]);
                let build_tool = tool.parent().unwrap();
                assert!(
                    build_tool
                        .parent()
                        .unwrap()
                        .join("run_build_tool.dart")
                        .is_file()
                );
                let package = build_tool.join("calivene_config");
                let embedded = backend_template_dir(integration_backend, template).unwrap();
                for file in [
                    "lib/calivene_config.wasm",
                    "lib/calivene_config.dart",
                    "pubspec.yaml",
                ] {
                    let path = package.join(file);
                    let bytes = std::fs::read(&path).unwrap();
                    let original = embedded
                        .get_file(path.strip_prefix(temp_dir.path()).unwrap())
                        .unwrap();
                    assert!(bytes == original.contents(), "altered {file}");
                    if file.ends_with(".wasm") {
                        assert!(bytes.starts_with(b"\0asm\x01\0\0\0"));
                    }
                }
            }
            for path in present_paths {
                assert!(temp_dir.path().join(path).is_file(), "missing {path}");
            }
            for path in absent_paths {
                assert!(!temp_dir.path().join(path).exists(), "unexpected {path}");
            }
        }
    }

    #[test]
    fn test_filter_file_excludes_ohos_when_not_enabled() {
        assert!(!filter_file(
            Path::new("rust_builder/ohos/src/main/module.json5"),
            true,
            true,
            false,
        ));
        assert!(!filter_file(
            Path::new("ohos/src/main/module.json5"),
            true,
            true,
            false,
        ));
    }

    #[test]
    fn test_filter_file_includes_ohos_when_enabled() {
        assert!(filter_file(
            Path::new("rust_builder/ohos/src/main/module.json5"),
            true,
            true,
            true,
        ));
        assert!(filter_file(
            Path::new("ohos/src/main/module.json5"),
            true,
            true,
            true,
        ));
    }

    #[test]
    fn test_filter_file_no_write_lib_excludes_enabled_ohos_platform_shell() {
        assert!(!filter_file(
            Path::new("ohos/src/main/module.json5"),
            false,
            true,
            true,
        ));
    }

    /// Excludes library, platform, and integration configuration files when library writing is disabled.
    #[test]
    fn test_filter_file_no_write_lib_excludes_general_library_paths() {
        for path in [
            "lib/demo.dart",
            "android/build.gradle",
            "ios/demo.podspec",
            "calivene.yaml",
            "REPLACE_ME_RUST_CRATE_DIR/Cargo.toml.template",
        ] {
            assert!(!filter_file(Path::new(path), false, true, true), "{path}");
        }
    }

    /// Excludes both integration-test directories when integration testing is disabled.
    #[test]
    fn test_filter_file_excludes_integration_test_paths_when_disabled() {
        assert!(!filter_file(
            Path::new("integration_test/simple_test.dart"),
            true,
            false,
            true,
        ));
        assert!(!filter_file(
            Path::new("test_driver/integration_test.dart"),
            true,
            false,
            true,
        ));
    }

    #[test]
    fn test_filter_file_excludes_cargokit_metadata() {
        assert!(!filter_file(
            Path::new("rust_builder/cargokit/.git"),
            true,
            true,
            true,
        ));
        assert!(!filter_file(
            Path::new("cargokit/.github"),
            true,
            true,
            true,
        ));
        assert!(!filter_file(Path::new("cargokit/docs"), true, true, true,));
        for dir in [".dart_tool", "build", "coverage"] {
            let path = Path::new("cargokit/build_tool").join(dir);
            assert!(!filter_file(&path, true, true, true));
        }
        assert!(filter_file(
            Path::new("cargokit/build_tool/pubspec.yaml"),
            true,
            true,
            true,
        ));
    }

    #[test]
    fn existing_native_assets_build_hook_has_actionable_warning() {
        assert_eq!(
            compute_existing_file_warning(
                Path::new("hook/build.dart"),
                IntegrationBackend::NativeAssets,
            ),
            "Native Assets integration did not modify the existing hook/build.dart. Add CaliveneNativeAssetsBuilder to your build hook manually; see https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/integrate/03-native-assets.md.",
        );
    }

    #[test]
    fn existing_native_assets_build_hook_is_preserved() {
        assert_eq!(
            modify_file(
                PathBuf::from("hook/build.dart"),
                b"generated hook",
                Some(b"existing hook".to_vec()),
                &HashMap::new(),
                false,
                IntegrationBackend::NativeAssets,
                None,
            ),
            None,
        );
    }

    #[test]
    fn other_native_assets_files_have_default_warning() {
        assert_eq!(
            compute_existing_file_warning(
                Path::new("lib/main.dart"),
                IntegrationBackend::NativeAssets,
            ),
            "Skip writing to \"lib/main.dart\" because file already exists. It is suggested to remove that file before running this command to apply the full template.",
        );
    }
}
