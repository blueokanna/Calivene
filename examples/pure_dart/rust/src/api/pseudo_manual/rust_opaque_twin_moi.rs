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

pub struct HideDataTwinMoi(pub HideDataRaw);
pub struct NonCloneDataTwinMoi(pub NonCloneDataRaw);

/// Structure for testing the RustOpaque code generator.
/// CaliveneOpaqueReturn must be only return type.
/// CaliveneOpaqueReturn must not be used as an argument.
pub struct CaliveneOpaqueReturnTwinMoi;

/// Opaque types
pub trait DartDebugTwinMoi: Debug + Send + Sync {}
impl<T: Debug + Send + Sync> DartDebugTwinMoi for T {}

pub enum EnumOpaqueTwinMoi {
    Struct(crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>),
    Primitive(crate::calivene_generated::RustOpaqueMoi<i16>),
    TraitObj(crate::calivene_generated::RustOpaqueMoi<Box<dyn DartDebugTwinMoi>>),
    Mutex(crate::calivene_generated::RustOpaqueMoi<Mutex<HideDataTwinMoi>>),
    RwLock(crate::calivene_generated::RustOpaqueMoi<RwLock<HideDataTwinMoi>>),
    Nothing,
}

/// [`HideDataTwinMoi`] has private fields.
pub struct OpaqueNestedTwinMoi {
    pub first: crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>,
    // Randomly use postfix here once, in order to test they are equivalent (just type alias)
    pub second: crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn create_opaque_twin_moi() -> crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi> {
    crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new()))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn create_option_opaque_twin_moi(
    opaque: Option<crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>>,
) -> Option<crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>> {
    opaque
}

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub fn sync_create_opaque_twin_moi() -> SyncReturn<crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>> {
//     SyncReturn(crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new())))
// }

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn create_array_opaque_enum_twin_moi() -> [EnumOpaqueTwinMoi; 5] {
    [
        EnumOpaqueTwinMoi::Struct(crate::calivene_generated::RustOpaqueMoi::new(
            HideDataTwinMoi(HideDataRaw::new()),
        )),
        EnumOpaqueTwinMoi::Primitive(crate::calivene_generated::RustOpaqueMoi::new(42)),
        EnumOpaqueTwinMoi::TraitObj(opaque_dyn!("String")),
        EnumOpaqueTwinMoi::Mutex(crate::calivene_generated::RustOpaqueMoi::new(Mutex::new(
            HideDataTwinMoi(HideDataRaw::new()),
        ))),
        EnumOpaqueTwinMoi::RwLock(crate::calivene_generated::RustOpaqueMoi::new(RwLock::new(
            HideDataTwinMoi(HideDataRaw::new()),
        ))),
    ]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn run_enum_opaque_twin_moi(opaque: EnumOpaqueTwinMoi) -> String {
    match opaque {
        EnumOpaqueTwinMoi::Struct(s) => s.0.hide_data(),
        EnumOpaqueTwinMoi::Primitive(p) => format!("{:?}", p.deref()),
        EnumOpaqueTwinMoi::TraitObj(t) => format!("{:?}", t.deref()),
        EnumOpaqueTwinMoi::Mutex(m) => {
            format!("{:?}", m.lock().unwrap().0.hide_data())
        }
        EnumOpaqueTwinMoi::RwLock(r) => {
            format!("{:?}", r.read().unwrap().0.hide_data())
        }
        _ => "nothing".to_owned(),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn run_opaque_twin_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>,
) -> String {
    opaque.0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn run_opaque_with_delay_twin_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>,
) -> String {
    // If WASM + main thread (i.e. "sync"), the `sleep` cannot be used, which is a Rust / WASM limit.
    // (But if on native, or on WASM + async mode, it is OK)
    #[cfg(not(target_family = "wasm"))]
    std::thread::sleep(std::time::Duration::from_millis(1000));

    opaque.0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn opaque_array_twin_moi() -> [crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>; 2] {
    [
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new())),
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new())),
    ]
}

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub fn sync_create_non_clone_twin_moi() -> SyncReturn<crate::calivene_generated::RustOpaqueMoi<NonCloneDataTwinMoi>> {
//     SyncReturn(crate::calivene_generated::RustOpaqueMoi::new(NonCloneDataTwinMoi::new()))
// }

#[allow(clippy::redundant_clone)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn run_non_clone_twin_moi(
    clone: crate::calivene_generated::RustOpaqueMoi<NonCloneDataTwinMoi>,
) -> String {
    // Tests whether `.clone()` works even without the generic type wrapped by it
    // implementing Clone.
    clone.clone().0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn opaque_array_run_twin_moi(
    data: [crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>; 2],
) {
    for i in data {
        i.0.hide_data();
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn opaque_vec_twin_moi() -> Vec<crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>> {
    vec![
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new())),
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new())),
    ]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn opaque_vec_run_twin_moi(
    data: Vec<crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>>,
) {
    for i in data {
        i.0.hide_data();
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn create_nested_opaque_twin_moi() -> OpaqueNestedTwinMoi {
    OpaqueNestedTwinMoi {
        first: crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new())),
        second: crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinMoi(HideDataRaw::new())),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn run_nested_opaque_twin_moi(opaque: OpaqueNestedTwinMoi) {
    opaque.first.0.hide_data();
    opaque.second.0.hide_data();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn unwrap_rust_opaque_twin_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinMoi>,
) -> Result<String> {
    let data: HideDataTwinMoi = opaque
        .try_unwrap()
        .map_err(|_| anyhow::anyhow!("opaque type is shared"))?;
    Ok(data.0.hide_data())
}

/// Function to check the code generator.
/// CaliveneOpaqueReturn must be only return type.
/// CaliveneOpaqueReturn must not be used as an argument.
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub fn calivene_generator_test_twin_moi(
) -> crate::calivene_generated::RustOpaqueMoi<CaliveneOpaqueReturnTwinMoi> {
    panic!("dummy code");
}
