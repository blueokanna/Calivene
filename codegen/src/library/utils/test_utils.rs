use crate::utils::path_utils::{normalize_windows_unc_path, path_to_string};
use log::debug;
use nextjson::Value;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::{env, fs};

pub(crate) fn get_test_fixture_dir(fixture_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("codegen/test_fixtures")
        .join(fixture_name)
        .canonicalize()
        .unwrap()
}

pub(crate) struct CurrentDirGuard(PathBuf);

impl CurrentDirGuard {
    pub(crate) fn change_to(path: &Path) -> anyhow::Result<Self> {
        let previous = env::current_dir()?;
        env::set_current_dir(path)?;
        Ok(Self(previous))
    }
}

impl Drop for CurrentDirGuard {
    fn drop(&mut self) {
        env::set_current_dir(&self.0).expect("restore current directory");
    }
}

/// "golden" means comparison tests
/// see, for example, https://api.flutter.dev/flutter/flutter_test/matchesGoldenFile.html
/// for more information
pub(crate) fn json_golden_test(
    actual: &Value,
    matcher_path: &Path,
    sanitizers: &[(String, String)],
) -> anyhow::Result<()> {
    let pretty = nextjson::to_string_pretty(actual).map_err(crate::utils::nson::json_error)?;
    let mut actual_str = pretty
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    for sanitizer in sanitizers.iter() {
        actual_str = actual_str.replace(&sanitizer.0, &sanitizer.1);
    }
    let actual: Value = nextjson::from_str(&actual_str).map_err(crate::utils::nson::json_error)?;
    debug!("json_golden_test sanitizers={sanitizers:?} actual:\n{actual_str}");

    raw_golden_test(
        actual,
        &actual_str,
        matcher_path,
        |x| nextjson::from_str(&x).map_err(crate::utils::nson::json_error),
        Some(assert_json_golden),
    )
}

fn assert_json_golden(expected: &Value, actual: &Value) {
    fn sorted(value: &Value) -> Value {
        match value {
            Value::Object(object) => {
                let mut entries = object.iter().collect::<Vec<_>>();
                entries.sort_unstable_by_key(|(key, _)| *key);
                let mut ordered = nextjson::Map::with_capacity(entries.len());
                for (key, value) in entries {
                    ordered.insert(key.to_owned(), sorted(value));
                }
                Value::Object(ordered)
            }
            Value::Array(values) => Value::Array(values.iter().map(sorted).collect()),
            other => other.clone(),
        }
    }
    pretty_assertions::assert_eq!(sorted(expected), sorted(actual));
}

pub(crate) fn text_golden_test(actual: String, matcher_path: &Path) -> anyhow::Result<()> {
    raw_golden_test(
        actual.clone(),
        &actual,
        matcher_path,
        // Otherwise tests in macos/linux passes but fails on windows
        |x| Ok(x.replace("\r\n", "\n")),
        Some(|expect, actual| {
            pretty_assertions::assert_str_eq!(expect, actual);
        }),
    )
}

fn raw_golden_test<T, F>(
    actual: T,
    actual_str: &str,
    matcher_path: &Path,
    deserializer: F,
    asserter: Option<fn(&T, &T)>,
) -> anyhow::Result<()>
where
    T: PartialEq + Debug,
    F: Fn(String) -> anyhow::Result<T>,
{
    // This is *test* utils, not a part of real codegen, so no need to consider coverage
    // calivene-coverage:ignore-start
    let expect = deserializer(if matcher_path.exists() {
        fs::read_to_string(matcher_path)?
    } else {
        "{}".to_string()
    })?;

    if enable_update_golden() {
        if actual != expect {
            debug!("write golden data");
            fs::write(matcher_path, actual_str)?;
        }
    } else {
        let asserter =
            asserter.unwrap_or(|expect, actual| pretty_assertions::assert_eq!(expect, actual));
        asserter(&expect, &actual);
    }

    Ok(())
    // calivene-coverage:ignore-end
}

fn enable_update_golden() -> bool {
    let env_var = env::var("UPDATE_GOLDEN")
        .ok()
        .or_else(|| env::var("UPDATE_GOLDENS").ok())
        .unwrap_or_default()
        .to_lowercase();
    env_var == "true" || env_var == "1"
}

pub(crate) fn create_path_sanitizers(test_fixture_dir: &Path) -> Vec<(String, String)> {
    vec![
        ("\\\\".into(), "/".into()),
        ("//?/".into(), "".into()),
        (
            normalize_windows_unc_path(&path_to_string(test_fixture_dir).unwrap())
                .replace('\\', "/"),
            "{the-working-directory}".to_owned(),
        ),
    ]
}
