use crate::codegen::config::internal_config::ControllerInternalConfig;
use core::time::Duration;
use itertools::Itertools;
use log::{debug, warn};
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, Debouncer, new_debouncer};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

pub(super) fn run(
    config: &ControllerInternalConfig,
    run_inner: &impl Fn() -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    if config.watch {
        run_watch(
            run_inner,
            &config.watching_paths,
            &config.exclude_paths,
            config.max_count.unwrap_or(10000000),
        )
    } else {
        run_inner()
    }
}

fn run_watch(
    run_inner: &impl Fn() -> anyhow::Result<()>,
    watching_paths: &[PathBuf],
    exclude_paths: &[PathBuf],
    max_count: usize,
) -> anyhow::Result<()> {
    let (_watcher, fs_change_rx) = create_fs_watcher(watching_paths, exclude_paths.to_owned())?;

    for pass in 0..max_count {
        if let Err(e) = run_inner() {
            // We do not care about the warning message
            // calivene-coverage:ignore-start
            warn!("Error when running code generator: {e:?}");
            // calivene-coverage:ignore-end
        }

        if pass + 1 == max_count {
            break;
        }
        println!(
            "Watching file changes on {}...",
            watching_paths
                .iter()
                .map(|path| path.display())
                .format(", ")
        );
        fs_change_rx.recv()?;
    }

    Ok(())
}

fn create_fs_watcher(
    watching_paths: &[PathBuf],
    exclude_paths: Vec<PathBuf>,
) -> anyhow::Result<(Debouncer<RecommendedWatcher>, Receiver<()>)> {
    // ref: https://github.com/notify-rs/notify/blob/main/examples/monitor_raw.rs

    // One pending notification is enough to request a fresh generation pass.
    let (tx, rx) = std::sync::mpsc::sync_channel(1);

    let mut debouncer = new_debouncer(
        // Should not be too large, otherwise an event is only sent at the end of the interval
        Duration::from_millis(300),
        move |event: DebounceEventResult| {
            if is_event_interesting(&event, &exclude_paths) {
                debug!("See interesting file change: {event:?}");
                let _ = tx.try_send(());
            }
        },
    )?;

    for path in watching_paths {
        debouncer.watcher().watch(path, RecursiveMode::Recursive)?;
    }

    Ok((debouncer, rx))
}

fn is_event_interesting(event: &DebounceEventResult, exclude_paths: &[PathBuf]) -> bool {
    event.as_ref().is_ok_and(|events| {
        events.iter().any(|event| {
            !exclude_paths.contains(&event.path)
                && (exclude_paths.is_empty()
                    || !event
                        .path
                        .canonicalize()
                        .is_ok_and(|path| exclude_paths.contains(&path)))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify_debouncer_mini::{DebouncedEvent, DebouncedEventKind};
    use serial_test::serial;
    use std::fs;
    use std::sync::Mutex;
    use tempfile::tempdir;

    #[serial]
    /// Re-runs the generator after a watched file change.
    #[test]
    fn test_run_with_watch() -> anyhow::Result<()> {
        let temp_dir = tempdir()?;
        fs::create_dir_all(temp_dir.path().join("my_folder"))?;

        let run_inner_count = Mutex::new(0);

        run(
            &ControllerInternalConfig {
                watch: true,
                watching_paths: vec![temp_dir.path().join("my_folder")],
                exclude_paths: vec![],
                max_count: Some(2),
            },
            &|| {
                let mut run_inner_count = run_inner_count.lock().unwrap();
                *run_inner_count += 1;
                if *run_inner_count == 1 {
                    fs::write(
                        temp_dir.path().join("my_folder").join("input.rs"),
                        "content",
                    )?;
                }
                Ok(())
            },
        )?;

        assert_eq!(*run_inner_count.lock().unwrap(), 2);

        Ok(())
    }

    /// Runs the closure once without creating a filesystem watcher.
    #[test]
    fn runs_once_when_watch_is_disabled() -> anyhow::Result<()> {
        let run_inner_count = Mutex::new(0);

        run(
            &ControllerInternalConfig {
                watch: false,
                watching_paths: vec![],
                exclude_paths: vec![],
                max_count: None,
            },
            &|| {
                *run_inner_count.lock().unwrap() += 1;
                Ok(())
            },
        )?;

        assert_eq!(*run_inner_count.lock().unwrap(), 1);
        Ok(())
    }

    /// Filters excluded paths and rejects watcher errors deterministically.
    #[test]
    fn identifies_interesting_events_from_paths_and_errors() {
        let included_path = PathBuf::from("/included.dart");
        let excluded_path = PathBuf::from("/excluded.dart");
        let event = |path: PathBuf| {
            Ok(vec![DebouncedEvent {
                path,
                kind: DebouncedEventKind::Any,
            }])
        };

        let mut mixed = event(excluded_path.clone()).unwrap();
        mixed.extend(event(included_path.clone()).unwrap());
        assert!(is_event_interesting(
            &Ok(mixed),
            std::slice::from_ref(&excluded_path)
        ));
        assert!(!is_event_interesting(&Ok(vec![]), &[]));
        assert!(is_event_interesting(
            &event(included_path),
            std::slice::from_ref(&excluded_path)
        ));
        assert!(!is_event_interesting(
            &event(excluded_path.clone()),
            &[excluded_path]
        ));
        assert!(!is_event_interesting(
            &Err(notify::Error::generic("watch failed")),
            &[]
        ));
    }
}
