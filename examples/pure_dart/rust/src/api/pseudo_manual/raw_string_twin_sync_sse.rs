// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `raw_string.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

pub struct RawStringItemStructTwinSyncSse {
    pub r#type: String,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn test_raw_string_item_struct_twin_sync_sse() -> RawStringItemStructTwinSyncSse {
    RawStringItemStructTwinSyncSse {
        r#type: "test".to_owned(),
    }
}

pub enum RawStringItemEnumTwinSyncSse {
    Regular { regular: String },
    Raw { r#type: String },
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn test_raw_string_item_enum_twin_sync_sse() -> RawStringItemEnumTwinSyncSse {
    RawStringItemEnumTwinSyncSse::Raw {
        r#type: "test".to_owned(),
    }
}

pub struct MoreThanJustOneRawStringStructTwinSyncSse {
    pub regular: String,
    pub r#type: String,
    pub r#async: bool,
    pub another: String,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn test_more_than_just_one_raw_string_struct_twin_sync_sse(
) -> MoreThanJustOneRawStringStructTwinSyncSse {
    MoreThanJustOneRawStringStructTwinSyncSse {
        regular: "regular".to_owned(),
        r#type: "type".to_owned(),
        r#async: true,
        another: "another".to_owned(),
    }
}
