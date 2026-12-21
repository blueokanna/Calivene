// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `rust_opaque.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"enableAll": true}

pub use crate::auxiliary::sample_types::{HideDataRaw, NonCloneDataRaw};
#[allow(unused_imports)]
use crate::calivene_generated::{RustOpaque, RustOpaqueMoi};
use anyhow::Result;
#[allow(unused_imports)]
use calivene::{opaque_dyn, RustOpaqueNom};
use std::fmt::Debug;
use std::ops::Deref;
pub use std::sync::{Mutex, RwLock};

pub struct HideDataTwinRustAsyncMoi(pub HideDataRaw);
pub struct NonCloneDataTwinRustAsyncMoi(pub NonCloneDataRaw);

/// Structure for testing the RustOpaque code generator.
/// CaliveneOpaqueReturn must be only return type.
/// CaliveneOpaqueReturn must not be used as an argument.
pub struct CaliveneOpaqueReturnTwinRustAsyncMoi;

/// Opaque types
pub trait DartDebugTwinRustAsyncMoi: Debug + Send + Sync {}
impl<T: Debug + Send + Sync> DartDebugTwinRustAsyncMoi for T {}

pub enum EnumOpaqueTwinRustAsyncMoi {
    Struct(crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>),
    Primitive(crate::calivene_generated::RustOpaqueMoi<i16>),
    TraitObj(crate::calivene_generated::RustOpaqueMoi<Box<dyn DartDebugTwinRustAsyncMoi>>),
    Mutex(crate::calivene_generated::RustOpaqueMoi<Mutex<HideDataTwinRustAsyncMoi>>),
    RwLock(crate::calivene_generated::RustOpaqueMoi<RwLock<HideDataTwinRustAsyncMoi>>),
    Nothing,
}

/// [`HideDataTwinRustAsyncMoi`] has private fields.
pub struct OpaqueNestedTwinRustAsyncMoi {
    pub first: crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>,
    // Randomly use postfix here once, in order to test they are equivalent (just type alias)
    pub second: crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn create_opaque_twin_rust_async_moi(
) -> crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi> {
    crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(HideDataRaw::new()))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn create_option_opaque_twin_rust_async_moi(
    opaque: Option<crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>>,
) -> Option<crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>> {
    opaque
}

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub async fn sync_create_opaque_twin_rust_async_moi() -> SyncReturn<crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>> {
//     SyncReturn(crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(HideDataRaw::new())))
// }

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn create_array_opaque_enum_twin_rust_async_moi() -> [EnumOpaqueTwinRustAsyncMoi; 5] {
    [
        EnumOpaqueTwinRustAsyncMoi::Struct(crate::calivene_generated::RustOpaqueMoi::new(
            HideDataTwinRustAsyncMoi(HideDataRaw::new()),
        )),
        EnumOpaqueTwinRustAsyncMoi::Primitive(crate::calivene_generated::RustOpaqueMoi::new(42)),
        EnumOpaqueTwinRustAsyncMoi::TraitObj(opaque_dyn!("String")),
        EnumOpaqueTwinRustAsyncMoi::Mutex(crate::calivene_generated::RustOpaqueMoi::new(
            Mutex::new(HideDataTwinRustAsyncMoi(HideDataRaw::new())),
        )),
        EnumOpaqueTwinRustAsyncMoi::RwLock(crate::calivene_generated::RustOpaqueMoi::new(
            RwLock::new(HideDataTwinRustAsyncMoi(HideDataRaw::new())),
        )),
    ]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn run_enum_opaque_twin_rust_async_moi(opaque: EnumOpaqueTwinRustAsyncMoi) -> String {
    match opaque {
        EnumOpaqueTwinRustAsyncMoi::Struct(s) => s.0.hide_data(),
        EnumOpaqueTwinRustAsyncMoi::Primitive(p) => format!("{:?}", p.deref()),
        EnumOpaqueTwinRustAsyncMoi::TraitObj(t) => format!("{:?}", t.deref()),
        EnumOpaqueTwinRustAsyncMoi::Mutex(m) => {
            format!("{:?}", m.lock().unwrap().0.hide_data())
        }
        EnumOpaqueTwinRustAsyncMoi::RwLock(r) => {
            format!("{:?}", r.read().unwrap().0.hide_data())
        }
        _ => "nothing".to_owned(),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn run_opaque_twin_rust_async_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>,
) -> String {
    opaque.0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn run_opaque_with_delay_twin_rust_async_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>,
) -> String {
    // If WASM + main thread (i.e. "sync"), the `sleep` cannot be used, which is a Rust / WASM limit.
    // (But if on native, or on WASM + async mode, it is OK)
    #[cfg(not(target_family = "wasm"))]
    std::thread::sleep(std::time::Duration::from_millis(1000));

    opaque.0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn opaque_array_twin_rust_async_moi(
) -> [crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>; 2] {
    [
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(HideDataRaw::new())),
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(HideDataRaw::new())),
    ]
}

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub async fn sync_create_non_clone_twin_rust_async_moi() -> SyncReturn<crate::calivene_generated::RustOpaqueMoi<NonCloneDataTwinRustAsyncMoi>> {
//     SyncReturn(crate::calivene_generated::RustOpaqueMoi::new(NonCloneDataTwinRustAsyncMoi::new()))
// }

#[allow(clippy::redundant_clone)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn run_non_clone_twin_rust_async_moi(
    clone: crate::calivene_generated::RustOpaqueMoi<NonCloneDataTwinRustAsyncMoi>,
) -> String {
    // Tests whether `.clone()` works even without the generic type wrapped by it
    // implementing Clone.
    clone.clone().0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn opaque_array_run_twin_rust_async_moi(
    data: [crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>; 2],
) {
    for i in data {
        i.0.hide_data();
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn opaque_vec_twin_rust_async_moi(
) -> Vec<crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>> {
    vec![
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(HideDataRaw::new())),
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(HideDataRaw::new())),
    ]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn opaque_vec_run_twin_rust_async_moi(
    data: Vec<crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>>,
) {
    for i in data {
        i.0.hide_data();
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn create_nested_opaque_twin_rust_async_moi() -> OpaqueNestedTwinRustAsyncMoi {
    OpaqueNestedTwinRustAsyncMoi {
        first: crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(
            HideDataRaw::new(),
        )),
        second: crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinRustAsyncMoi(
            HideDataRaw::new(),
        )),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn run_nested_opaque_twin_rust_async_moi(opaque: OpaqueNestedTwinRustAsyncMoi) {
    opaque.first.0.hide_data();
    opaque.second.0.hide_data();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn unwrap_rust_opaque_twin_rust_async_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinRustAsyncMoi>,
) -> Result<String> {
    let data: HideDataTwinRustAsyncMoi = opaque
        .try_unwrap()
        .map_err(|_| anyhow::anyhow!("opaque type is shared"))?;
    Ok(data.0.hide_data())
}

/// Function to check the code generator.
/// CaliveneOpaqueReturn must be only return type.
/// CaliveneOpaqueReturn must not be used as an argument.
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn calivene_generator_test_twin_rust_async_moi(
) -> crate::calivene_generated::RustOpaqueMoi<CaliveneOpaqueReturnTwinRustAsyncMoi> {
    panic!("dummy code");
}
