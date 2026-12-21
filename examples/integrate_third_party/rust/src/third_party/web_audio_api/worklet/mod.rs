#[cfg(calivene_expand)]
use web_audio_api::worklet::AudioWorkletNode;

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl AudioWorkletNode {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn port() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn set_onprocessorerror() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn disconnect_dest() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn disconnect_dest_from_output() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn disconnect_dest_from_output_to_input() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
pub trait AudioWorkletProcessor {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn constructor();

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn onmessage();
}
