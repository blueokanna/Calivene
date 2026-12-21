// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `collection_equality.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use std::collections::{HashMap, HashSet};

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: dart_collection_deep_equality")
)]
pub struct StructWithDeepCollectionEqualityTwinSyncSse {
    pub list: Vec<String>,
    pub map: HashMap<String, String>,
    pub set_values: HashSet<String>,
    pub optional_list: Option<Vec<String>>,
    pub bytes: Vec<u8>,
    pub fixed_bytes: [u8; 3],
}

pub struct StructWithShallowCollectionEqualityTwinSyncSse {
    pub list: Vec<String>,
    pub map: HashMap<String, String>,
    pub set_values: HashSet<String>,
    pub optional_list: Option<Vec<String>>,
    pub bytes: Vec<u8>,
    pub fixed_bytes: [u8; 3],
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn echo_struct_with_deep_collection_equality_twin_sync_sse(
    value: StructWithDeepCollectionEqualityTwinSyncSse,
) -> StructWithDeepCollectionEqualityTwinSyncSse {
    value
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn echo_struct_with_shallow_collection_equality_twin_sync_sse(
    value: StructWithShallowCollectionEqualityTwinSyncSse,
) -> StructWithShallowCollectionEqualityTwinSyncSse {
    value
}
