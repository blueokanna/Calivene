// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `nextjson_type.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

use calivene::nextjson;

#[derive(Debug, Clone)]
pub struct FeatureNextJsonTwinRustAsync {
    pub data: nextjson::Value,
}

pub async fn handle_next_json_value_twin_rust_async(
    val: nextjson::Value,
) -> anyhow::Result<nextjson::Value> {
    Ok(val)
}

pub async fn handle_option_next_json_value_twin_rust_async(
    val: Option<nextjson::Value>,
) -> anyhow::Result<Option<nextjson::Value>> {
    Ok(val)
}

pub async fn handle_vec_next_json_value_twin_rust_async(
    val: Vec<nextjson::Value>,
) -> anyhow::Result<Vec<nextjson::Value>> {
    Ok(val)
}

pub async fn handle_map_next_json_value_twin_rust_async(
    val: std::collections::HashMap<String, nextjson::Value>,
) -> anyhow::Result<std::collections::HashMap<String, nextjson::Value>> {
    Ok(val)
}

pub async fn handle_nested_next_json_value_twin_rust_async(
    wrapper: FeatureNextJsonTwinRustAsync,
) -> anyhow::Result<FeatureNextJsonTwinRustAsync> {
    Ok(wrapper)
}
