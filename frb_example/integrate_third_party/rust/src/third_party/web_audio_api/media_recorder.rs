use calivene::frb;

// Blob is not Clone. Expose its bytes through the event's extension methods.
#[frb(opaque, ignore_all)]
pub struct BlobEvent;

// This non-exhaustive type must be constructed by the upstream crate.
#[frb(opaque)]
pub struct MediaRecorderOptions;
