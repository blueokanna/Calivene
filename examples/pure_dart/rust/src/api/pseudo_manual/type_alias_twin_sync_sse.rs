// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `type_alias.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use crate::auxiliary::sample_types::{EnumAlias, Id, MyStruct, StructAlias, UserIdAlias};

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_type_alias_id_twin_sync_sse(input: Id) -> Id {
    input
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_type_nest_alias_id_twin_sync_sse(input: UserIdAlias) -> Id {
    input
}

pub struct TestModelTwinSyncSse {
    pub id: Id,
    pub name: String,
    pub alias_enum: EnumAlias,
    pub alias_struct: MyStruct,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_type_alias_model_twin_sync_sse(input: Id) -> TestModelTwinSyncSse {
    TestModelTwinSyncSse {
        id: input,
        name: "TestModel".to_owned(),
        alias_enum: EnumAlias::False,
        alias_struct: StructAlias { content: true },
    }
}

// Regression for #3071: a generic type alias used in an exported signature must
// be expanded to its underlying `Result`, so the function is fallible and both
// the value and the Dart exception path are available.
pub enum GenericAliasErrorTwinSyncSse {
    Deliberate,
}

pub type AppResultTwinSyncSse<T> = std::result::Result<T, GenericAliasErrorTwinSyncSse>;

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_result_alias_ok_twin_sync_sse() -> AppResultTwinSyncSse<i32> {
    Ok(42)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_result_alias_err_twin_sync_sse() -> AppResultTwinSyncSse<i32> {
    Err(GenericAliasErrorTwinSyncSse::Deliberate)
}

pub type ChainedAppResultTwinSyncSse<T> = AppResultTwinSyncSse<T>;

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_result_alias_chained_ok_twin_sync_sse() -> ChainedAppResultTwinSyncSse<i32> {
    Ok(43)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_result_alias_chained_err_twin_sync_sse() -> ChainedAppResultTwinSyncSse<i32> {
    Err(GenericAliasErrorTwinSyncSse::Deliberate)
}

pub type FlexibleResultTwinSyncSse<T, E> = std::result::Result<T, E>;

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_result_alias_two_params_ok_twin_sync_sse(
) -> FlexibleResultTwinSyncSse<i32, GenericAliasErrorTwinSyncSse> {
    Ok(44)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_result_alias_two_params_err_twin_sync_sse(
) -> FlexibleResultTwinSyncSse<i32, GenericAliasErrorTwinSyncSse> {
    Err(GenericAliasErrorTwinSyncSse::Deliberate)
}

pub type OptionalAliasTwinSyncSse<T> = Option<T>;

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_option_alias_return_twin_sync_sse(input: i32) -> OptionalAliasTwinSyncSse<i32> {
    if input >= 0 {
        Some(input)
    } else {
        None
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn generic_option_alias_arg_twin_sync_sse(input: OptionalAliasTwinSyncSse<i32>) -> i32 {
    input.unwrap_or(-1)
}
