// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

pub trait SimpleTraitForDynTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    fn simple_method_twin_normal(&self) -> i32;
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct StructOneWithTraitForDynTwinNormal {
    pub one: i32,
}

impl StructOneWithTraitForDynTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn create_twin_normal(one: i32) -> Self {
        Self { one }
    }
}

impl SimpleTraitForDynTwinNormal for StructOneWithTraitForDynTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    fn simple_method_twin_normal(&self) -> i32 {
        self.one
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct StructTwoWithTraitForDynTwinNormal {
    pub two: i32,
}

impl StructTwoWithTraitForDynTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn create_twin_normal(two: i32) -> Self {
        Self { two }
    }
}

impl SimpleTraitForDynTwinNormal for StructTwoWithTraitForDynTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    fn simple_method_twin_normal(&self) -> i32 {
        self.two * 2
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_arg_dyn_trait_twin_normal(arg: &dyn SimpleTraitForDynTwinNormal) -> i32 {
    arg.simple_method_twin_normal()
}
