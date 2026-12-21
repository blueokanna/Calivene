#[cfg(calivene_expand)]
use web_audio_api::context::{AudioContext, AudioContextRenderSizeCategory};

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl AudioContext {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn create_media_element_source() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn set_sink_id_sync() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn resume() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn base() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
pub trait BaseAudioContext {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn base() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl Default for AudioContextRenderSizeCategory {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn default() -> Self {}
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub struct AudioContextOptions;

#[cfg_attr(calivene_expand, allow(reason = "calivene: non_opaque"))]
pub enum AudioContextLatencyCategory {}
