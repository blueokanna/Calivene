#[cfg(frb_expand)]
use web_audio_api::context::{AudioContext, AudioContextRenderSizeCategory};

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl AudioContext {
    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn new() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn create_media_element_source() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn set_sink_id_sync() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn resume() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn base() {}
}

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
pub trait BaseAudioContext {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    fn base() {}
}

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl Default for AudioContextRenderSizeCategory {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    fn default() -> Self {}
}

#[cfg_attr(frb_expand, allow(reason = "frb: non_opaque"))]
pub struct AudioContextOptions;

#[cfg_attr(frb_expand, allow(reason = "frb: non_opaque"))]
pub enum AudioContextLatencyCategory {}
