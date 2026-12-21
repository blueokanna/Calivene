#[cfg(frb_expand)]
use web_audio_api::worklet::AudioWorkletNode;

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl AudioWorkletNode {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn port() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn set_onprocessorerror() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn disconnect_dest() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn disconnect_dest_from_output() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn disconnect_dest_from_output_to_input() {}
}

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
pub trait AudioWorkletProcessor {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    fn constructor();

    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    fn onmessage();
}
