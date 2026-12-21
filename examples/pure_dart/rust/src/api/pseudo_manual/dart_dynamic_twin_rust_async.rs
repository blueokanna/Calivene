// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `dart_dynamic.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

// FRB_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sse", "sync sse", "rustAsync sse"], "skipPde": true}

use calivene::{DartDynamic, IntoDart};

pub async fn return_dart_dynamic_twin_rust_async() -> DartDynamic {
    vec!["foo".into_dart()].into_dart()
}
