// Blob is not Clone. Expose its bytes through the event's extension methods.
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque, ignore_all"))]
pub struct BlobEvent;

// This non-exhaustive type must be constructed by the upstream crate.
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct MediaRecorderOptions;
