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
pub struct NonCloneSimpleTwinRustAsyncMoi {
    inner: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
// Do *NOT* make it Clone or serializable
pub enum NonCloneSimpleEnumTwinRustAsyncMoi {
    Apple,
    Orange,
}

// ==================================== simple =======================================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_arg_own_twin_rust_async_moi(
    arg: NonCloneSimpleTwinRustAsyncMoi,
    expect: i32,
) {
    assert_eq!(arg.inner, expect);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_arg_borrow_twin_rust_async_moi(
    arg: &NonCloneSimpleTwinRustAsyncMoi,
    expect: i32,
) {
    assert_eq!(arg.inner, expect);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_arg_mut_borrow_twin_rust_async_moi(
    arg: &mut NonCloneSimpleTwinRustAsyncMoi,
    expect: i32,
    adder: i32,
) {
    assert_eq!(arg.inner, expect);
    arg.inner += adder;
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_return_own_twin_rust_async_moi(
    initial: i32,
) -> NonCloneSimpleTwinRustAsyncMoi {
    NonCloneSimpleTwinRustAsyncMoi { inner: initial }
}

// ==================================== with other args =======================================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_arg_own_and_return_own_twin_rust_async_moi(
    arg: NonCloneSimpleTwinRustAsyncMoi,
) -> NonCloneSimpleTwinRustAsyncMoi {
    assert_eq!(arg.inner, 42);
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_two_args_twin_rust_async_moi(
    a: NonCloneSimpleTwinRustAsyncMoi,
    b: NonCloneSimpleTwinRustAsyncMoi,
) {
    assert_eq!(a.inner, 10);
    assert_eq!(b.inner, 20);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_normal_and_opaque_arg_twin_rust_async_moi(
    a: NonCloneSimpleTwinRustAsyncMoi,
    b: String,
) {
    assert_eq!(a.inner, 42);
    assert_eq!(b, "hello");
}

// ==================================== complex type signatures =======================================

pub trait MyTraitTwinRustAsyncMoi {
    fn f(&self) -> &str;
}
impl MyTraitTwinRustAsyncMoi for String {
    fn f(&self) -> &str {
        self
    }
}

/// "+" inside the type signature
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_plus_sign_arg_twin_rust_async_moi(
    arg: Box<dyn MyTraitTwinRustAsyncMoi + Send + Sync>,
) {
    assert_eq!(arg.f(), "hello");
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_plus_sign_return_twin_rust_async_moi(
) -> Box<dyn MyTraitTwinRustAsyncMoi + Send + Sync> {
    Box::new("hello".to_owned())
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_callable_arg_twin_rust_async_moi(
    arg: Box<dyn Fn(String) -> String + Send + Sync>,
) {
    assert_eq!(&arg("hello".into()), "hellohello");
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_callable_return_twin_rust_async_moi(
) -> Box<dyn Fn(String) -> String + Send + Sync> {
    Box::new(|x: String| x.repeat(2))
}

// ==================================== trait object =======================================
//
// pub trait HelloTraitTwinRustAsyncMoi: Send + Sync {
//     fn func_hello(&self) -> &str;
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
// pub struct HelloOneStructTwinRustAsyncMoi {
//     inner: String,
// }
//
// impl HelloTraitTwinRustAsyncMoi for HelloOneStructTwinRustAsyncMoi {
//     fn func_hello(&self) -> &str {
//         &self.inner
//     }
// }
//
// pub enum HelloTwoEnumTwinRustAsyncMoi {
//     A,
//     B,
// }
//
// impl HelloTraitTwinRustAsyncMoi for HelloTwoEnumTwinRustAsyncMoi {
//     fn func_hello(&self) -> &str {
//         match self {
//             HelloTwoEnumTwinRustAsyncMoi::A => "A",
//             HelloTwoEnumTwinRustAsyncMoi::B => "B",
//         }
//     }
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub async fn rust_auto_opaque_trait_object_arg_own_twin_rust_async_moi(
//     arg: Box<dyn HelloTraitTwinRustAsyncMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[allow(clippy::borrowed_box)]
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub async fn rust_auto_opaque_trait_object_arg_borrow_twin_rust_async_moi(
//     arg: &Box<dyn HelloTraitTwinRustAsyncMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub async fn rust_auto_opaque_trait_object_arg_mut_borrow_twin_rust_async_moi(
//     arg: &mut Box<dyn HelloTraitTwinRustAsyncMoi>,
//     expect: String,
// ) {
//     assert_eq!(arg.func_hello(), expect);
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub async fn rust_auto_opaque_trait_object_return_own_one_twin_rust_async_moi() -> Box<dyn HelloTraitTwinRustAsyncMoi> {
//     Box::new(HelloOneStructTwinRustAsyncMoi {
//         inner: "hello".into(),
//     })
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] pub async fn rust_auto_opaque_trait_object_return_own_two_twin_rust_async_moi() -> Box<dyn HelloTraitTwinRustAsyncMoi> {
//     Box::new(HelloTwoEnumTwinRustAsyncMoi::B)
// }
//

// ==================================== static method =======================================

impl NonCloneSimpleTwinRustAsyncMoi {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn static_method_arg_own_twin_rust_async_moi(arg: NonCloneSimpleTwinRustAsyncMoi) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn static_method_arg_borrow_twin_rust_async_moi(
        arg: &NonCloneSimpleTwinRustAsyncMoi,
    ) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn static_method_arg_mut_borrow_twin_rust_async_moi(
        arg: &mut NonCloneSimpleTwinRustAsyncMoi,
    ) {
        assert_eq!(arg.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn static_method_return_own_twin_rust_async_moi() -> NonCloneSimpleTwinRustAsyncMoi {
        NonCloneSimpleTwinRustAsyncMoi { inner: 42 }
    }
}

// ==================================== instance method =======================================

impl NonCloneSimpleTwinRustAsyncMoi {
    /// unnamed constructor
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn new_twin_rust_async_moi() -> NonCloneSimpleTwinRustAsyncMoi {
        Self { inner: 42 }
    }

    /// named constructor
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn new_custom_name_twin_rust_async_moi() -> NonCloneSimpleTwinRustAsyncMoi {
        Self { inner: 42 }
    }

    /// constructor with Result
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn new_with_result_twin_rust_async_moi(
    ) -> anyhow::Result<NonCloneSimpleTwinRustAsyncMoi> {
        Ok(Self { inner: 42 })
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn instance_method_arg_own_twin_rust_async_moi(self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn instance_method_arg_borrow_twin_rust_async_moi(&self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn instance_method_arg_mut_borrow_twin_rust_async_moi(&mut self) {
        assert_eq!(self.inner, 42);
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn instance_method_return_own_twin_rust_async_moi(
        &self,
    ) -> NonCloneSimpleTwinRustAsyncMoi {
        Self { inner: 42 }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: getter"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
    pub async fn instance_method_getter_twin_rust_async_moi(&self) -> i32 {
        self.inner
    }
}

// ================ struct with both encodable and opaque fields ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub struct StructWithGoodAndOpaqueFieldTwinRustAsyncMoi {
    pub good: String,
    pub opaque: NonCloneSimpleTwinRustAsyncMoi,
    // Reproduce upstream issue #1792
    pub option_opaque: Option<NonCloneSimpleTwinRustAsyncMoi>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_struct_with_good_and_opaque_field_arg_own_twin_rust_async_moi(
    arg: StructWithGoodAndOpaqueFieldTwinRustAsyncMoi,
) {
    assert_eq!(&arg.good, "hello");
    assert_eq!(arg.opaque.inner, 42);
    assert_eq!(arg.option_opaque.unwrap().inner, 42);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_struct_with_good_and_opaque_field_return_own_twin_rust_async_moi(
) -> StructWithGoodAndOpaqueFieldTwinRustAsyncMoi {
    StructWithGoodAndOpaqueFieldTwinRustAsyncMoi {
        good: "hello".to_string(),
        opaque: NonCloneSimpleTwinRustAsyncMoi { inner: 42 },
        option_opaque: Some(NonCloneSimpleTwinRustAsyncMoi { inner: 42 }),
    }
}

// ================ enum with both encodable and opaque fields ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub enum EnumWithGoodAndOpaqueTwinRustAsyncMoi {
    Good(String),
    Opaque(NonCloneSimpleTwinRustAsyncMoi),
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_enum_with_good_and_opaque_arg_own_twin_rust_async_moi(
    arg: EnumWithGoodAndOpaqueTwinRustAsyncMoi,
) {
    match arg {
        EnumWithGoodAndOpaqueTwinRustAsyncMoi::Good(inner) => assert_eq!(&inner, "hello"),
        EnumWithGoodAndOpaqueTwinRustAsyncMoi::Opaque(inner) => assert_eq!(inner.inner, 42),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_enum_with_good_and_opaque_return_own_good_twin_rust_async_moi(
) -> EnumWithGoodAndOpaqueTwinRustAsyncMoi {
    EnumWithGoodAndOpaqueTwinRustAsyncMoi::Good("hello".to_owned())
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_enum_with_good_and_opaque_return_own_opaque_twin_rust_async_moi(
) -> EnumWithGoodAndOpaqueTwinRustAsyncMoi {
    EnumWithGoodAndOpaqueTwinRustAsyncMoi::Opaque(NonCloneSimpleTwinRustAsyncMoi { inner: 42 })
}

// ================ struct/enum with both encodable and opaque fields, without non_opaque option ===================

#[allow(dead_code)]
pub struct StructWithGoodAndOpaqueFieldWithoutOptionTwinRustAsyncMoi {
    pub good: String,
    opaque: NonCloneSimpleTwinRustAsyncMoi,
}

pub enum EnumWithGoodAndOpaqueWithoutOptionTwinRustAsyncMoi {
    Good(String),
    Opaque(NonCloneSimpleTwinRustAsyncMoi),
}

#[allow(unused_variables)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_dummy_twin_rust_async_moi(
    a: StructWithGoodAndOpaqueFieldWithoutOptionTwinRustAsyncMoi,
    b: EnumWithGoodAndOpaqueWithoutOptionTwinRustAsyncMoi,
) {
}

// ================ enum opaque type ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_enum_arg_borrow_twin_rust_async_moi(
    arg: &NonCloneSimpleEnumTwinRustAsyncMoi,
) {
    assert!(matches!(arg, NonCloneSimpleEnumTwinRustAsyncMoi::Orange));
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_enum_return_own_twin_rust_async_moi(
) -> NonCloneSimpleEnumTwinRustAsyncMoi {
    NonCloneSimpleEnumTwinRustAsyncMoi::Orange
}

// ================ stream sink ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_stream_sink_twin_rust_async_moi(
    sink: StreamSink<NonCloneSimpleTwinRustAsyncMoi>,
) {
    sink.add(NonCloneSimpleTwinRustAsyncMoi { inner: 42 })
        .unwrap();
}

// ================ vec of opaque ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_arg_vec_own_twin_rust_async_moi(
    arg: Vec<NonCloneSimpleTwinRustAsyncMoi>,
    expect: Vec<i32>,
) {
    for i in 0..expect.len() {
        assert_eq!(arg[i].inner, expect[i]);
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_return_vec_own_twin_rust_async_moi(
) -> Vec<NonCloneSimpleTwinRustAsyncMoi> {
    vec![
        NonCloneSimpleTwinRustAsyncMoi { inner: 10 },
        NonCloneSimpleTwinRustAsyncMoi { inner: 20 },
    ]
}

// ================ use explicit type ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_explicit_arg_twin_rust_async_moi(
    arg: crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinRustAsyncMoi>,
    expect: i32,
) {
    assert_eq!(arg.try_read().unwrap().inner, expect);
}

pub struct StructWithExplicitAutoOpaqueFieldTwinRustAsyncMoi {
    pub auto_opaque: crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinRustAsyncMoi>,
    pub normal: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_explicit_struct_twin_rust_async_moi(
    arg: StructWithExplicitAutoOpaqueFieldTwinRustAsyncMoi,
) {
    assert_eq!(arg.auto_opaque.try_read().unwrap().inner, arg.normal);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_explicit_return_struct_twin_rust_async_moi(
) -> StructWithExplicitAutoOpaqueFieldTwinRustAsyncMoi {
    StructWithExplicitAutoOpaqueFieldTwinRustAsyncMoi {
        normal: 100,
        auto_opaque: crate::calivene_generated::RustAutoOpaqueMoi::new(
            NonCloneSimpleTwinRustAsyncMoi { inner: 100 },
        ),
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_explicit_return_twin_rust_async_moi(
    initial: i32,
) -> crate::calivene_generated::RustAutoOpaqueMoi<NonCloneSimpleTwinRustAsyncMoi> {
    crate::calivene_generated::RustAutoOpaqueMoi::new(NonCloneSimpleTwinRustAsyncMoi {
        inner: initial,
    })
}

// ================ deadlock detection ===================

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_sleep_twin_rust_async_moi(
    apple: &mut NonCloneSimpleTwinRustAsyncMoi,
    orange: &mut NonCloneSimpleTwinRustAsyncMoi,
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
pub struct OpaqueOneTwinRustAsyncMoi(PathBuf);
#[allow(dead_code)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct OpaqueTwoTwinRustAsyncMoi(PathBuf);

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_return_opaque_one_and_two_twin_rust_async_moi(
) -> (OpaqueOneTwinRustAsyncMoi, OpaqueTwoTwinRustAsyncMoi) {
    unimplemented!()
}
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_return_opaque_two_twin_rust_async_moi() -> OpaqueTwoTwinRustAsyncMoi {
    unimplemented!()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_borrow_and_mut_borrow_twin_rust_async_moi(
    borrow: &NonCloneSimpleTwinRustAsyncMoi,
    mut_borrow: &mut NonCloneSimpleTwinRustAsyncMoi,
) -> i32 {
    borrow.inner + mut_borrow.inner
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
pub async fn rust_auto_opaque_borrow_and_borrow_twin_rust_async_moi(
    a: &NonCloneSimpleTwinRustAsyncMoi,
    b: &NonCloneSimpleTwinRustAsyncMoi,
) -> i32 {
    a.inner + b.inner
}
