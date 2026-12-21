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
pub struct NonCloneSimpleTwinSseMoi {
    inner: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
// Do *NOT* make it Clone or serializable
pub enum NonCloneSimpleEnumTwinSseMoi {
    Apple,
    Orange,
}

// ==================================== simple =======================================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_arg_own_twin_sse_moi(arg: NonCloneSimpleTwinSseMoi, expect: i32) {
    assert_eq!(arg.inner, expect);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_arg_borrow_twin_sse_moi(arg: &NonCloneSimpleTwinSseMoi, expect: i32) {
    assert_eq!(arg.inner, expect);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_arg_mut_borrow_twin_sse_moi(
    arg: &mut NonCloneSimpleTwinSseMoi,
    expect: i32,
    adder: i32,
) {
    assert_eq!(arg.inner, expect);
    arg.inner += adder;
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_return_own_twin_sse_moi(initial: i32) -> NonCloneSimpleTwinSseMoi {
    NonCloneSimpleTwinSseMoi { inner: initial }
}

// ==================================== with other args =======================================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_arg_own_and_return_own_twin_sse_moi(
    arg: NonCloneSimpleTwinSseMoi,
) -> NonCloneSimpleTwinSseMoi {
    assert_eq!(arg.inner, 42);
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_two_args_twin_sse_moi(
    a: NonCloneSimpleTwinSseMoi,
    b: NonCloneSimpleTwinSseMoi,
) {
    assert_eq!(a.inner, 10);
    assert_eq!(b.inner, 20);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_normal_and_opaque_arg_twin_sse_moi(a: NonCloneSimpleTwinSseMoi, b: String) {
    assert_eq!(a.inner, 42);
    assert_eq!(b, "hello");
}

// ==================================== complex type signatures =======================================

pub trait MyTraitTwinSseMoi {
    fn f(&self) -> &str;
}
impl MyTraitTwinSseMoi for String {
    fn f(&self) -> &str {
        self
    }
}

/// "+" inside the type signature
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_plus_sign_arg_twin_sse_moi(arg: Box<dyn MyTraitTwinSseMoi + Send + Sync>) {
    assert_eq!(arg.f(), "hello");
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_plus_sign_return_twin_sse_moi() -> Box<dyn MyTraitTwinSseMoi + Send + Sync>
{
    Box::new("hello".to_owned())
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_callable_arg_twin_sse_moi(
    arg: Box<dyn Fn(String) -> String + Send + Sync>,
) {
    assert_eq!(&arg("hello".into()), "hellohello");
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_callable_return_twin_sse_moi() -> Box<dyn Fn(String) -> String + Send + Sync>
{
    Box::new(|x: String| x.repeat(2))
}

// ==================================== trait object =======================================
//
// pub trait HelloTraitTwinSseMoi: Send + Sync {
//     fn func_hello(&self) -> &str;
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
// pub struct HelloOneStructTwinSseMoi {
//     inner: String,
// }
//
// impl HelloTraitTwinSseMoi for HelloOneStructTwinSseMoi {
//     fn func_hello(&self) -> &str {
//         &self.inner
//     }
// }
//
// pub enum HelloTwoEnumTwinSseMoi {
//     A,
//     B,
// }
//
// impl HelloTraitTwinSseMoi for HelloTwoEnumTwinSseMoi {
//     fn func_hello(&self) -> &str {
//         match self {
//             HelloTwoEnumTwinSseMoi::A => "A",
//             HelloTwoEnumTwinSseMoi::B => "B",
//         }
//     }
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub fn rust_auto_opaque_trait_object_arg_own_twin_sse_moi(
//     arg: Box<dyn HelloTraitTwinSseMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[allow(clippy::borrowed_box)]
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub fn rust_auto_opaque_trait_object_arg_borrow_twin_sse_moi(
//     arg: &Box<dyn HelloTraitTwinSseMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub fn rust_auto_opaque_trait_object_arg_mut_borrow_twin_sse_moi(
//     arg: &mut Box<dyn HelloTraitTwinSseMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub fn rust_auto_opaque_trait_object_return_own_one_twin_sse_moi() -> Box<dyn HelloTraitTwinSseMoi> {
//     Box::new(HelloOneStructTwinSseMoi {
//         inner: "hello".into(),
//     })
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub fn rust_auto_opaque_trait_object_return_own_two_twin_sse_moi() -> Box<dyn HelloTraitTwinSseMoi> {
//     Box::new(HelloTwoEnumTwinSseMoi::B)
// }
//

// ==================================== static method =======================================

impl NonCloneSimpleTwinSseMoi {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn static_method_arg_own_twin_sse_moi(arg: NonCloneSimpleTwinSseMoi) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn static_method_arg_borrow_twin_sse_moi(arg: &NonCloneSimpleTwinSseMoi) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn static_method_arg_mut_borrow_twin_sse_moi(arg: &mut NonCloneSimpleTwinSseMoi) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn static_method_return_own_twin_sse_moi() -> NonCloneSimpleTwinSseMoi {
        NonCloneSimpleTwinSseMoi { inner: 42 }
    }
}

// ==================================== instance method =======================================

impl NonCloneSimpleTwinSseMoi {
    /// unnamed constructor
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn new_twin_sse_moi() -> NonCloneSimpleTwinSseMoi {
        Self { inner: 42 }
    }

    /// named constructor
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn new_custom_name_twin_sse_moi() -> NonCloneSimpleTwinSseMoi {
        Self { inner: 42 }
    }

    /// constructor with Result
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn new_with_result_twin_sse_moi() -> anyhow::Result<NonCloneSimpleTwinSseMoi> {
        Ok(Self { inner: 42 })
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn instance_method_arg_own_twin_sse_moi(self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn instance_method_arg_borrow_twin_sse_moi(&self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn instance_method_arg_mut_borrow_twin_sse_moi(&mut self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn instance_method_return_own_twin_sse_moi(&self) -> NonCloneSimpleTwinSseMoi {
        Self { inner: 42 }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: getter"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn instance_method_getter_twin_sse_moi(&self) -> i32 {
        self.inner
    }
}

// ================ struct with both encodable and opaque fields ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub struct StructWithGoodAndOpaqueFieldTwinSseMoi {
    pub good: String,
    pub opaque: NonCloneSimpleTwinSseMoi,
    // Reproduce upstream issue #1792
    pub option_opaque: Option<NonCloneSimpleTwinSseMoi>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_struct_with_good_and_opaque_field_arg_own_twin_sse_moi(
    arg: StructWithGoodAndOpaqueFieldTwinSseMoi,
) {
    assert_eq!(&arg.good, "hello");
    assert_eq!(arg.opaque.inner, 42);
    assert_eq!(arg.option_opaque.unwrap().inner, 42);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_struct_with_good_and_opaque_field_return_own_twin_sse_moi(
) -> StructWithGoodAndOpaqueFieldTwinSseMoi {
    StructWithGoodAndOpaqueFieldTwinSseMoi {
        good: "hello".to_string(),
        opaque: NonCloneSimpleTwinSseMoi { inner: 42 },
        option_opaque: Some(NonCloneSimpleTwinSseMoi { inner: 42 }),
    }
}

// ================ enum with both encodable and opaque fields ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub enum EnumWithGoodAndOpaqueTwinSseMoi {
    Good(String),
    Opaque(NonCloneSimpleTwinSseMoi),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_enum_with_good_and_opaque_arg_own_twin_sse_moi(
    arg: EnumWithGoodAndOpaqueTwinSseMoi,
) {
    match arg {
        EnumWithGoodAndOpaqueTwinSseMoi::Good(inner) => assert_eq!(&inner, "hello"),
        EnumWithGoodAndOpaqueTwinSseMoi::Opaque(inner) => assert_eq!(inner.inner, 42),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_enum_with_good_and_opaque_return_own_good_twin_sse_moi(
) -> EnumWithGoodAndOpaqueTwinSseMoi {
    EnumWithGoodAndOpaqueTwinSseMoi::Good("hello".to_owned())
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_enum_with_good_and_opaque_return_own_opaque_twin_sse_moi(
) -> EnumWithGoodAndOpaqueTwinSseMoi {
    EnumWithGoodAndOpaqueTwinSseMoi::Opaque(NonCloneSimpleTwinSseMoi { inner: 42 })
}

// ================ struct/enum with both encodable and opaque fields, without non_opaque option ===================

#[allow(dead_code)]
pub struct StructWithGoodAndOpaqueFieldWithoutOptionTwinSseMoi {
    pub good: String,
    opaque: NonCloneSimpleTwinSseMoi,
}

pub enum EnumWithGoodAndOpaqueWithoutOptionTwinSseMoi {
    Good(String),
    Opaque(NonCloneSimpleTwinSseMoi),
}

#[allow(unused_variables)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_dummy_twin_sse_moi(
    a: StructWithGoodAndOpaqueFieldWithoutOptionTwinSseMoi,
    b: EnumWithGoodAndOpaqueWithoutOptionTwinSseMoi,
) {
}

// ================ enum opaque type ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_enum_arg_borrow_twin_sse_moi(arg: &NonCloneSimpleEnumTwinSseMoi) {
    assert!(matches!(arg, NonCloneSimpleEnumTwinSseMoi::Orange));
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_enum_return_own_twin_sse_moi() -> NonCloneSimpleEnumTwinSseMoi {
    NonCloneSimpleEnumTwinSseMoi::Orange
}

// ================ stream sink ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_stream_sink_twin_sse_moi(
    sink: StreamSink<NonCloneSimpleTwinSseMoi, calivene::SseCodec>,
) {
    sink.add(NonCloneSimpleTwinSseMoi { inner: 42 }).unwrap();
}

// ================ vec of opaque ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_arg_vec_own_twin_sse_moi(
    arg: Vec<NonCloneSimpleTwinSseMoi>,
    expect: Vec<i32>,
) {
    for i in 0..expect.len() {
        assert_eq!(arg[i].inner, expect[i]);
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_return_vec_own_twin_sse_moi() -> Vec<NonCloneSimpleTwinSseMoi> {
    vec![
        NonCloneSimpleTwinSseMoi { inner: 10 },
        NonCloneSimpleTwinSseMoi { inner: 20 },
    ]
}

// ================ use explicit type ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_explicit_arg_twin_sse_moi(
    arg: crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinSseMoi>,
    expect: i32,
) {
    assert_eq!(arg.try_read().unwrap().inner, expect);
}

pub struct StructWithExplicitAutoOpaqueFieldTwinSseMoi {
    pub auto_opaque: crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinSseMoi>,
    pub normal: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_explicit_struct_twin_sse_moi(
    arg: StructWithExplicitAutoOpaqueFieldTwinSseMoi,
) {
    assert_eq!(arg.auto_opaque.try_read().unwrap().inner, arg.normal);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_explicit_return_struct_twin_sse_moi(
) -> StructWithExplicitAutoOpaqueFieldTwinSseMoi {
    StructWithExplicitAutoOpaqueFieldTwinSseMoi {
        normal: 100,
        auto_opaque: crate::calivene_generated::RustAutoOpaqueMoi::new(NonCloneSimpleTwinSseMoi {
            inner: 100,
        }),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_explicit_return_twin_sse_moi(
    initial: i32,
) -> crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinSseMoi> {
    crate::calivene_generated::RustAutoOpaqueMoi::new(NonCloneSimpleTwinSseMoi { inner: initial })
}

// ================ deadlock detection ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_sleep_twin_sse_moi(
    apple: &mut NonCloneSimpleTwinSseMoi,
    orange: &mut NonCloneSimpleTwinSseMoi,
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
pub struct OpaqueOneTwinSseMoi(PathBuf);
#[allow(dead_code)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct OpaqueTwoTwinSseMoi(PathBuf);

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_return_opaque_one_and_two_twin_sse_moi(
) -> (OpaqueOneTwinSseMoi, OpaqueTwoTwinSseMoi) {
    unimplemented!()
}
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_return_opaque_two_twin_sse_moi() -> OpaqueTwoTwinSseMoi {
    unimplemented!()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_borrow_and_mut_borrow_twin_sse_moi(
    borrow: &NonCloneSimpleTwinSseMoi,
    mut_borrow: &mut NonCloneSimpleTwinSseMoi,
) -> i32 {
    borrow.inner + mut_borrow.inner
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn rust_auto_opaque_borrow_and_borrow_twin_sse_moi(
    a: &NonCloneSimpleTwinSseMoi,
    b: &NonCloneSimpleTwinSseMoi,
) -> i32 {
    a.inner + b.inner
}
