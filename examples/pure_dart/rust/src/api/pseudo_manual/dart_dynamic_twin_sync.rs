// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `dart_dynamic.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sse", "sync sse", "rustAsync sse"], "skipPde": true}

use calivene::{DartDynamic, IntoDart};

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn return_dart_dynamic_twin_sync() -> DartDynamic {
    vec!["foo".into_dart()].into_dart()
}
