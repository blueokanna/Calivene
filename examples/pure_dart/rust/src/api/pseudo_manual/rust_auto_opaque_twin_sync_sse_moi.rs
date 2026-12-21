// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `rust_auto_opaque.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"enableAll": true}

#[allow(unused_imports)]
use crate::calivene_generated::RustAutoOpaque;
use crate::calivene_generated::StreamSink;
use std::path::PathBuf;

// TODO auto determine it is opaque or not later
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
// Do *NOT* make it Clone or serializable
pub struct NonCloneSimpleTwinSyncSseMoi {
    inner: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
// Do *NOT* make it Clone or serializable
pub enum NonCloneSimpleEnumTwinSyncSseMoi {
    Apple,
    Orange,
}

// ==================================== simple =======================================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_arg_own_twin_sync_sse_moi(arg: NonCloneSimpleTwinSyncSseMoi, expect: i32) {
    assert_eq!(arg.inner, expect);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_arg_borrow_twin_sync_sse_moi(
    arg: &NonCloneSimpleTwinSyncSseMoi,
    expect: i32,
) {
    assert_eq!(arg.inner, expect);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_arg_mut_borrow_twin_sync_sse_moi(
    arg: &mut NonCloneSimpleTwinSyncSseMoi,
    expect: i32,
    adder: i32,
) {
    assert_eq!(arg.inner, expect);
    arg.inner += adder;
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_return_own_twin_sync_sse_moi(initial: i32) -> NonCloneSimpleTwinSyncSseMoi {
    NonCloneSimpleTwinSyncSseMoi { inner: initial }
}

// ==================================== with other args =======================================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_arg_own_and_return_own_twin_sync_sse_moi(
    arg: NonCloneSimpleTwinSyncSseMoi,
) -> NonCloneSimpleTwinSyncSseMoi {
    assert_eq!(arg.inner, 42);
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_two_args_twin_sync_sse_moi(
    a: NonCloneSimpleTwinSyncSseMoi,
    b: NonCloneSimpleTwinSyncSseMoi,
) {
    assert_eq!(a.inner, 10);
    assert_eq!(b.inner, 20);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_normal_and_opaque_arg_twin_sync_sse_moi(
    a: NonCloneSimpleTwinSyncSseMoi,
    b: String,
) {
    assert_eq!(a.inner, 42);
    assert_eq!(b, "hello");
}

// ==================================== complex type signatures =======================================

pub trait MyTraitTwinSyncSseMoi {
    fn f(&self) -> &str;
}
impl MyTraitTwinSyncSseMoi for String {
    fn f(&self) -> &str {
        self
    }
}

/// "+" inside the type signature
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_plus_sign_arg_twin_sync_sse_moi(
    arg: Box<dyn MyTraitTwinSyncSseMoi + Send + Sync>,
) {
    assert_eq!(arg.f(), "hello");
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_plus_sign_return_twin_sync_sse_moi(
) -> Box<dyn MyTraitTwinSyncSseMoi + Send + Sync> {
    Box::new("hello".to_owned())
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_callable_arg_twin_sync_sse_moi(
    arg: Box<dyn Fn(String) -> String + Send + Sync>,
) {
    assert_eq!(&arg("hello".into()), "hellohello");
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_callable_return_twin_sync_sse_moi(
) -> Box<dyn Fn(String) -> String + Send + Sync> {
    Box::new(|x: String| x.repeat(2))
}

// ==================================== trait object =======================================
//
// pub trait HelloTraitTwinSyncSseMoi: Send + Sync {
//     fn func_hello(&self) -> &str;
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
// pub struct HelloOneStructTwinSyncSseMoi {
//     inner: String,
// }
//
// impl HelloTraitTwinSyncSseMoi for HelloOneStructTwinSyncSseMoi {
//     fn func_hello(&self) -> &str {
//         &self.inner
//     }
// }
//
// pub enum HelloTwoEnumTwinSyncSseMoi {
//     A,
//     B,
// }
//
// impl HelloTraitTwinSyncSseMoi for HelloTwoEnumTwinSyncSseMoi {
//     fn func_hello(&self) -> &str {
//         match self {
//             HelloTwoEnumTwinSyncSseMoi::A => "A",
//             HelloTwoEnumTwinSyncSseMoi::B => "B",
//         }
//     }
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn rust_auto_opaque_trait_object_arg_own_twin_sync_sse_moi(
//     arg: Box<dyn HelloTraitTwinSyncSseMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[allow(clippy::borrowed_box)]
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn rust_auto_opaque_trait_object_arg_borrow_twin_sync_sse_moi(
//     arg: &Box<dyn HelloTraitTwinSyncSseMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn rust_auto_opaque_trait_object_arg_mut_borrow_twin_sync_sse_moi(
//     arg: &mut Box<dyn HelloTraitTwinSyncSseMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn rust_auto_opaque_trait_object_return_own_one_twin_sync_sse_moi() -> Box<dyn HelloTraitTwinSyncSseMoi> {
//     Box::new(HelloOneStructTwinSyncSseMoi {
//         inner: "hello".into(),
//     })
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn rust_auto_opaque_trait_object_return_own_two_twin_sync_sse_moi() -> Box<dyn HelloTraitTwinSyncSseMoi> {
//     Box::new(HelloTwoEnumTwinSyncSseMoi::B)
// }
//

// ==================================== static method =======================================

impl NonCloneSimpleTwinSyncSseMoi {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn static_method_arg_own_twin_sync_sse_moi(arg: NonCloneSimpleTwinSyncSseMoi) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn static_method_arg_borrow_twin_sync_sse_moi(arg: &NonCloneSimpleTwinSyncSseMoi) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn static_method_arg_mut_borrow_twin_sync_sse_moi(arg: &mut NonCloneSimpleTwinSyncSseMoi) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn static_method_return_own_twin_sync_sse_moi() -> NonCloneSimpleTwinSyncSseMoi {
        NonCloneSimpleTwinSyncSseMoi { inner: 42 }
    }
}

// ==================================== instance method =======================================

impl NonCloneSimpleTwinSyncSseMoi {
    /// unnamed constructor
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new_twin_sync_sse_moi() -> NonCloneSimpleTwinSyncSseMoi {
        Self { inner: 42 }
    }

    /// named constructor
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new_custom_name_twin_sync_sse_moi() -> NonCloneSimpleTwinSyncSseMoi {
        Self { inner: 42 }
    }

    /// constructor with Result
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new_with_result_twin_sync_sse_moi() -> anyhow::Result<NonCloneSimpleTwinSyncSseMoi> {
        Ok(Self { inner: 42 })
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn instance_method_arg_own_twin_sync_sse_moi(self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn instance_method_arg_borrow_twin_sync_sse_moi(&self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn instance_method_arg_mut_borrow_twin_sync_sse_moi(&mut self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn instance_method_return_own_twin_sync_sse_moi(&self) -> NonCloneSimpleTwinSyncSseMoi {
        Self { inner: 42 }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: getter"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn instance_method_getter_twin_sync_sse_moi(&self) -> i32 {
        self.inner
    }
}

// ================ struct with both encodable and opaque fields ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub struct StructWithGoodAndOpaqueFieldTwinSyncSseMoi {
    pub good: String,
    pub opaque: NonCloneSimpleTwinSyncSseMoi,
    // Reproduce upstream issue #1792
    pub option_opaque: Option<NonCloneSimpleTwinSyncSseMoi>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_struct_with_good_and_opaque_field_arg_own_twin_sync_sse_moi(
    arg: StructWithGoodAndOpaqueFieldTwinSyncSseMoi,
) {
    assert_eq!(&arg.good, "hello");
    assert_eq!(arg.opaque.inner, 42);
    assert_eq!(arg.option_opaque.unwrap().inner, 42);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_struct_with_good_and_opaque_field_return_own_twin_sync_sse_moi(
) -> StructWithGoodAndOpaqueFieldTwinSyncSseMoi {
    StructWithGoodAndOpaqueFieldTwinSyncSseMoi {
        good: "hello".to_string(),
        opaque: NonCloneSimpleTwinSyncSseMoi { inner: 42 },
        option_opaque: Some(NonCloneSimpleTwinSyncSseMoi { inner: 42 }),
    }
}

// ================ enum with both encodable and opaque fields ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub enum EnumWithGoodAndOpaqueTwinSyncSseMoi {
    Good(String),
    Opaque(NonCloneSimpleTwinSyncSseMoi),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_enum_with_good_and_opaque_arg_own_twin_sync_sse_moi(
    arg: EnumWithGoodAndOpaqueTwinSyncSseMoi,
) {
    match arg {
        EnumWithGoodAndOpaqueTwinSyncSseMoi::Good(inner) => assert_eq!(&inner, "hello"),
        EnumWithGoodAndOpaqueTwinSyncSseMoi::Opaque(inner) => assert_eq!(inner.inner, 42),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_enum_with_good_and_opaque_return_own_good_twin_sync_sse_moi(
) -> EnumWithGoodAndOpaqueTwinSyncSseMoi {
    EnumWithGoodAndOpaqueTwinSyncSseMoi::Good("hello".to_owned())
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_enum_with_good_and_opaque_return_own_opaque_twin_sync_sse_moi(
) -> EnumWithGoodAndOpaqueTwinSyncSseMoi {
    EnumWithGoodAndOpaqueTwinSyncSseMoi::Opaque(NonCloneSimpleTwinSyncSseMoi { inner: 42 })
}

// ================ struct/enum with both encodable and opaque fields, without non_opaque option ===================

#[allow(dead_code)]
pub struct StructWithGoodAndOpaqueFieldWithoutOptionTwinSyncSseMoi {
    pub good: String,
    opaque: NonCloneSimpleTwinSyncSseMoi,
}

pub enum EnumWithGoodAndOpaqueWithoutOptionTwinSyncSseMoi {
    Good(String),
    Opaque(NonCloneSimpleTwinSyncSseMoi),
}

#[allow(unused_variables)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_dummy_twin_sync_sse_moi(
    a: StructWithGoodAndOpaqueFieldWithoutOptionTwinSyncSseMoi,
    b: EnumWithGoodAndOpaqueWithoutOptionTwinSyncSseMoi,
) {
}

// ================ enum opaque type ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_enum_arg_borrow_twin_sync_sse_moi(arg: &NonCloneSimpleEnumTwinSyncSseMoi) {
    assert!(matches!(arg, NonCloneSimpleEnumTwinSyncSseMoi::Orange));
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_enum_return_own_twin_sync_sse_moi() -> NonCloneSimpleEnumTwinSyncSseMoi {
    NonCloneSimpleEnumTwinSyncSseMoi::Orange
}

// ================ stream sink ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_stream_sink_twin_sync_sse_moi(
    sink: StreamSink<NonCloneSimpleTwinSyncSseMoi, calivene::SseCodec>,
) {
    sink.add(NonCloneSimpleTwinSyncSseMoi { inner: 42 })
        .unwrap();
}

// ================ vec of opaque ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_arg_vec_own_twin_sync_sse_moi(
    arg: Vec<NonCloneSimpleTwinSyncSseMoi>,
    expect: Vec<i32>,
) {
    for i in 0..expect.len() {
        assert_eq!(arg[i].inner, expect[i]);
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_return_vec_own_twin_sync_sse_moi() -> Vec<NonCloneSimpleTwinSyncSseMoi> {
    vec![
        NonCloneSimpleTwinSyncSseMoi { inner: 10 },
        NonCloneSimpleTwinSyncSseMoi { inner: 20 },
    ]
}

// ================ use explicit type ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_explicit_arg_twin_sync_sse_moi(
    arg: crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinSyncSseMoi>,
    expect: i32,
) {
    assert_eq!(arg.try_read().unwrap().inner, expect);
}

pub struct StructWithExplicitAutoOpaqueFieldTwinSyncSseMoi {
    pub auto_opaque: crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinSyncSseMoi>,
    pub normal: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_explicit_struct_twin_sync_sse_moi(
    arg: StructWithExplicitAutoOpaqueFieldTwinSyncSseMoi,
) {
    assert_eq!(arg.auto_opaque.try_read().unwrap().inner, arg.normal);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_explicit_return_struct_twin_sync_sse_moi(
) -> StructWithExplicitAutoOpaqueFieldTwinSyncSseMoi {
    StructWithExplicitAutoOpaqueFieldTwinSyncSseMoi {
        normal: 100,
        auto_opaque: crate::calivene_generated::RustAutoOpaqueMoi::new(
            NonCloneSimpleTwinSyncSseMoi { inner: 100 },
        ),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_explicit_return_twin_sync_sse_moi(
    initial: i32,
) -> crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinSyncSseMoi> {
    crate::calivene_generated::RustAutoOpaqueMoi::new(NonCloneSimpleTwinSyncSseMoi {
        inner: initial,
    })
}

// ================ deadlock detection ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_sleep_twin_sync_sse_moi(
    apple: &mut NonCloneSimpleTwinSyncSseMoi,
    orange: &mut NonCloneSimpleTwinSyncSseMoi,
) -> i32 {
    // If WASM + main thread (i.e. "sync"), the `sleep` cannot be used, which is a Rust / WASM limit.
    // (But if on native, or on WASM + async mode, it is OK)
    #[cfg(not(target_family = "wasm"))]
    std::thread::sleep(std::time::Duration::from_millis(1000));

    apple.inner + orange.inner
}

// ================ misc ===================

// #1577 - this should generate valid Dart code without name collisions
#[allow(dead_code)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct OpaqueOneTwinSyncSseMoi(PathBuf);
#[allow(dead_code)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct OpaqueTwoTwinSyncSseMoi(PathBuf);

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_return_opaque_one_and_two_twin_sync_sse_moi(
) -> (OpaqueOneTwinSyncSseMoi, OpaqueTwoTwinSyncSseMoi) {
    unimplemented!()
}
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_return_opaque_two_twin_sync_sse_moi() -> OpaqueTwoTwinSyncSseMoi {
    unimplemented!()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_borrow_and_mut_borrow_twin_sync_sse_moi(
    borrow: &NonCloneSimpleTwinSyncSseMoi,
    mut_borrow: &mut NonCloneSimpleTwinSyncSseMoi,
) -> i32 {
    borrow.inner + mut_borrow.inner
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn rust_auto_opaque_borrow_and_borrow_twin_sync_sse_moi(
    a: &NonCloneSimpleTwinSyncSseMoi,
    b: &NonCloneSimpleTwinSyncSseMoi,
) -> i32 {
    a.inner + b.inner
}
