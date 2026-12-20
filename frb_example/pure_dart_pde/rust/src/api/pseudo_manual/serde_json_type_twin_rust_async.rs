// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `serde_json_type.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

use flutter_rust_bridge::nextjson;

#[derive(Debug, Clone)]
pub struct FeatureSerdeJsonTwinRustAsync {
    pub data: nextjson::Value,
}

pub async fn handle_serde_json_value_twin_rust_async(
    val: nextjson::Value,
) -> anyhow::Result<nextjson::Value> {
    Ok(val)
}

pub async fn handle_option_serde_json_value_twin_rust_async(
    val: Option<nextjson::Value>,
) -> anyhow::Result<Option<nextjson::Value>> {
    Ok(val)
}

pub async fn handle_vec_serde_json_value_twin_rust_async(
    val: Vec<nextjson::Value>,
) -> anyhow::Result<Vec<nextjson::Value>> {
    Ok(val)
}

pub async fn handle_map_serde_json_value_twin_rust_async(
    val: std::collections::HashMap<String, nextjson::Value>,
) -> anyhow::Result<std::collections::HashMap<String, nextjson::Value>> {
    Ok(val)
}

pub async fn handle_nested_serde_json_value_twin_rust_async(
    wrapper: FeatureSerdeJsonTwinRustAsync,
) -> anyhow::Result<FeatureSerdeJsonTwinRustAsync> {
    Ok(wrapper)
}
