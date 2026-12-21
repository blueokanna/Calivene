// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

// FRB_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

#![allow(clippy::new_without_default)]

pub struct ConstructorTranslatableStructTwinNormal {
    pub one: String,
}

impl ConstructorTranslatableStructTwinNormal {
    pub fn new() -> Self {
        Self {
            one: "hello".to_owned(),
        }
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: opaque"))]
pub struct ConstructorOpaqueStructTwinNormal {
    pub one: String,
}

impl ConstructorOpaqueStructTwinNormal {
    pub fn new() -> Self {
        Self {
            one: "hello".to_owned(),
        }
    }

    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn check(&self) {
        assert_eq!(self.one, "hello");
    }
}

pub struct ConstructorTranslatableSyncStructTwinNormal {
    pub one: String,
}

impl ConstructorTranslatableSyncStructTwinNormal {
    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn new() -> Self {
        Self {
            one: "hello".to_owned(),
        }
    }
}

#[cfg_attr(frb_expand, allow(reason = "frb: opaque"))]
pub struct ConstructorOpaqueSyncStructTwinNormal {
    pub one: String,
}

impl ConstructorOpaqueSyncStructTwinNormal {
    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn new() -> Self {
        Self {
            one: "hello".to_owned(),
        }
    }

    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn check(&self) {
        assert_eq!(self.one, "hello");
    }
}
