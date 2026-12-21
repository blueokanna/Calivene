// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `comment.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

/// This is single line comment
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn function_with_comments_triple_slash_single_line_twin_sync() {}

/// This is first line
/// This is second line
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn function_with_comments_triple_slash_multi_line_twin_sync() {}

/**
 Multiline comments are fine,
 but they are not preferred in Rust nor in Dart.
 Newlines are preserved.
*/
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn function_with_comments_slash_star_star_twin_sync() {}

/// Comments on simple enums
pub enum SimpleEnumWithCommentsTwinSync {
    Apple,
    /// Comments on enum variants
    Orange,
}

/// Comments on complex enums
pub enum ComplexEnumWithCommentsTwinSync {
    Apple,
    Orange {
        /// Comments on enum variant's fields
        a_field: i32,
    },
    Raspberry(
        /// Comments on enum variant's anonymous fields
        i32,
    ),
}

/// Comments on structs
pub struct StructWithCommentsTwinSync {
    /// Documentation on a struct field
    pub field_with_comments: i32,
}

impl StructWithCommentsTwinSync {
    /// Documentation on a static method
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn static_method_twin_sync() {}

    /// Documentation on an instance method
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn instance_method_twin_sync(&self) {}
}
