// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `comment.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

/// This is single line comment
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn function_with_comments_triple_slash_single_line_twin_sync_sse() {}

/// This is first line
/// This is second line
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn function_with_comments_triple_slash_multi_line_twin_sync_sse() {}

/**
 Multiline comments are fine,
 but they are not preferred in Rust nor in Dart.
 Newlines are preserved.
*/
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn function_with_comments_slash_star_star_twin_sync_sse() {}

/// Comments on simple enums
pub enum SimpleEnumWithCommentsTwinSyncSse {
    Apple,
    /// Comments on enum variants
    Orange,
}

/// Comments on complex enums
pub enum ComplexEnumWithCommentsTwinSyncSse {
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
pub struct StructWithCommentsTwinSyncSse {
    /// Documentation on a struct field
    pub field_with_comments: i32,
}

impl StructWithCommentsTwinSyncSse {
    /// Documentation on a static method
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn static_method_twin_sync_sse() {}

    /// Documentation on an instance method
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn instance_method_twin_sync_sse(&self) {}
}
