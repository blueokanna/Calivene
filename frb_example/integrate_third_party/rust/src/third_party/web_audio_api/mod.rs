pub mod context;
pub mod media_devices;
pub mod media_recorder;
pub mod node;
pub mod worklet;

use crate::{handle_audio_node_trait_impls_marker, handle_getter_audio_param};
#[cfg(frb_expand)]
use web_audio_api::{AudioBuffer, AudioListener, AudioParam, AudioRenderCapacity};

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl AudioRenderCapacity {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn set_onupdate() {}
}

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl AudioBuffer {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn copy_from_channel() {}
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn copy_from_channel_with_offset() {}
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn copy_to_channel() {}
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    pub fn copy_to_channel_with_offset() {}
}

#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl AudioParam {
    #[cfg_attr(frb_expand, allow(reason = "frb: sync, getter"))]
    pub fn value() {}

    #[cfg_attr(frb_expand, allow(reason = "frb: sync, setter"))]
    pub fn set_value() {}
}

#[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
pub struct ErrorEvent;

#[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
pub struct MediaElement;

handle_audio_node_trait_impls_marker!(AudioParam);

handle_getter_audio_param!(AudioListener; position_x, position_y, position_z, forward_x, forward_y, forward_z, up_x, up_y, up_z);
