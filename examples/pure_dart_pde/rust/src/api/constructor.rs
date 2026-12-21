// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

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

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct ConstructorOpaqueStructTwinNormal {
    pub one: String,
}

impl ConstructorOpaqueStructTwinNormal {
    pub fn new() -> Self {
        Self {
            one: "hello".to_owned(),
        }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn check(&self) {
        assert_eq!(self.one, "hello");
    }
}

pub struct ConstructorTranslatableSyncStructTwinNormal {
    pub one: String,
}

impl ConstructorTranslatableSyncStructTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new() -> Self {
        Self {
            one: "hello".to_owned(),
        }
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct ConstructorOpaqueSyncStructTwinNormal {
    pub one: String,
}

impl ConstructorOpaqueSyncStructTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new() -> Self {
        Self {
            one: "hello".to_owned(),
        }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn check(&self) {
        assert_eq!(self.one, "hello");
    }
}
