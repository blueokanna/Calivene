// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

#![allow(unused_variables)]

pub use calivene_example_pure_dart_example_external_lib::{
    SimpleOpaqueExternalStructWithMethod, SimpleTranslatableExternalStructWithMethod,
};

#[cfg_attr(
    calivene_expand,
    allow(reason = "calivene: mirror(SimpleTranslatableExternalStructWithMethod)")
)]
pub struct _SimpleTranslatableExternalStructWithMethod {
    pub a: String,
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl SimpleTranslatableExternalStructWithMethod {
    pub fn simple_external_method(&self) -> String {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl SimpleOpaqueExternalStructWithMethod {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new(a: String) -> Self {}

    pub fn simple_external_method(&self) -> String {}
}
