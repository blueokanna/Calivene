// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `dart_dynamic.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

// FRB_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sse", "sync sse", "rustAsync sse"], "skipPde": true}

use calivene::{DartDynamic, IntoDart};

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn return_dart_dynamic_twin_sync() -> DartDynamic {
    vec!["foo".into_dart()].into_dart()
}
