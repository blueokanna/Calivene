// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct MyAudioParamTwinNormal(String);

impl MyAudioParamTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn create_twin_normal(value: String) -> Self {
        Self(value)
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn my_method_twin_normal(&self) -> String {
        self.0.repeat(2)
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct MyNodeTwinNormal {
    param_one: MyAudioParamTwinNormal,
    param_two: MyAudioParamTwinNormal,
}

impl MyNodeTwinNormal {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn create_twin_normal() -> Self {
        Self {
            param_one: MyAudioParamTwinNormal("a".to_owned()),
            param_two: MyAudioParamTwinNormal("b".to_owned()),
        }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: proxy"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn param_one_twin_normal(&self) -> &MyAudioParamTwinNormal {
        &self.param_one
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: proxy"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn param_two_twin_normal(&self) -> &MyAudioParamTwinNormal {
        &self.param_two
    }
}
