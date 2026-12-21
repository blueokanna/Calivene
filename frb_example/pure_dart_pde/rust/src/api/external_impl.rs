// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

// FRB_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

#![allow(unused_variables)]

pub use frb_example_pure_dart_example_external_lib::{
    SimpleOpaqueExternalStructWithMethod, SimpleTranslatableExternalStructWithMethod,
};

#[cfg_attr(
    frb_expand,
    allow(reason = "frb: mirror(SimpleTranslatableExternalStructWithMethod)")
)]
pub struct _SimpleTranslatableExternalStructWithMethod {
    pub a: String,
}

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl SimpleTranslatableExternalStructWithMethod {
    pub fn simple_external_method(&self) -> String {}
}

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl SimpleOpaqueExternalStructWithMethod {
    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn new(a: String) -> Self {}

    pub fn simple_external_method(&self) -> String {}
}
