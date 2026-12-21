// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `lifetimeable.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["rustAsync", "sse", "sync sse", "rustAsync sse"], "replaceCode": {"misc_no_twin_example_a": "misc_no_twin_example_a"}}

#![allow(clippy::needless_lifetimes)]

use crate::api::misc_no_twin_example_a::SimpleLogger;

// --------------------------- struct definitions ---------------------------

/// Try *NOT* to impl Clone for these types in order to ensure there are no extra clones
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
#[derive(Debug)]
pub struct LtOwnedStructTwinSync {
    sub: LtSubStructTwinSync,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
#[derive(Debug)]
pub struct LtSubStructTwinSync {
    value: String,
    logger: SimpleLogger,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
#[derive(Debug)]
pub struct LtTypeWithLifetimeTwinSync<'a> {
    field: &'a LtOwnedStructTwinSync,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
#[derive(Debug)]
pub struct LtNestedTypeWithLifetimeTwinSync<'a> {
    field: &'a LtTypeWithLifetimeTwinSync<'a>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
#[derive(Debug)]
pub struct LtTypeWithMultiDepTwinSync<'a> {
    fields: Vec<&'a LtOwnedStructTwinSync>,
}

// --------------------------- drops ---------------------------

impl Drop for LtOwnedStructTwinSync {
    fn drop(&mut self) {
        self.sub.logger.log("LtOwnedStructTwinSync.drop");
    }
}

impl Drop for LtSubStructTwinSync {
    fn drop(&mut self) {
        self.logger.log("LtOwnedSubStructTwinSync.drop");
    }
}

impl Drop for LtTypeWithLifetimeTwinSync<'_> {
    fn drop(&mut self) {
        (self.field.sub.logger).log("LtTypeWithLifetimeTwinSync.drop");
    }
}

impl Drop for LtNestedTypeWithLifetimeTwinSync<'_> {
    fn drop(&mut self) {
        (self.field.field.sub.logger).log("LtNestedTypeWithLifetimeTwinSync.drop");
    }
}

// --------------------------- methods ---------------------------

impl LtOwnedStructTwinSync {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn create_twin_sync(value: String) -> Self {
        Self {
            sub: LtSubStructTwinSync {
                value,
                logger: SimpleLogger::new(),
            },
        }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn create_with_logger_twin_sync(value: String, logger: &SimpleLogger) -> Self {
        Self {
            sub: LtSubStructTwinSync {
                value,
                logger: logger.clone(),
            },
        }
    }

    /// `fn f(x: &'a T) -> S<'a>`
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn compute_type_with_lifetime_twin_sync<'a>(&'a self) -> LtTypeWithLifetimeTwinSync<'a> {
        LtTypeWithLifetimeTwinSync { field: self }
    }

    // /// `fn f(x: &'a T) -> &'a S`
    // pub fn compute_sub_struct_twin_sync<'a>(&'a self) -> &'a LtSubStructTwinSync {
    //     &self.sub
    // }

    /// The unrelated arg should not affect results
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn compute_with_unrelated_borrowed_arg_twin_sync<'a>(
        &'a self,
        unrelated_borrowed: &LtOwnedStructTwinSync,
        unrelated_owned: LtOwnedStructTwinSync,
    ) -> LtTypeWithLifetimeTwinSync<'a> {
        assert_eq!(&unrelated_borrowed.sub.value, "hi");
        assert_eq!(&unrelated_owned.sub.value, "hi");
        LtTypeWithLifetimeTwinSync { field: self }
    }
}

/// Functions (other tests are mainly methods)
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn lt_compute_with_lifetime_function_twin_sync<'a>(
    arg: &'a LtOwnedStructTwinSync,
) -> LtTypeWithLifetimeTwinSync<'a> {
    LtTypeWithLifetimeTwinSync { field: arg }
}

impl LtSubStructTwinSync {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_self_twin_sync(&self) -> String {
        self.value.clone()
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_mut_self_twin_sync(&mut self) -> String {
        self.value.clone()
    }
}

impl LtTypeWithLifetimeTwinSync<'_> {
    /// `&T` where T is lifetimeable
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_self_twin_sync(&self) -> String {
        self.field.sub.value.clone()
    }

    /// `&mut T` where T is lifetimeable
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_mut_self_twin_sync(&mut self) -> String {
        self.field.sub.value.clone()
    }

    /// Input lifetimeable and output another lifetimeable
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn compute_nested_type_with_lifetime_twin_sync<'a>(
        &'a self,
    ) -> LtNestedTypeWithLifetimeTwinSync<'a> {
        LtNestedTypeWithLifetimeTwinSync { field: self }
    }

    /// Input argument has type `T<'a>` (other tests mainly are `&'a T`)
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn compute_arg_generic_lifetime_twin_sync<'a>(
        arg: &LtTypeWithLifetimeTwinSync<'a>,
    ) -> LtTypeWithLifetimeTwinSync<'a> {
        LtTypeWithLifetimeTwinSync { field: arg.field }
    }
}

impl LtNestedTypeWithLifetimeTwinSync<'_> {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_self_twin_sync(&self) -> String {
        self.field.field.sub.value.clone()
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_mut_self_twin_sync(&mut self) -> String {
        self.field.field.sub.value.clone()
    }
}

impl LtTypeWithMultiDepTwinSync<'_> {
    /// Multiple input args have lifetime
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn compute_with_multi_arg_having_lifetime_twin_sync<'a>(
        a: &'a LtOwnedStructTwinSync,
        b: &'a LtOwnedStructTwinSync,
        unrelated_borrowed: &LtOwnedStructTwinSync,
        unrelated_owned: LtOwnedStructTwinSync,
    ) -> LtTypeWithMultiDepTwinSync<'a> {
        assert_eq!(&unrelated_borrowed.sub.value, "hi");
        assert_eq!(&unrelated_owned.sub.value, "hi");
        LtTypeWithMultiDepTwinSync { fields: vec![a, b] }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_self_twin_sync(&self) -> Vec<String> {
        self.fields.iter().map(|x| x.sub.value.clone()).collect()
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn greet_borrow_mut_self_twin_sync(&mut self) -> Vec<String> {
        self.fields.iter().map(|x| x.sub.value.clone()).collect()
    }
}
