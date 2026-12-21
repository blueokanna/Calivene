// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

use crate::api::misc_no_twin_example_a::{
    StructInMiscNoTwinExampleA, StructWithImplBlockInAnotherFile, StructWithImplBlockInMultiFile,
};

// Reproduce #1630
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct StructInMiscNoTwinExampleB {}

impl StructInMiscNoTwinExampleB {
    pub async fn get_struct_in_misc_no_twin_example_a(&self) -> StructInMiscNoTwinExampleA {
        StructInMiscNoTwinExampleA {}
    }

    pub async fn sample_function_b(&self) {}
}

impl StructWithImplBlockInMultiFile {
    pub fn method_in_b(&self) {}
}

// Please keep exactly the *same* name in two files to test #1913
pub fn same_function_name_in_different_files() {}

pub struct StructWithImplBlockInAnotherFileDependency {}

impl StructWithImplBlockInAnotherFile {
    pub fn f(arg: StructWithImplBlockInAnotherFileDependency) {
        let _ = arg;
    }
}
