// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `nextjson_type.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

use calivene::nextjson;

#[derive(Debug, Clone)]
pub struct FeatureNextJsonTwinSync {
    pub data: nextjson::Value,
}

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_next_json_value_twin_sync(val: nextjson::Value) -> anyhow::Result<nextjson::Value> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_option_next_json_value_twin_sync(
    val: Option<nextjson::Value>,
) -> anyhow::Result<Option<nextjson::Value>> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_vec_next_json_value_twin_sync(
    val: Vec<nextjson::Value>,
) -> anyhow::Result<Vec<nextjson::Value>> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_map_next_json_value_twin_sync(
    val: std::collections::HashMap<String, nextjson::Value>,
) -> anyhow::Result<std::collections::HashMap<String, nextjson::Value>> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_nested_next_json_value_twin_sync(
    wrapper: FeatureNextJsonTwinSync,
) -> anyhow::Result<FeatureNextJsonTwinSync> {
    Ok(wrapper)
}
