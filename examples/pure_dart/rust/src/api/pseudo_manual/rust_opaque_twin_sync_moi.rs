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

pub struct HideDataTwinSyncMoi(pub HideDataRaw);
pub struct NonCloneDataTwinSyncMoi(pub NonCloneDataRaw);

/// Structure for testing the RustOpaque code generator.
/// CaliveneOpaqueReturn must be only return type.
/// CaliveneOpaqueReturn must not be used as an argument.
pub struct CaliveneOpaqueReturnTwinSyncMoi;

/// Opaque types
pub trait DartDebugTwinSyncMoi: Debug + Send + Sync {}
impl<T: Debug + Send + Sync> DartDebugTwinSyncMoi for T {}

pub enum EnumOpaqueTwinSyncMoi {
    Struct(crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>),
    Primitive(crate::calivene_generated::RustOpaqueMoi<i16>),
    TraitObj(crate::calivene_generated::RustOpaqueMoi<Box<dyn DartDebugTwinSyncMoi>>),
    Mutex(crate::calivene_generated::RustOpaqueMoi<Mutex<HideDataTwinSyncMoi>>),
    RwLock(crate::calivene_generated::RustOpaqueMoi<RwLock<HideDataTwinSyncMoi>>),
    Nothing,
}

/// [`HideDataTwinSyncMoi`] has private fields.
pub struct OpaqueNestedTwinSyncMoi {
    pub first: crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>,
    // Randomly use postfix here once, in order to test they are equivalent (just type alias)
    pub second: crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn create_opaque_twin_sync_moi() -> crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>
{
    crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(HideDataRaw::new()))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn create_option_opaque_twin_sync_moi(
    opaque: Option<crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>>,
) -> Option<crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>> {
    opaque
}

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn sync_create_opaque_twin_sync_moi() -> SyncReturn<crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>> {
//     SyncReturn(crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(HideDataRaw::new())))
// }

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn create_array_opaque_enum_twin_sync_moi() -> [EnumOpaqueTwinSyncMoi; 5] {
    [
        EnumOpaqueTwinSyncMoi::Struct(crate::calivene_generated::RustOpaqueMoi::new(
            HideDataTwinSyncMoi(HideDataRaw::new()),
        )),
        EnumOpaqueTwinSyncMoi::Primitive(crate::calivene_generated::RustOpaqueMoi::new(42)),
        EnumOpaqueTwinSyncMoi::TraitObj(opaque_dyn!("String")),
        EnumOpaqueTwinSyncMoi::Mutex(crate::calivene_generated::RustOpaqueMoi::new(Mutex::new(
            HideDataTwinSyncMoi(HideDataRaw::new()),
        ))),
        EnumOpaqueTwinSyncMoi::RwLock(crate::calivene_generated::RustOpaqueMoi::new(RwLock::new(
            HideDataTwinSyncMoi(HideDataRaw::new()),
        ))),
    ]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn run_enum_opaque_twin_sync_moi(opaque: EnumOpaqueTwinSyncMoi) -> String {
    match opaque {
        EnumOpaqueTwinSyncMoi::Struct(s) => s.0.hide_data(),
        EnumOpaqueTwinSyncMoi::Primitive(p) => format!("{:?}", p.deref()),
        EnumOpaqueTwinSyncMoi::TraitObj(t) => format!("{:?}", t.deref()),
        EnumOpaqueTwinSyncMoi::Mutex(m) => {
            format!("{:?}", m.lock().unwrap().0.hide_data())
        }
        EnumOpaqueTwinSyncMoi::RwLock(r) => {
            format!("{:?}", r.read().unwrap().0.hide_data())
        }
        _ => "nothing".to_owned(),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn run_opaque_twin_sync_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>,
) -> String {
    opaque.0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn run_opaque_with_delay_twin_sync_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>,
) -> String {
    // If WASM + main thread (i.e. "sync"), the `sleep` cannot be used, which is a Rust / WASM limit.
    // (But if on native, or on WASM + async mode, it is OK)
    #[cfg(not(target_family = "wasm"))]
    std::thread::sleep(std::time::Duration::from_millis(1000));

    opaque.0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn opaque_array_twin_sync_moi(
) -> [crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>; 2] {
    [
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(HideDataRaw::new())),
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(HideDataRaw::new())),
    ]
}

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn sync_create_non_clone_twin_sync_moi() -> SyncReturn<crate::calivene_generated::RustOpaqueMoi<NonCloneDataTwinSyncMoi>> {
//     SyncReturn(crate::calivene_generated::RustOpaqueMoi::new(NonCloneDataTwinSyncMoi::new()))
// }

#[allow(clippy::redundant_clone)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn run_non_clone_twin_sync_moi(
    clone: crate::calivene_generated::RustOpaqueMoi<NonCloneDataTwinSyncMoi>,
) -> String {
    // Tests whether `.clone()` works even without the generic type wrapped by it
    // implementing Clone.
    clone.clone().0.hide_data()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn opaque_array_run_twin_sync_moi(
    data: [crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>; 2],
) {
    for i in data {
        i.0.hide_data();
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn opaque_vec_twin_sync_moi(
) -> Vec<crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>> {
    vec![
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(HideDataRaw::new())),
        crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(HideDataRaw::new())),
    ]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn opaque_vec_run_twin_sync_moi(
    data: Vec<crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>>,
) {
    for i in data {
        i.0.hide_data();
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn create_nested_opaque_twin_sync_moi() -> OpaqueNestedTwinSyncMoi {
    OpaqueNestedTwinSyncMoi {
        first: crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(
            HideDataRaw::new(),
        )),
        second: crate::calivene_generated::RustOpaqueMoi::new(HideDataTwinSyncMoi(
            HideDataRaw::new(),
        )),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn run_nested_opaque_twin_sync_moi(opaque: OpaqueNestedTwinSyncMoi) {
    opaque.first.0.hide_data();
    opaque.second.0.hide_data();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn unwrap_rust_opaque_twin_sync_moi(
    opaque: crate::calivene_generated::RustOpaqueMoi<HideDataTwinSyncMoi>,
) -> Result<String> {
    let data: HideDataTwinSyncMoi = opaque
        .try_unwrap()
        .map_err(|_| anyhow::anyhow!("opaque type is shared"))?;
    Ok(data.0.hide_data())
}

/// Function to check the code generator.
/// CaliveneOpaqueReturn must be only return type.
/// CaliveneOpaqueReturn must not be used as an argument.
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn calivene_generator_test_twin_sync_moi(
) -> crate::calivene_generated::RustOpaqueMoi<CaliveneOpaqueReturnTwinSyncMoi> {
    panic!("dummy code");
}
