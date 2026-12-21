// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `collection_equality.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

use std::collections::{HashMap, HashSet};

#[cfg_attr(frb_expand, allow(reason = "frb: dart_collection_deep_equality"))]
pub struct StructWithDeepCollectionEqualityTwinSync {
    pub list: Vec<String>,
    pub map: HashMap<String, String>,
    pub set_values: HashSet<String>,
    pub optional_list: Option<Vec<String>>,
    pub bytes: Vec<u8>,
    pub fixed_bytes: [u8; 3],
}

pub struct StructWithShallowCollectionEqualityTwinSync {
    pub list: Vec<String>,
    pub map: HashMap<String, String>,
    pub set_values: HashSet<String>,
    pub optional_list: Option<Vec<String>>,
    pub bytes: Vec<u8>,
    pub fixed_bytes: [u8; 3],
}

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn echo_struct_with_deep_collection_equality_twin_sync(
    value: StructWithDeepCollectionEqualityTwinSync,
) -> StructWithDeepCollectionEqualityTwinSync {
    value
}

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn echo_struct_with_shallow_collection_equality_twin_sync(
    value: StructWithShallowCollectionEqualityTwinSync,
) -> StructWithShallowCollectionEqualityTwinSync {
    value
}
