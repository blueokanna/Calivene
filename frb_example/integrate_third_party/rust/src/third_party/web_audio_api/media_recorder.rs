// Blob is not Clone. Expose its bytes through the event's extension methods.
#[cfg_attr(frb_expand, allow(reason = "frb: opaque, ignore_all"))]
pub struct BlobEvent;

// This non-exhaustive type must be constructed by the upstream crate.
#[cfg_attr(frb_expand, allow(reason = "frb: opaque"))]
pub struct MediaRecorderOptions;
